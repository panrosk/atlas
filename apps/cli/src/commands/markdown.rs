use clap::{Arg, ArgMatches, Command};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block as TuiBlock, Borders, Paragraph},
};
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::time::Duration;

use crate::commands::{AppCommand, AppContext};

pub struct Markdown {}

#[async_trait::async_trait]
impl AppCommand for Markdown {
    fn command() -> Command {
        Command::new("markdown")
            .about("Preview a markdown file in the terminal reader")
            .arg(
                Arg::new("file")
                    .help("Path to the .md file to preview")
                    .required(true)
                    .index(1),
            )
    }

    async fn handle(_ctx: AppContext, matches: &ArgMatches) {
        let file_path = matches.get_one::<String>("file").unwrap();
        let path = PathBuf::from(file_path);

        if !path.exists() {
            eprintln!("Error: File not found: {}", file_path);
            return;
        }

        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error reading file: {}", e);
                return;
            }
        };

        let title = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("markdown");

        if let Err(e) = run_md_reader(title, &content) {
            eprintln!("Error: {}", e);
        }
    }
}

// ============================================================================
// Render blocks (same as read.rs)
// ============================================================================

#[derive(Clone)]
enum RenderBlock {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    Code { code: String, language: Option<String> },
    Quote { text: String },
    ListItem { text: String, depth: u8 },
    Separator,
}

// ============================================================================
// Markdown parser
// ============================================================================

fn parse_markdown(markdown: &str) -> Vec<RenderBlock> {
    let mut blocks: Vec<RenderBlock> = Vec::new();
    let mut in_code_block = false;
    let mut code_buf: Vec<String> = Vec::new();
    let mut code_lang: Option<String> = None;
    let mut para_buf: Vec<String> = Vec::new();

    let flush_para = |para_buf: &mut Vec<String>, blocks: &mut Vec<RenderBlock>| {
        if para_buf.is_empty() {
            return;
        }
        let mut text = String::new();
        for (i, line) in para_buf.iter().enumerate() {
            if i > 0 {
                let prev = &para_buf[i - 1];
                if prev.ends_with("  ") {
                    text.push('\n');
                } else {
                    text.push(' ');
                }
            }
            text.push_str(line);
        }
        let text = strip_markdown_escapes(&text);
        if !text.trim().is_empty() {
            blocks.push(RenderBlock::Paragraph { text });
        }
        para_buf.clear();
    };

    for line in markdown.lines() {
        if in_code_block {
            if line.starts_with("```") {
                blocks.push(RenderBlock::Code {
                    code: code_buf.join("\n"),
                    language: code_lang.take(),
                });
                code_buf.clear();
                in_code_block = false;
            } else {
                code_buf.push(line.to_string());
            }
        } else if line.starts_with("```") {
            flush_para(&mut para_buf, &mut blocks);
            in_code_block = true;
            let lang = line.trim_start_matches('`').trim();
            code_lang = if lang.is_empty() { None } else { Some(lang.to_string()) };
        } else if line.starts_with('#') {
            flush_para(&mut para_buf, &mut blocks);
            let level = line.chars().take_while(|c| *c == '#').count() as u8;
            let text = strip_markdown_escapes(line.trim_start_matches('#').trim());
            blocks.push(RenderBlock::Heading { level, text });
        } else if line.starts_with('>') {
            flush_para(&mut para_buf, &mut blocks);
            let text = strip_markdown_escapes(line.trim_start_matches('>').trim());
            blocks.push(RenderBlock::Quote { text });
        } else if line.trim_start().starts_with("- ") || line.trim_start().starts_with("* ") {
            flush_para(&mut para_buf, &mut blocks);
            let indent = line.len() - line.trim_start().len();
            let depth = (indent / 2) as u8;
            let text = strip_markdown_escapes(line.trim_start().trim_start_matches(|c| c == '-' || c == '*').trim());
            blocks.push(RenderBlock::ListItem { text, depth });
        } else if line == "---" || line == "***" || line == "___" {
            flush_para(&mut para_buf, &mut blocks);
            blocks.push(RenderBlock::Separator);
        } else if line.trim().is_empty() {
            flush_para(&mut para_buf, &mut blocks);
        } else {
            para_buf.push(line.trim().to_string());
        }
    }

    flush_para(&mut para_buf, &mut blocks);

    if in_code_block && !code_buf.is_empty() {
        blocks.push(RenderBlock::Code {
            code: code_buf.join("\n"),
            language: code_lang,
        });
    }

    blocks
}

fn strip_markdown_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                if next.is_ascii_punctuation() {
                    out.push(next);
                    chars.next();
                    continue;
                }
            }
        }
        out.push(c);
    }
    out
}

// ============================================================================
// Paginated state
// ============================================================================

struct MdReaderState {
    all_blocks: Vec<RenderBlock>,
    scroll_offset: usize,
    total_lines: usize,
    visible_lines: usize,
    title: String,
}

impl MdReaderState {
    fn new(title: &str, blocks: Vec<RenderBlock>) -> Self {
        Self {
            all_blocks: blocks,
            scroll_offset: 0,
            total_lines: 0,
            visible_lines: 0,
            title: title.to_string(),
        }
    }

    fn scroll_down(&mut self, n: usize) {
        let max = self.total_lines.saturating_sub(self.visible_lines);
        self.scroll_offset = (self.scroll_offset + n).min(max);
    }

    fn scroll_up(&mut self, n: usize) {
        self.scroll_offset = self.scroll_offset.saturating_sub(n);
    }

    fn page_down(&mut self) {
        self.scroll_down(self.visible_lines.saturating_sub(2));
    }

    fn page_up(&mut self) {
        self.scroll_up(self.visible_lines.saturating_sub(2));
    }

    fn progress(&self) -> f32 {
        if self.total_lines <= self.visible_lines {
            100.0
        } else {
            let max = self.total_lines - self.visible_lines;
            (self.scroll_offset as f32 / max as f32) * 100.0
        }
    }
}

// ============================================================================
// Rendering
// ============================================================================

fn render_block_lines(block: &RenderBlock, lines: &mut Vec<Line<'static>>, content_width: usize) {
    match block {
        RenderBlock::Heading { level, text } => {
            let style = match level {
                1 => Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                2 => Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD),
                _ => Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            };
            lines.push(Line::from(""));
            let prefix = "#".repeat(*level as usize);
            lines.push(Line::from(Span::styled(format!("{} {}", prefix, text), style)));
            lines.push(Line::from(""));
        }
        RenderBlock::Paragraph { text } => {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let wrap_width = content_width.max(20);
                for segment in trimmed.split('\n') {
                    let segment = segment.trim();
                    if segment.is_empty() {
                        lines.push(Line::from(""));
                    } else {
                        for line in wrap_text(segment, wrap_width) {
                            lines.push(Line::from(line));
                        }
                    }
                }
                lines.push(Line::from(""));
            }
        }
        RenderBlock::Code { code, language } => {
            lines.push(Line::from(""));
            let header = language
                .as_deref()
                .map(|l| format!("╭─ {} ", l))
                .unwrap_or_else(|| "╭─ code ".to_string());
            lines.push(Line::from(Span::styled(header, Style::default().fg(Color::DarkGray))));
            for code_line in code.lines() {
                lines.push(Line::from(vec![
                    Span::styled("│ ".to_string(), Style::default().fg(Color::DarkGray)),
                    Span::styled(code_line.to_string(), Style::default().fg(Color::Green)),
                ]));
            }
            lines.push(Line::from(Span::styled("╰─".to_string(), Style::default().fg(Color::DarkGray))));
            lines.push(Line::from(""));
        }
        RenderBlock::Quote { text } => {
            lines.push(Line::from(""));
            let wrap_width = content_width.saturating_sub(4).max(20);
            for line in wrap_text(text.trim(), wrap_width) {
                lines.push(Line::from(Span::styled(
                    format!("┃ {}", line),
                    Style::default().fg(Color::Gray),
                )));
            }
            lines.push(Line::from(""));
        }
        RenderBlock::ListItem { text, depth } => {
            let indent = "  ".repeat(*depth as usize);
            let bullet = if *depth == 0 { "•" } else { "◦" };
            let wrap_width = content_width.saturating_sub((*depth as usize) * 2 + 4).max(20);
            let wrapped = wrap_text(text, wrap_width);
            for (i, line) in wrapped.iter().enumerate() {
                if i == 0 {
                    lines.push(Line::from(format!("{}{} {}", indent, bullet, line)));
                } else {
                    lines.push(Line::from(format!("{}  {}", indent, line)));
                }
            }
        }
        RenderBlock::Separator => {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "────────────────────────────────".to_string(),
                Style::default().fg(Color::DarkGray),
            )));
            lines.push(Line::from(""));
        }
    }
}

fn wrap_text(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_len = 0;

    for word in text.split_whitespace() {
        let word_len = word.len();
        if current_len == 0 {
            current = word.to_string();
            current_len = word_len;
        } else if current_len + 1 + word_len <= width {
            current.push(' ');
            current.push_str(word);
            current_len += 1 + word_len;
        } else {
            lines.push(current);
            current = word.to_string();
            current_len = word_len;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

// ============================================================================
// TUI loop
// ============================================================================

fn run_md_reader(title: &str, content: &str) -> Result<(), Box<dyn std::error::Error>> {
    if !io::stdout().is_terminal() {
        // Non-interactive: just dump the content
        println!("{}", content);
        return Ok(());
    }

    let blocks = parse_markdown(content);
    let mut state = MdReaderState::new(title, blocks);

    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    loop {
        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(10),
                    Constraint::Length(3),
                ])
                .split(frame.area());

            // Build all lines for content width
            let content_area = chunks[1];
            let content_width = content_area.width.saturating_sub(6) as usize;

            let mut all_lines: Vec<Line<'static>> = Vec::new();
            for block in &state.all_blocks {
                render_block_lines(block, &mut all_lines, content_width);
            }

            state.total_lines = all_lines.len();
            state.visible_lines = content_area.height.saturating_sub(2) as usize;

            // Slice visible window
            let end = (state.scroll_offset + state.visible_lines).min(all_lines.len());
            let visible: Vec<Line<'static>> = all_lines
                .into_iter()
                .skip(state.scroll_offset)
                .take(end - state.scroll_offset)
                .collect();

            // Header
            let progress = state.progress();
            let header_text = format!("{}  ({:.0}%)", state.title, progress);
            let header = Paragraph::new(header_text)
                .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                .alignment(Alignment::Center)
                .block(TuiBlock::default().borders(Borders::ALL));
            frame.render_widget(header, chunks[0]);

            // Content
            let content_widget = Paragraph::new(visible)
                .block(
                    TuiBlock::default()
                        .borders(Borders::ALL)
                        .padding(ratatui::widgets::Padding::uniform(2)),
                )
                .style(Style::default().fg(Color::White));
            frame.render_widget(content_widget, content_area);

            // Footer
            let footer = Paragraph::new("↑/↓/j/k: Scroll  PgUp/PgDn/Space: Page  q: Quit")
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray))
                .block(TuiBlock::default().borders(Borders::ALL));
            frame.render_widget(footer, chunks[2]);
        })?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollDown => state.scroll_down(3),
                    MouseEventKind::ScrollUp => state.scroll_up(3),
                    _ => {}
                },
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Down | KeyCode::Char('j') => state.scroll_down(1),
                    KeyCode::Up | KeyCode::Char('k') => state.scroll_up(1),
                    KeyCode::PageDown | KeyCode::Char(' ') => state.page_down(),
                    KeyCode::PageUp => state.page_up(),
                    KeyCode::Home | KeyCode::Char('g') => state.scroll_offset = 0,
                    KeyCode::End | KeyCode::Char('G') => {
                        let max = state.total_lines.saturating_sub(state.visible_lines);
                        state.scroll_offset = max;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
