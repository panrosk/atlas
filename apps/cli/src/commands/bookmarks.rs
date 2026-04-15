use std::io;
use std::path::Path;
use clap::{Arg, ArgMatches, Command};
use bookmarks::{BookmarkService, BookmarkSqlite, BookmarkStore};
use bookmarks::domain::Bookmark;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use tui_components::{BookCardData, BookGrid, MarkdownReader, ReaderData, Viewport};

use crate::commands::{AppCommand, AppContext};

pub struct Bookmarks;

// ============================================================================
// CLI definition
// ============================================================================

#[async_trait::async_trait]
impl AppCommand for Bookmarks {
    fn command() -> Command {
        Command::new("bookmarks")
            .about("Manage read-it-later bookmarks")
            .subcommand(
                Command::new("add")
                    .about("Save a URL as a bookmark")
                    .arg(Arg::new("url").required(true).index(1).help("URL to bookmark"))
                    .arg(Arg::new("tags").long("tags").value_name("TAGS").help("Comma-separated tags"))
                    .arg(Arg::new("note").long("note").value_name("NOTE").help("Personal note")),
            )
            .subcommand(Command::new("list").about("List all bookmarks"))
            .subcommand(
                Command::new("fetch")
                    .about("Retry failed/pending bookmarks")
                    .arg(Arg::new("slug").required(false).index(1).help("Bookmark slug to retry")),
            )
            .subcommand(
                Command::new("read")
                    .about("Read a bookmark (omit slug to list bookmarks)")
                    .arg(Arg::new("slug").required(false).index(1).help("Bookmark slug")),
            )
            .subcommand(
                Command::new("remove")
                    .about("Delete a bookmark")
                    .arg(Arg::new("slug").required(true).index(1).help("Bookmark slug")),
            )
            .subcommand(
                Command::new("tag")
                    .about("Manage bookmark tags")
                    .arg(Arg::new("slug").required(true).index(1).help("Bookmark slug"))
                    .arg(Arg::new("action").required(true).index(2).help("add or remove"))
                    .arg(Arg::new("tag").required(true).index(3).help("Tag name")),
            )
            .subcommand(
                Command::new("note")
                    .about("Add or update bookmark note")
                    .arg(Arg::new("slug").required(true).index(1).help("Bookmark slug"))
                    .arg(Arg::new("note").required(true).index(2).help("Note text")),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        let bookmark_repo = BookmarkSqlite::with_pool(&ctx._pool);
        let bookmark_store = BookmarkStore::new(ctx._config.storage.bookmarks_dir.clone());
        let svc = BookmarkService::new(bookmark_repo, bookmark_store);

        match matches.subcommand() {
            Some(("add", sub)) => cmd_add(&svc, sub).await,
            Some(("list", _)) => cmd_list(&svc).await,
            Some(("fetch", sub)) => cmd_fetch(&svc, sub).await,
            Some(("read", sub)) => cmd_read(&svc, sub).await,
            Some(("remove", sub)) => cmd_remove(&svc, sub).await,
            Some(("tag", sub)) => cmd_tag(&svc, sub).await,
            Some(("note", sub)) => cmd_note(&svc, sub).await,
            _ => {
                println!("No subcommand provided. Try 'atlas bookmarks --help'.");
            }
        }
    }
}

// ============================================================================
// atlas bookmarks add <url>
// ============================================================================

async fn cmd_add(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    let url = matches.get_one::<String>("url").unwrap();
    let tags = matches.get_one::<String>("tags");
    let note = matches.get_one::<String>("note");

    println!("Saving {}...", url);

    match svc.add_bookmark(url).await {
        Ok(bookmark) => {
            println!("✓ Saved '{}' (slug: {})", bookmark.title, bookmark.slug);
            println!("  Status: {:?}", bookmark.fetch_status);

            if let Some(tags_str) = tags {
                let tag_list: Vec<String> = tags_str.split(',').map(|s| s.trim().to_string()).collect();
                for tag in tag_list {
                    if let Err(e) = svc.add_tag(&bookmark.slug, tag).await {
                        eprintln!("Failed to add tag: {}", e);
                    }
                }
                println!("  Tags added");
            }

            if let Some(note_str) = note {
                if let Err(e) = svc.update_note(&bookmark.slug, Some(note_str.to_string())).await {
                    eprintln!("Failed to add note: {}", e);
                } else {
                    println!("  Note added");
                }
            }
        }
        Err(e) => eprintln!("Error: {}", e),
    }
}

// ============================================================================
// atlas bookmarks list
// ============================================================================

async fn cmd_list(svc: &BookmarkService<BookmarkSqlite>) {
    match svc.list_bookmarks().await {
        Ok(bookmarks) => {
            if bookmarks.is_empty() {
                println!("No bookmarks saved. Use 'atlas bookmarks add <url>' to save one.");
                return;
            }
            println!(
                "{:<20} {:<30} {:>12} {:<20}",
                "SLUG", "TITLE", "STATUS", "DOMAIN"
            );
            println!("{}", "─".repeat(82));
            for b in bookmarks {
                let status = format!("{:?}", b.fetch_status);
                println!(
                    "{:<20} {:<30} {:>12} {:<20}",
                    truncate(&b.slug, 20),
                    truncate(&b.title, 30),
                    status,
                    truncate(&b.source_domain, 20),
                );
            }
        }
        Err(e) => eprintln!("Error listing bookmarks: {}", e),
    }
}

// ============================================================================
// atlas bookmarks fetch [slug]
// ============================================================================

async fn cmd_fetch(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    if let Some(slug) = matches.get_one::<String>("slug") {
        print!("Retrying '{}'... ", slug);
        match svc.retry_one(slug).await {
            Ok(()) => println!("Success"),
            Err(e) => println!("Error: {}", e),
        }
    } else {
        print!("Retrying all failed/pending... ");
        match svc.retry_failed().await {
            Ok(count) => println!("{} bookmarks retried", count),
            Err(e) => println!("Error: {}", e),
        }
    }
}

// ============================================================================
// atlas bookmarks read <slug>
// ============================================================================

async fn cmd_read(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    let slug = match matches.get_one::<String>("slug") {
        Some(s) => s.clone(),
        None => {
            // No slug: show interactive picker
            let bookmarks = match svc.list_bookmarks().await {
                Ok(b) => b,
                Err(e) => { eprintln!("Error loading bookmarks: {}", e); return; }
            };
            if bookmarks.is_empty() {
                println!("No bookmarks saved. Use 'atlas bookmarks add <url>' to save one.");
                return;
            }
            match run_bookmark_picker(&bookmarks) {
                Ok(Some(slug)) => slug,
                Ok(None) => return,
                Err(e) => { eprintln!("Error in picker: {}", e); return; }
            }
        }
    };
    let slug = slug.as_str();

    match svc.get_bookmark(slug).await {
        Ok(Some(bookmark)) => {
            // Check if bookmark is fetched
            if bookmark.fetch_status != bookmarks::FetchStatus::Fetched {
                println!("Bookmark '{}' is not available offline yet (status: {:?})", 
                    slug, bookmark.fetch_status);
                return;
            }

            // Get ABF path
            let abf_path = match &bookmark.abf_path {
                Some(path) => path,
                None => {
                    println!("No ABF path found for bookmark '{}'", slug);
                    return;
                }
            };

            // Open the bookmark for reading
            match bookmarks::open_bookmark(Path::new(abf_path)) {
                Ok(mut reader) => {
                    // Get chapter content (single chapter for bookmarks)
                    let content = match reader.chapter_content() {
                        Ok(c) => c,
                        Err(e) => {
                            eprintln!("Error reading bookmark content: {}", e);
                            return;
                        }
                    };

                    // Get title and domain from chapter info
                    let chapter_info = reader.chapter_info();
                    let source_domain = bookmark.source_domain.clone();

                    // Determine initial page from reader state
                    let initial_page = reader.current_position();
                    let initial_page = if initial_page > 0 {
                        initial_page.min(reader.total_positions().saturating_sub(1))
                    } else {
                        0
                    };

                    // Create reader data
                    let reader_data = ReaderData {
                        content,
                        title: chapter_info.title,
                        source_domain: Some(source_domain),
                        initial_page,
                    };

                    // Run the TUI
                    match run_reader_tui(reader_data) {
                        Ok(final_page) => {
                            // Save reading session
                            reader.goto_page(final_page);
                            if let Err(e) = reader.save() {
                                eprintln!("Warning: Failed to save reading session: {}", e);
                            }
                        }
                        Err(e) => {
                            eprintln!("Error in reader: {}", e);
                        }
                    }
                }
                Err(e) => {
                    eprintln!("Error opening bookmark: {}", e);
                }
            }
        }
        Ok(None) => println!("Bookmark '{}' not found", slug),
        Err(e) => eprintln!("Error: {}", e),
    }
}

/// Run the TUI reader and return the final page number
fn run_reader_tui(reader_data: ReaderData) -> anyhow::Result<usize> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Get initial terminal size
    let size = terminal.size()?;
    let viewport = Viewport::new(size.width, size.height);

    // Create reader
    let mut reader = MarkdownReader::new(reader_data, viewport);

    // Run event loop
    let result = run_event_loop(&mut terminal, &mut reader);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

/// Main event loop for the reader
fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    reader: &mut MarkdownReader,
) -> anyhow::Result<usize> {
    let mut last_tick = std::time::Instant::now();
    let tick_rate = std::time::Duration::from_millis(250);

    loop {
        // Draw the reader
        terminal.draw(|f| reader.render(f))?;

        // Handle events
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| std::time::Duration::from_secs(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => {
                    if key.kind == KeyEventKind::Press {
                        match handle_key_press(reader, key.code) {
                            Some(Action::Exit) => break,
                            Some(Action::Continue) => {}
                            None => {} // Unhandled key
                        }
                    }
                }
                Event::Resize(width, height) => {
                    // Handle terminal resize
                    reader.update_viewport(width, height);
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = std::time::Instant::now();
        }
    }

    Ok(reader.current_page_index())
}

/// Actions that can result from key presses
enum Action {
    Exit,
    Continue,
}

/// Handle a key press and return the resulting action
fn handle_key_press(reader: &mut MarkdownReader, key: KeyCode) -> Option<Action> {
    // If help is shown, any key dismisses it
    if reader.is_showing_help() {
        reader.hide_help();
        return Some(Action::Continue);
    }

    match key {
        // Navigation: next page
        KeyCode::Right | KeyCode::Char('n') | KeyCode::Char(' ') => {
            reader.next_page();
            Some(Action::Continue)
        }
        // Navigation: previous page
        KeyCode::Left | KeyCode::Char('p') => {
            reader.prev_page();
            Some(Action::Continue)
        }
        // Navigation: go to start
        KeyCode::Char('g') | KeyCode::Home => {
            reader.goto_first();
            Some(Action::Continue)
        }
        // Navigation: go to end
        KeyCode::Char('G') | KeyCode::End => {
            reader.goto_last();
            Some(Action::Continue)
        }
        // Help toggle
        KeyCode::Char('?') | KeyCode::Char('h') => {
            reader.toggle_help();
            Some(Action::Continue)
        }
        // Exit
        KeyCode::Char('q') | KeyCode::Esc => {
            Some(Action::Exit)
        }
        _ => Some(Action::Continue),
    }
}

// ============================================================================
// atlas bookmarks remove <slug>
// ============================================================================

async fn cmd_remove(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    let slug = matches.get_one::<String>("slug").unwrap();

    print!("Remove bookmark '{}'? [y/N] ", slug);
    use std::io::Write;
    let _ = io::stdout().flush();

    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_ok() && input.trim().to_lowercase() == "y" {
        match svc.delete_bookmark(slug).await {
            Ok(()) => println!("Bookmark '{}' removed.", slug),
            Err(e) => eprintln!("Error: {}", e),
        }
    } else {
        println!("Cancelled.");
    }
}

// ============================================================================
// atlas bookmarks tag <slug> <add|remove> <tag>
// ============================================================================

async fn cmd_tag(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    let slug = matches.get_one::<String>("slug").unwrap();
    let action = matches.get_one::<String>("action").unwrap();
    let tag = matches.get_one::<String>("tag").unwrap();

    match action.as_str() {
        "add" => {
            match svc.add_tag(slug, tag.to_string()).await {
                Ok(()) => println!("Tag '{}' added to '{}'", tag, slug),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        "remove" => {
            match svc.remove_tag(slug, tag).await {
                Ok(()) => println!("Tag '{}' removed from '{}'", tag, slug),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        _ => println!("Invalid action '{}'. Use 'add' or 'remove'", action),
    }
}

// ============================================================================
// atlas bookmarks note <slug> <note>
// ============================================================================

async fn cmd_note(svc: &BookmarkService<BookmarkSqlite>, matches: &ArgMatches) {
    let slug = matches.get_one::<String>("slug").unwrap();
    let note = matches.get_one::<String>("note").unwrap();

    match svc.update_note(slug, Some(note.to_string())).await {
        Ok(()) => println!("Note updated for '{}'", slug),
        Err(e) => eprintln!("Error: {}", e),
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
// Interactive bookmark picker (TUI grid)
// ============================================================================

fn run_bookmark_picker(bookmarks: &[Bookmark]) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let cards: Vec<BookCardData> = bookmarks.iter().map(|b| {
        let mut card = BookCardData::new(b.title.clone());
        card.progress_text = b.source_domain.clone();
        card.tags = b.tags.clone();
        card
    }).collect();

    // Parallel list of slugs so we can return the selected one
    let slugs: Vec<String> = bookmarks.iter().map(|b| b.slug.clone()).collect();

    let mut terminal = setup_picker_terminal()?;
    let mut grid = BookGrid::new(cards);
    let result = run_picker_loop(&mut terminal, &mut grid, &slugs);
    restore_picker_terminal(&mut terminal)?;
    result
}

fn setup_picker_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, io::Error> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    Ok(Terminal::new(CrosstermBackend::new(io::stdout()))?)
}

fn restore_picker_terminal(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()
}

fn run_picker_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    grid: &mut BookGrid,
    slugs: &[String],
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|f| {
            let area = f.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(1), Constraint::Length(1)])
                .split(area);

            grid.render(f, chunks[0]);

            let hint = Paragraph::new(" ↑↓←→ navigate  Enter select  q quit")
                .style(Style::default().fg(Color::DarkGray))
                .block(Block::default().borders(Borders::NONE));
            f.render_widget(hint, chunks[1]);
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            let cols = (terminal.size()?.width / 28).max(1) as usize;
            match key.code {
                KeyCode::Left | KeyCode::Char('h') => grid.select_prev(),
                KeyCode::Right | KeyCode::Char('l') => grid.select_next(),
                KeyCode::Up | KeyCode::Char('k') => grid.select_prev_row(cols),
                KeyCode::Down | KeyCode::Char('j') => grid.select_next_row(cols),
                KeyCode::Enter => {
                    let idx = grid.selected_index();
                    return Ok(slugs.get(idx).cloned());
                }
                KeyCode::Char('q') | KeyCode::Esc => return Ok(None),
                _ => {}
            }
        }
    }
}