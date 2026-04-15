/// Demo module for testing components in the terminal
///
/// Run with: cargo run --example demo -p tui-components
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::Paragraph,
    Terminal,
};
use std::io::{self, Stdout};
use std::time::Duration;

use crate::components::book_card::{BookCard, BookCardData};
use crate::components::toc::{Toc, TocData, TocItem};

pub struct DemoApp {
    selected_book_index: usize,
    books: Vec<BookCardData>,
    show_toc: bool,
    toc: Toc,
    should_quit: bool,
}

impl DemoApp {
    pub fn new() -> Result<Self> {
        let book_configs = vec![
            ("Worm", "Arc 1, Ch 1.1", 25, vec!["Web Serial"], 9.2),
            ("Cradle", "Book 10", 100, vec!["Cultivation"], 9.8),
            ("Mistborn", "Book 2, Ch 15", 45, vec!["Fantasy"], 8.5),
            ("The Way of Kings", "Part 2", 35, vec!["Epic Fantasy"], 9.6),
            ("Code Health Guardian", "Ch 5", 60, vec!["Technical"], 8.9),
        ];

        let mut books = Vec::new();
        for (title, progress_text, progress_percent, tags, rating) in book_configs {
            let mut card_data = BookCardData::new(title.to_string())
                .with_tags(tags.iter().map(|s| s.to_string()).collect())
                .with_rating(rating);

            if progress_percent == 100 {
                card_data = card_data.with_completed();
            } else {
                card_data = card_data.with_progress(progress_text.to_string(), progress_percent);
            }
            books.push(card_data);
        }

        // Create sample TOC data (Worm-like structure)
        let toc_data = Self::create_sample_toc();
        let toc = Toc::new(toc_data);

        Ok(Self {
            selected_book_index: 0,
            books,
            show_toc: false,
            toc,
            should_quit: false,
        })
    }

    fn create_sample_toc() -> TocData {
        let items = vec![
            TocItem::new("arc1", "Arc 1 - Gestation")
                .with_expanded(true)
                .with_children(vec![
                    TocItem::new("g1.1", "Gestation 1.1")
                        .with_level(1)
                        .with_favorited(true)
                        .with_bookmarked(true),
                    TocItem::new("g1.2", "Gestation 1.2 - Insinuation").with_level(1),
                    TocItem::new("g1.3", "Gestation 1.3")
                        .with_level(1)
                        .with_bookmarked(true),
                    TocItem::new("g1.4", "Gestation 1.4").with_level(1),
                    TocItem::new("g1.5", "Gestation 1.5").with_level(1),
                    TocItem::new("g1.6", "Gestation 1.6").with_level(1),
                ]),
            TocItem::new("arc2", "Arc 2 - Insinuation")
                .with_expanded(true)
                .with_children(vec![
                    TocItem::new("i2.1", "Insinuation 2.1").with_level(1),
                    TocItem::new("i2.2", "Insinuation 2.2")
                        .with_level(1)
                        .with_favorited(true),
                    TocItem::new("i2.3", "...").with_level(1),
                ]),
            TocItem::new("arc3", "Arc 3 - Agitation").with_children(vec![
                TocItem::new("a3.1", "Agitation 3.1").with_level(1),
                TocItem::new("a3.2", "Agitation 3.2").with_level(1),
            ]),
            TocItem::new("arc4", "Arc 4 - Shell"),
            TocItem::new("arc5", "Arc 5 - Hive"),
            TocItem::new("arc6", "Arc 6 - Tangle"),
        ];

        TocData::new("Worm", 1680).with_items(items)
    }

    fn next_book(&mut self) {
        self.selected_book_index = (self.selected_book_index + 1) % self.books.len();
    }

    fn prev_book(&mut self) {
        if self.selected_book_index == 0 {
            self.selected_book_index = self.books.len() - 1;
        } else {
            self.selected_book_index -= 1;
        }
    }

    fn current_book(&self) -> &BookCardData {
        &self.books[self.selected_book_index]
    }

    fn toggle_toc(&mut self) {
        self.show_toc = !self.show_toc;
    }
}

fn render_card(frame: &mut ratatui::Frame, card_data: &BookCardData, area: Rect) {
    let style = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);

    let card = BookCard::new(card_data.clone());
    let lines = card.render();

    for (idx, line) in lines.iter().enumerate() {
        if area.top() + (idx as u16) < area.bottom() {
            let styled_line = Line::from(
                line.spans
                    .clone()
                    .into_iter()
                    .map(|span| ratatui::text::Span::styled(span.content, span.style.patch(style)))
                    .collect::<Vec<_>>(),
            );

            frame.render_widget(
                Paragraph::new(styled_line),
                Rect {
                    x: area.x,
                    y: area.top() + (idx as u16),
                    width: area.width,
                    height: 1,
                },
            );
        }
    }
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>, io::Error> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(terminal.show_cursor()?)
}

pub async fn run_demo() -> Result<()> {
    let mut terminal = setup_terminal()?;
    let mut app = DemoApp::new()?;

    loop {
        terminal.draw(|frame| {
            let outer_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(2),
                    Constraint::Min(10),
                    Constraint::Length(3),
                ])
                .split(frame.area());

            // Header
            let header = Paragraph::new("📚 TUI Components Demo")
                .style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .alignment(Alignment::Center);
            frame.render_widget(header, outer_chunks[0]);

            // Center the book card in the middle section
            let card_area = outer_chunks[1];
            let card_width = 25;
            let card_height = 10;

            let left_padding = (card_area.width as usize).saturating_sub(card_width) / 2;
            let top_padding = (card_area.height as usize).saturating_sub(card_height) / 2;

            let centered_card = Rect {
                x: card_area.x + left_padding as u16,
                y: card_area.y + top_padding as u16,
                width: (card_width as u16).min(card_area.width),
                height: (card_height as u16).min(card_area.height),
            };

            // Current book card
            let book = app.current_book().clone();
            render_card(frame, &book, centered_card);

            // Help text
            let help_text = vec![
                Line::from("← → Navigate books | t Toggle TOC | q Quit"),
                Line::from(format!(
                    "Book {}/{}: {}",
                    app.selected_book_index + 1,
                    app.books.len(),
                    app.current_book().title
                )),
            ];
            let help = Paragraph::new(help_text)
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::Gray));
            frame.render_widget(help, outer_chunks[2]);

            // Render TOC popup if visible
            if app.show_toc {
                let popup_width = 70.min(frame.area().width.saturating_sub(4));
                let popup_height = 25.min(frame.area().height.saturating_sub(4));

                let popup_x = (frame.area().width.saturating_sub(popup_width)) / 2;
                let popup_y = (frame.area().height.saturating_sub(popup_height)) / 2;

                let popup_area = Rect {
                    x: popup_x,
                    y: popup_y,
                    width: popup_width,
                    height: popup_height,
                };

                app.toc.render(frame, popup_area);
            }
        })?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if app.show_toc {
                    // TOC mode keybindings
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('t') => app.toggle_toc(),
                        KeyCode::Up | KeyCode::Char('k') => app.toc.select_prev(),
                        KeyCode::Down | KeyCode::Char('j') => app.toc.select_next(),
                        KeyCode::Char(' ') => app.toc.toggle_expand(),
                        KeyCode::Char('q') => app.should_quit = true,
                        _ => {}
                    }
                } else {
                    // Normal mode keybindings
                    match key.code {
                        KeyCode::Char('q') => app.should_quit = true,
                        KeyCode::Left | KeyCode::Char('h') => app.prev_book(),
                        KeyCode::Right | KeyCode::Char('l') => app.next_book(),
                        KeyCode::Char('t') => app.toggle_toc(),
                        _ => {}
                    }
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    restore_terminal(&mut terminal)?;
    Ok(())
}
