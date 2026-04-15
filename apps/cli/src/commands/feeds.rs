use abf::container::open_abf;
use clap::{Arg, ArgMatches, Command};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use feeds::{ArticleSummary, FeedMetadata, FeedService, FeedSqlite};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};
use std::io::{self, Stdout};
use std::sync::Arc;
use std::time::Duration;
use tui_components::{MarkdownReader, ReaderData, Viewport};

use crate::commands::{AppCommand, AppContext};

pub struct Feeds;

// ============================================================================
// CLI definition
// ============================================================================

#[async_trait::async_trait]
impl AppCommand for Feeds {
    fn command() -> Command {
        Command::new("feeds")
            .about("Manage and read RSS/Atom feeds")
            .subcommand(
                Command::new("add")
                    .about("Subscribe to a feed")
                    .arg(Arg::new("url").required(true).index(1).help("Feed URL")),
            )
            .subcommand(Command::new("list").about("List subscribed feeds"))
            .subcommand(
                Command::new("fetch")
                    .about("Fetch new articles (all feeds or one)")
                    .arg(
                        Arg::new("name")
                            .required(false)
                            .index(1)
                            .help("Feed slug (omit to fetch all)"),
                    ),
            )
            .subcommand(
                Command::new("read")
                    .about("Read a feed (opens TUI)")
                    .arg(
                        Arg::new("name")
                            .required(false)
                            .index(1)
                            .help("Feed slug (omit to pick from list)"),
                    ),
            )
            .subcommand(
                Command::new("remove")
                    .about("Remove a subscribed feed")
                    .arg(Arg::new("name").required(true).index(1).help("Feed slug")),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        let svc = ctx.feed_service.clone();

        match matches.subcommand() {
            Some(("add", sub)) => cmd_add(&svc, sub).await,
            Some(("list", _)) => cmd_list(&svc).await,
            Some(("fetch", sub)) => cmd_fetch(&svc, sub).await,
            Some(("read", sub)) => cmd_read(&svc, sub).await,
            Some(("remove", sub)) => cmd_remove(&svc, sub).await,
            _ => {
                println!("No subcommand provided. Try 'atlas feeds --help'.");
            }
        }
    }
}

// ============================================================================
// atlas feeds add <url>
// ============================================================================

async fn cmd_add(svc: &FeedService<FeedSqlite>, matches: &ArgMatches) {
    let url = matches.get_one::<String>("url").unwrap();
    println!("Fetching {}...", url);

    match svc.add_feed(url).await {
        Ok(meta) => {
            println!("✓ Subscribed to '{}' ({})", meta.title, meta.slug);
            println!("  {} articles fetched", meta.article_count);
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}

// ============================================================================
// atlas feeds list
// ============================================================================

async fn cmd_list(svc: &FeedService<FeedSqlite>) {
    match svc.list_feeds().await {
        Ok(feeds) => {
            if feeds.is_empty() {
                println!("No feeds subscribed. Use 'atlas feeds add <url>' to subscribe.");
                return;
            }
            println!(
                "{:<20} {:<30} {:>8} {:<20}",
                "SLUG", "TITLE", "ARTICLES", "LAST FETCHED"
            );
            println!("{}", "─".repeat(82));
            for f in feeds {
                let last = f.last_fetched_at.get(..16).unwrap_or(&f.last_fetched_at);
                println!(
                    "{:<20} {:<30} {:>8} {:<20}",
                    truncate(&f.slug, 20),
                    truncate(&f.title, 30),
                    f.article_count,
                    last,
                );
            }
        }
        Err(e) => eprintln!("Error listing feeds: {}", e),
    }
}

// ============================================================================
// atlas feeds fetch [name]
// ============================================================================

async fn cmd_fetch(svc: &FeedService<FeedSqlite>, matches: &ArgMatches) {
    if let Some(name) = matches.get_one::<String>("name") {
        fetch_one(svc, name).await;
    } else {
        let feeds = match svc.list_feeds().await {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Error: {}", e);
                return;
            }
        };
        if feeds.is_empty() {
            println!("No feeds subscribed.");
            return;
        }
        for f in feeds {
            fetch_one(svc, &f.slug).await;
        }
    }
}

async fn fetch_one(svc: &FeedService<FeedSqlite>, slug: &str) {
    print!("Fetching '{}'... ", slug);
    match svc.fetch_feed(slug).await {
        Ok(result) => {
            if result.new_articles == 0 {
                println!("No new articles.");
            } else {
                println!("{} new articles.", result.new_articles);
            }
        }
        Err(e) => println!("Error: {}", e),
    }
}

// ============================================================================
// atlas feeds remove <name>
// ============================================================================

async fn cmd_remove(svc: &FeedService<FeedSqlite>, matches: &ArgMatches) {
    let name = matches.get_one::<String>("name").unwrap();

    print!("Remove feed '{}' and all its articles? [y/N] ", name);
    use std::io::Write;
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() && input.trim().to_lowercase() == "y" {
        match svc.remove_feed(name).await {
            Ok(()) => println!("Feed '{}' removed.", name),
            Err(e) => eprintln!("Error: {}", e),
        }
    } else {
        println!("Cancelled.");
    }
}

// ============================================================================
// atlas feeds read [name]
// ============================================================================

async fn cmd_read(svc: &Arc<FeedService<FeedSqlite>>, matches: &ArgMatches) {
    let name = matches.get_one::<String>("name").map(|s| s.as_str());

    // Load initial data outside TUI
    let feeds = svc.list_feeds().await.unwrap_or_default();
    let initial_slug = name.map(|s| s.to_string());

    let svc_clone = svc.clone();
    if let Err(e) = run_feed_reader(svc_clone, feeds, initial_slug).await {
        eprintln!("Reader error: {}", e);
    }
}

// ============================================================================
// TUI — top-level entry
// ============================================================================

async fn run_feed_reader(
    svc: Arc<FeedService<FeedSqlite>>,
    feeds: Vec<FeedMetadata>,
    initial_feed: Option<String>,
) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = feed_reader_loop(&mut terminal, svc, feeds, initial_feed).await;

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    result
}

async fn feed_reader_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    svc: Arc<FeedService<FeedSqlite>>,
    feeds: Vec<FeedMetadata>,
    initial_feed: Option<String>,
) -> anyhow::Result<()> {
    let mut state = FeedReaderState::new(svc, feeds, initial_feed).await?;

    loop {
        terminal.draw(|f| state.draw(f))?;

        if event::poll(Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                match state.handle_key(key.code).await {
                    Action::Quit => break,
                    Action::Continue => {}
                }
            }
        }
    }

    Ok(())
}

// ============================================================================
// TUI state machine
// ============================================================================

enum Action {
    Continue,
    Quit,
}

enum Screen {
    FeedPicker,
    ArticleList,
}

struct FeedReaderState {
    svc: Arc<FeedService<FeedSqlite>>,
    screen: Screen,

    feeds: Vec<FeedMetadata>,
    feed_list_state: ListState,

    current_feed_slug: String,
    current_feed_title: String,
    articles: Vec<ArticleSummary>,
    read_ids: Vec<String>,
    article_list_state: ListState,
}

impl FeedReaderState {
    async fn new(
        svc: Arc<FeedService<FeedSqlite>>,
        feeds: Vec<FeedMetadata>,
        initial_feed: Option<String>,
    ) -> anyhow::Result<Self> {
        let mut feed_list_state = ListState::default();
        if !feeds.is_empty() {
            feed_list_state.select(Some(0));
        }

        let mut state = Self {
            svc,
            screen: Screen::FeedPicker,
            feeds,
            feed_list_state,
            current_feed_slug: String::new(),
            current_feed_title: String::new(),
            articles: vec![],
            read_ids: vec![],
            article_list_state: ListState::default(),
        };

        if let Some(slug) = initial_feed {
            state.open_article_list(&slug).await?;
        }

        Ok(state)
    }

    async fn open_article_list(&mut self, slug: &str) -> anyhow::Result<()> {
        let read_ids = self.svc.get_read_ids(slug).await.unwrap_or_default();
        let articles = self.svc.list_articles(slug).unwrap_or_default();
        let mut list_state = ListState::default();
        if !articles.is_empty() {
            list_state.select(Some(0));
        }
        self.current_feed_slug = slug.to_string();
        self.current_feed_title = self.feeds.iter()
            .find(|f| f.slug == slug)
            .map(|f| f.title.clone())
            .unwrap_or_else(|| slug.to_string());
        self.read_ids = read_ids;
        self.articles = articles;
        self.article_list_state = list_state;
        self.screen = Screen::ArticleList;
        Ok(())
    }

    fn open_article_content(&mut self, index: usize) -> anyhow::Result<()> {
        let article = &self.articles[index];
        let handle = open_abf(&article.abf_path)?;
        let mut abf = abf::AbfReader::open(handle)?;
        abf.set_viewport(10000, 10000);
        let content = abf.chapter_content().unwrap_or_default();

        let article_id = article.id.clone();
        let article_title = article.title.clone();
        let feed_slug = self.current_feed_slug.clone();

        // mark_read is async; fire-and-forget via tokio::spawn
        let svc = self.svc.clone();
        let id_for_spawn = article_id.clone();
        let slug_for_spawn = feed_slug.clone();
        tokio::spawn(async move {
            let _ = svc.mark_read(&slug_for_spawn, &id_for_spawn).await;
        });
        if !self.read_ids.contains(&article_id) {
            self.read_ids.push(article_id);
        }

        // Launch a separate TUI session for reading (same pattern as bookmarks)
        let reader_data = ReaderData {
            content,
            title: article_title,
            source_domain: Some(feed_slug),
            initial_page: 0,
        };
        if let Err(e) = run_article_reader(reader_data) {
            eprintln!("Reader error: {}", e);
        }

        Ok(())
    }

    // ── Key handling ──────────────────────────────────────────────────────────

    async fn handle_key(&mut self, key: KeyCode) -> Action {
        match self.screen {
            Screen::FeedPicker => self.handle_key_picker(key).await,
            Screen::ArticleList => self.handle_key_article_list(key).await,
        }
    }

    async fn handle_key_picker(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.feed_list_state.selected().unwrap_or(0);
                let next = if i + 1 < self.feeds.len() { i + 1 } else { i };
                self.feed_list_state.select(Some(next));
                Action::Continue
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.feed_list_state.selected().unwrap_or(0);
                let prev = if i > 0 { i - 1 } else { 0 };
                self.feed_list_state.select(Some(prev));
                Action::Continue
            }
            KeyCode::Enter => {
                if let Some(i) = self.feed_list_state.selected() {
                    if let Some(feed) = self.feeds.get(i) {
                        let slug = feed.slug.clone();
                        let _ = self.open_article_list(&slug).await;
                    }
                }
                Action::Continue
            }
            _ => Action::Continue,
        }
    }

    async fn handle_key_article_list(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.feeds = self.svc.list_feeds().await.unwrap_or_default();
                self.screen = Screen::FeedPicker;
                Action::Continue
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let i = self.article_list_state.selected().unwrap_or(0);
                let next = if i + 1 < self.articles.len() { i + 1 } else { i };
                self.article_list_state.select(Some(next));
                Action::Continue
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let i = self.article_list_state.selected().unwrap_or(0);
                let prev = if i > 0 { i - 1 } else { 0 };
                self.article_list_state.select(Some(prev));
                Action::Continue
            }
            KeyCode::Enter => {
                if let Some(i) = self.article_list_state.selected() {
                    if i < self.articles.len() {
                        let _ = self.open_article_content(i);
                    }
                }
                Action::Continue
            }
            KeyCode::Char('u') => {
                if let Some(i) = self.article_list_state.selected() {
                    if let Some(article) = self.articles.get(i) {
                        let id = article.id.clone();
                        let svc = self.svc.clone();
                        let slug = self.current_feed_slug.clone();
                        if self.read_ids.contains(&id) {
                            tokio::spawn(async move {
                                let _ = svc.mark_unread(&slug, &id).await;
                            });
                            self.read_ids.retain(|x| x != &article.id);
                        } else {
                            tokio::spawn(async move {
                                let _ = svc.mark_read(&slug, &id).await;
                            });
                            self.read_ids.push(article.id.clone());
                        }
                    }
                }
                Action::Continue
            }
            _ => Action::Continue,
        }
    }

    // ── Drawing ───────────────────────────────────────────────────────────────

    fn draw(&mut self, f: &mut ratatui::Frame) {
        match self.screen {
            Screen::FeedPicker => self.draw_feed_picker(f),
            Screen::ArticleList => self.draw_article_list(f),
        }
    }

    fn draw_feed_picker(&mut self, f: &mut ratatui::Frame) {
        let area = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(1), Constraint::Length(2)])
            .split(area);

        let header = Paragraph::new("Atlas Feeds")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(header, chunks[0]);

        if self.feeds.is_empty() {
            let msg = Paragraph::new("No feeds subscribed. Run 'atlas feeds add <url>'.")
                .block(Block::default().borders(Borders::ALL).title("Feeds"));
            f.render_widget(msg, chunks[1]);
        } else {
            let items: Vec<ListItem> = self
                .feeds
                .iter()
                .map(|feed| {
                    let line = Line::from(vec![
                        Span::styled(
                            format!("{:<25}", truncate(&feed.title, 25)),
                            Style::default().fg(Color::White),
                        ),
                        Span::styled(
                            format!(" {:>4} articles", feed.article_count),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]);
                    ListItem::new(line)
                })
                .collect();

            let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("Feeds"))
                .highlight_style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("► ");
            f.render_stateful_widget(list, chunks[1], &mut self.feed_list_state);
        }

        let footer = Paragraph::new(" ↑/↓ navigate  Enter open  q quit")
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(footer, chunks[2]);
    }

    fn draw_article_list(&mut self, f: &mut ratatui::Frame) {
        let area = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(1), Constraint::Length(2)])
            .split(area);

        let header = Paragraph::new(self.current_feed_title.clone())
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(header, chunks[0]);

        if self.articles.is_empty() {
            let msg = Paragraph::new("No articles. Run 'atlas feeds fetch'.")
                .block(Block::default().borders(Borders::ALL).title("Articles"));
            f.render_widget(msg, chunks[1]);
        } else {
            let items: Vec<ListItem> = self
                .articles
                .iter()
                .map(|article| {
                    let is_read = self.read_ids.contains(&article.id);
                    let indicator = if is_read { " " } else { "●" };
                    let indicator_style = if is_read {
                        Style::default().fg(Color::DarkGray)
                    } else {
                        Style::default().fg(Color::Cyan)
                    };
                    let title_style = if is_read {
                        Style::default().fg(Color::DarkGray)
                    } else {
                        Style::default().fg(Color::White)
                    };
                    let date_str = article.published_at.as_deref()
                        .map(|d| &d[..d.len().min(10)])
                        .unwrap_or("");

                    let line = Line::from(vec![
                        Span::styled(format!("{} ", indicator), indicator_style),
                        Span::styled(truncate(&article.title, 60), title_style),
                        Span::styled(format!("  {}", date_str), Style::default().fg(Color::DarkGray)),
                    ]);
                    ListItem::new(line)
                })
                .collect();

            let list = List::new(items)
                .block(Block::default().borders(Borders::ALL).title("Articles"))
                .highlight_style(
                    Style::default()
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
                .highlight_symbol("► ");
            f.render_stateful_widget(list, chunks[1], &mut self.article_list_state);
        }

        let footer =
            Paragraph::new(" ↑/↓ navigate  Enter read  u toggle-unread  q/Esc back")
                .style(Style::default().fg(Color::DarkGray));
        f.render_widget(footer, chunks[2]);
    }

}

// ============================================================================
// Helpers
// ============================================================================

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}

// ============================================================================
// Article reader TUI (mirrors bookmarks run_reader_tui pattern)
// ============================================================================

fn run_article_reader(reader_data: ReaderData) -> anyhow::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let size = terminal.size()?;
    let viewport = Viewport::new(size.width, size.height);
    let mut reader = MarkdownReader::new(reader_data, viewport);

    let result = article_reader_loop(&mut terminal, &mut reader);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn article_reader_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    reader: &mut MarkdownReader,
) -> anyhow::Result<()> {
    let tick_rate = std::time::Duration::from_millis(250);
    let mut last_tick = std::time::Instant::now();

    loop {
        terminal.draw(|f| reader.render(f))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| std::time::Duration::from_secs(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Right | KeyCode::Char('n') | KeyCode::Char(' ') => {
                        reader.next_page();
                    }
                    KeyCode::Left | KeyCode::Char('p') => {
                        reader.prev_page();
                    }
                    KeyCode::Char('g') | KeyCode::Home => {
                        reader.goto_first();
                    }
                    KeyCode::Char('G') | KeyCode::End => {
                        reader.goto_last();
                    }
                    KeyCode::Char('?') | KeyCode::Char('h') => {
                        if reader.is_showing_help() {
                            reader.hide_help();
                        } else {
                            reader.toggle_help();
                        }
                    }
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => {
                        if reader.is_showing_help() {
                            reader.hide_help();
                        }
                    }
                },
                Event::Resize(width, height) => {
                    reader.update_viewport(width, height);
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = std::time::Instant::now();
        }
    }

    Ok(())
}
