use abf::container::open_abf;
use abf::AbfReader;
use books::converters::epub::convert_epub_to_abf_content;
use books::domain::book::{Book, ReadStatus};
use clap::{Arg, ArgMatches, Command};
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use image as img_crate;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block as TuiBlock, Borders, List, ListItem, ListState, Paragraph},
};
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::StatefulImage;
use std::io::{self, IsTerminal, Stdout};
use std::path::PathBuf;
use std::time::Duration;
use tui_components::{Toc, TocData, TocItem};
use uuid::Uuid;

use crate::commands::{AppCommand, AppContext};

pub struct Reading {}


// ============================================================================
// Flat TOC entry (format-agnostic, for the Toc widget)
// ============================================================================

struct FlatTocEntry {
    title: String,
    chapter_index: usize,
    depth: u8,
}

// ============================================================================
// Format-agnostic content for rendering
// ============================================================================

#[derive(Clone)]
enum RenderBlock {
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        text: String,
    },
    Code {
        code: String,
        language: Option<String>,
    },
    Quote {
        text: String,
    },
    Separator,
    Image {
        alt: Option<String>,
        data: Option<Vec<u8>>,
    },
}

// ============================================================================
// Reader state
// ============================================================================

struct MouseState {
    pos: Option<(u16, u16)>,
    anchor: Option<(u16, u16)>,
    left_down: bool,
}

impl MouseState {
    fn new() -> Self {
        Self {
            pos: None,
            anchor: None,
            left_down: false,
        }
    }
}

struct BookReaderState {
    reader: AbfReader,
    toc_entries: Vec<FlatTocEntry>,
    toc: Toc,
    show_toc: bool,
    mouse: MouseState,
    debug_log: Vec<String>,
    picker: Option<Picker>,
    render_blocks: Vec<RenderBlock>,
    last_viewport: Option<(u16, u16)>,
}

impl BookReaderState {
    fn new(reader: AbfReader, toc_entries: Vec<FlatTocEntry>, toc: Toc, picker: Option<Picker>) -> Self {
        Self {
            reader,
            toc_entries,
            toc,
            show_toc: false,
            mouse: MouseState::new(),
            debug_log: Vec::new(),
            picker,
            render_blocks: Vec::new(),
            last_viewport: None,
        }
    }

    /// Called each draw cycle with the current terminal area.
    /// Updates viewport, rebuilds page layout on resize, refreshes render blocks.
    fn update_viewport(&mut self, area: ratatui::layout::Rect) {
        // Content area: header(3) + footer(3) = 6 rows consumed; border+padding = 6 cols consumed.
        let content_w = area.width.saturating_sub(6) as usize;
        let content_h = area.height.saturating_sub(6 + 3 + 3) as usize; // header+footer+borders
        let content_h = content_h.max(1);

        let vp = (area.width, area.height);
        if self.last_viewport != Some(vp) {
            self.last_viewport = Some(vp);
            self.dbg(format!("vp {}x{} content {}x{}", area.width, area.height, content_w, content_h));
            self.reader.set_viewport(content_w, content_h);
            let blocks = self.build_render_blocks();
            self.render_blocks = blocks;
        }
    }

    fn build_render_blocks(&mut self) -> Vec<RenderBlock> {
        let content = match self.reader.current_page_content() {
            Ok(c) => c,
            Err(e) => {
                self.dbg(format!("page_content err: {}", e));
                return vec![];
            }
        };
        // Debug: append full page content to log file
        {
            use std::io::Write;
            let page = self.reader.current_position();
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open("/tmp/atlas-debug.log")
            {
                let _ = writeln!(f, "=== page {} ({} chars) ===", page, content.len());
                let _ = writeln!(f, "{}", content);
                let _ = writeln!(f, "=== end page {} ===\n", page);
            }
        }
        let preview: String = content
            .chars()
            .take(60)
            .map(|c| if c == '\n' { '↵' } else { c })
            .collect();
        self.dbg(format!("p{} raw[{}]: {}", self.reader.current_position(), content.len(), preview));
        parse_markdown_to_render_blocks(&content, &self.reader)
    }

    fn dbg(&mut self, msg: impl Into<String>) {
        self.debug_log.push(msg.into());
        if self.debug_log.len() > 20 {
            self.debug_log.remove(0);
        }
    }

    fn page_forward(&mut self) {
        self.reader.next_page();
        self.render_blocks = self.build_render_blocks();
    }

    fn page_backward(&mut self) {
        self.reader.prev_page();
        self.render_blocks = self.build_render_blocks();
    }

    fn goto_chapter(&mut self, index: usize) {
        let _ = self.reader.goto_chapter(index);
        // Force viewport recalc so the new chapter's layout gets cached
        self.last_viewport = None;
        self.reader.reset_viewport();
        let blocks = self.build_render_blocks();
        self.render_blocks = blocks;
    }

    fn toggle_toc(&mut self) {
        self.show_toc = !self.show_toc;
    }

    fn position_percent(&self) -> f32 {
        self.reader.progress() as f32 * 100.0
    }

    fn current_page(&self) -> usize {
        self.reader.current_position() + 1
    }

    fn total_pages(&self) -> usize {
        self.reader.total_positions()
    }

    fn has_next(&self) -> bool {
        self.reader.has_next_page()
    }

    fn has_prev(&self) -> bool {
        self.reader.has_prev_page()
    }
}

// ============================================================================
// AppCommand impl
// ============================================================================

#[async_trait::async_trait]
impl AppCommand for Reading {
    fn command() -> clap::Command {
        Command::new("read")
            .about("Utility for reading books on the terminal")
            .arg(
                Arg::new("file")
                    .help("Path to the book file to read (supports .epub and .abf)")
                    .required(false)
                    .index(1),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        if let Some(file_path) = matches.get_one::<String>("file") {
            let path = PathBuf::from(file_path);

            if !path.exists() {
                eprintln!("Error: File not found: {}", file_path);
                return;
            }

            if let Err(e) = run_abf_reader(path).await {
                eprintln!("Error reading book: {}", e);
            }
        } else {
            let books = match ctx.book_service.list_books(Default::default()).await {
                Ok(books) => books,
                Err(e) => {
                    eprintln!("Error loading books from database: {}", e);
                    return;
                }
            };

            if books.is_empty() {
                println!("No books found in your library.");
                println!("Use 'atlas books add <file>' to add books to your library.");
                return;
            }

            if let Err(e) = run_terminal_ui_async(books, ctx._config.storage.books_path.clone()).await {
                eprintln!("Error running terminal UI: {}", e);
            }
        }
    }
}

// ============================================================================
// ABF reader entry point
// ============================================================================

async fn run_abf_reader(input_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let ext = input_path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();

    let (abf_path, temp_dir) = match ext.as_str() {
        "epub" => {
            let tmp_dir = std::env::temp_dir().join(format!("atlas-{}", Uuid::new_v4()));
            std::fs::create_dir_all(&tmp_dir)?;
            let stem = input_path.file_stem().and_then(|s| s.to_str()).unwrap_or("book");
            let abf_dest = tmp_dir.join(format!("{}.abf", stem));
            let content = convert_epub_to_abf_content(&input_path)?;
            let abf = abf::container::create_abf_from_content(content, &abf_dest)?;
            (abf, Some(tmp_dir))
        }
        "abf" => (input_path.clone(), None),
        other => {
            return Err(format!("Unsupported format: .{}. Supported: .epub, .abf", other).into());
        }
    };

    let book_title = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Book")
        .to_string();

    let result = open_and_run_reader(&abf_path, &book_title).await;

    if let Some(tmp) = temp_dir {
        let _ = std::fs::remove_dir_all(&tmp);
    }

    result
}

async fn open_and_run_reader(
    abf_path: &PathBuf,
    book_title: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let handle = open_abf(abf_path)?;

    // Build TOC before consuming handle into AbfReader
    let toc_entries: Vec<FlatTocEntry> = {
        let manifest = handle.read_manifest();
        let toc = manifest
            .format_data
            .epub
            .as_ref()
            .map(|e| e.toc.as_slice())
            .or_else(|| manifest.format_data.pdf.as_ref().map(|p| p.toc.as_slice()))
            .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.as_slice()))
            .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.as_slice()))
            .unwrap_or(&[]);
        let mut sorted: Vec<_> = toc.iter().collect();
        sorted.sort_by_key(|e| e.spine_order);
        sorted
            .iter()
            .enumerate()
            .map(|(i, e)| FlatTocEntry {
                title: e.title.clone(),
                chapter_index: i,
                depth: e.depth as u8,
            })
            .collect()
    };

    let reader = AbfReader::open(handle)?;

    let (toc, _) = build_toc_and_capacity(book_title, &toc_entries)?;
    let picker = {
        let mut p = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        if std::env::var("TERM_PROGRAM").as_deref() == Ok("iTerm.app") {
            p.set_protocol_type(ProtocolType::Iterm2);
        }
        Some(p)
    };
    // Debug: dump the TOC entries being used by the reader
    {
        let mut debug = String::new();
        debug.push_str(&format!("=== TOC for '{}' ===\n", book_title));
        debug.push_str(&format!("Total entries: {}\n\n", toc_entries.len()));
        for (i, entry) in toc_entries.iter().enumerate() {
            let indent = "  ".repeat(entry.depth as usize);
            debug.push_str(&format!(
                "[{:03}] {}depth={} chapter_index={} title=\"{}\"\n",
                i, indent, entry.depth, entry.chapter_index, entry.title
            ));
        }
        debug.push_str("\n=== Raw manifest TOC ===\n");
        let handle2 = open_abf(abf_path)?;
        let manifest = handle2.read_manifest();
        let raw_toc = manifest
            .format_data
            .epub
            .as_ref()
            .map(|e| e.toc.as_slice())
            .or_else(|| manifest.format_data.pdf.as_ref().map(|p| p.toc.as_slice()))
            .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.as_slice()))
            .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.as_slice()))
            .unwrap_or(&[]);
        for entry in raw_toc {
            let indent = "  ".repeat(entry.depth);
            debug.push_str(&format!(
                "  {}[spine={}] id=\"{}\" depth={} file=\"{}\" title=\"{}\"\n",
                indent, entry.spine_order, entry.id, entry.depth, entry.file, entry.title
            ));
        }
        let _ = std::fs::write("/tmp/atlas-debug.log", &debug);
    }
    let mut state = BookReaderState::new(reader, toc_entries, toc, picker);

    if !io::stdout().is_terminal() {
        return Err("No TTY available".into());
    }

    let mut terminal = setup_terminal()?;
    let result = run_reader_loop(&mut terminal, &mut state).await;
    restore_terminal(&mut terminal)?;
    result
}

// ============================================================================
// Shared reader loop
// ============================================================================

async fn run_reader_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    state: &mut BookReaderState,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        // Compute the terminal size before drawing and update viewport/layout.
        // We use crossterm directly to get the current size reliably.
        {
            let (cols, rows) = crossterm::terminal::size().unwrap_or((80, 24));
            let area = ratatui::layout::Rect { x: 0, y: 0, width: cols, height: rows };
            state.update_viewport(area);
        }
        // Clone to avoid borrow conflict with draw closure
        let render_blocks = state.render_blocks.clone();
        let content_width = state.last_viewport
            .map(|(w, _)| w.saturating_sub(6) as usize)
            .unwrap_or(74);

        terminal.draw(|frame| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(10),
                    Constraint::Length(3),
                ])
                .split(frame.area());

            // Header
            let current = state.current_page();
            let total = state.total_pages();
            let progress = state.position_percent();
            let header_text = format!("Page {}/{}  ({:.1}%)", current, total, progress);
            let header = Paragraph::new(header_text)
                .style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .alignment(Alignment::Center)
                .block(TuiBlock::default().borders(Borders::ALL));
            frame.render_widget(header, chunks[0]);

            // Content — two-phase: text Paragraph + image overlays
            {
                let content_area = chunks[1];
                // inner area: border(1) + padding(2) = 3 offset on each side
                let inner_top = content_area.y + 3;
                let inner_left = content_area.x + 3;
                let inner_width = content_area.width.saturating_sub(6);
                const MAX_IMG_ROWS: u16 = 10;

                let mut all_lines: Vec<Line<'static>> = Vec::new();
                let mut image_overlays: Vec<(Vec<u8>, Rect)> = Vec::new();

                for rb in &render_blocks {
                    if let RenderBlock::Image { alt, data } = rb {
                        if let Some(bytes) = data {
                            let row = inner_top + all_lines.len() as u16;
                            let bottom = content_area.y + content_area.height;
                            let available = bottom.saturating_sub(row).min(MAX_IMG_ROWS);
                            if available > 0 {
                                let rect = Rect {
                                    x: inner_left,
                                    y: row,
                                    width: inner_width,
                                    height: available,
                                };
                                image_overlays.push((bytes.clone(), rect));
                                for _ in 0..available {
                                    all_lines.push(Line::from(""));
                                }
                            }
                        } else {
                            all_lines.push(Line::from(""));
                            let desc = alt.as_deref().unwrap_or("No description");
                            all_lines.push(Line::from(Span::styled(
                                format!("[Image: {}]", desc),
                                Style::default()
                                    .fg(Color::Yellow)
                                    .add_modifier(Modifier::ITALIC),
                            )));
                            all_lines.push(Line::from(""));
                        }
                    } else {
                        render_block_lines(&rb, &mut all_lines, 0, content_width);
                    }
                }

                let content = Paragraph::new(all_lines)
                    .block(
                        TuiBlock::default()
                            .borders(Borders::ALL)
                            .title("Content")
                            .padding(ratatui::widgets::Padding::uniform(2)),
                    )
                    .style(Style::default().fg(Color::White));
                frame.render_widget(content, content_area);

                // Render images overlaid on the blank placeholder rows
                for (bytes, rect) in image_overlays {
                    if let Ok(dyn_img) = img_crate::load_from_memory(&bytes) {
                        if let Some(picker) = &state.picker {
                            let mut img_state = picker.new_resize_protocol(dyn_img);
                            frame.render_stateful_widget(
                                StatefulImage::default(),
                                rect,
                                &mut img_state,
                            );
                        }
                    }
                }
            }

            // Footer
            let nav = format!(
                "←/→ h/l: Page  t: TOC  q: Quit  {}{}",
                if state.has_prev() { "◀ " } else { "  " },
                if state.has_next() { "▶" } else { "" },
            );
            let footer = Paragraph::new(nav)
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray))
                .block(TuiBlock::default().borders(Borders::ALL));
            frame.render_widget(footer, chunks[2]);

            // TOC overlay
            if state.show_toc {
                let popup_area = centered_popup(frame.area(), 70, 80);
                state.toc.render(frame, popup_area);
            }

            // Debug panel
            {
                let area = frame.area();
                let panel_w = 36u16;
                let panel_h = (state.debug_log.len() as u16 + 2).max(4).min(area.height);
                let panel_x = area.width.saturating_sub(panel_w);
                let panel_rect = Rect {
                    x: panel_x,
                    y: 0,
                    width: panel_w,
                    height: panel_h,
                };

                let mouse_header = state
                    .mouse
                    .pos
                    .map(|(c, r)| format!(" DBG  pos=({},{})", c, r))
                    .unwrap_or_else(|| " DBG  pos=(?,?)".to_string());

                let log_lines: Vec<Line<'static>> = state
                    .debug_log
                    .iter()
                    .map(|l| {
                        Line::from(Span::styled(l.clone(), Style::default().fg(Color::Yellow)))
                    })
                    .collect();

                let debug_panel = Paragraph::new(log_lines)
                    .block(
                        TuiBlock::default()
                            .borders(Borders::ALL)
                            .title(mouse_header)
                            .style(Style::default().fg(Color::DarkGray)),
                    )
                    .style(Style::default().fg(Color::Yellow));
                frame.render_widget(debug_panel, panel_rect);
            }
        })?;

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Mouse(mouse) => {
                    let col = mouse.column;
                    let row = mouse.row;
                    state.mouse.pos = Some((col, row));

                    match mouse.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            state.mouse.anchor = Some((col, row));
                            state.mouse.left_down = true;
                            state.dbg(format!("DOWN  col={} row={}", col, row));
                        }
                        MouseEventKind::Drag(MouseButton::Left) => {
                            state.dbg(format!("DRAG  col={} row={}", col, row));
                        }
                        MouseEventKind::Up(MouseButton::Left) => {
                            state.mouse.left_down = false;
                            let anchor = state.mouse.anchor.unwrap_or((col, row));
                            state.dbg(format!(
                                "UP    col={} row={}  anchor=({},{})",
                                col, row, anchor.0, anchor.1
                            ));
                        }
                        MouseEventKind::Moved => {
                            if state.mouse.left_down {
                                state.dbg(format!("MOVE  col={} row={}", col, row));
                            }
                        }
                        MouseEventKind::ScrollDown => {
                            state.dbg(format!("SCROLL_DOWN col={} row={}", col, row));
                            state.page_forward();
                        }
                        MouseEventKind::ScrollUp => {
                            state.dbg(format!("SCROLL_UP col={} row={}", col, row));
                            state.page_backward();
                        }
                        _ => {}
                    }
                }
                Event::Key(key) => {
                    if state.show_toc {
                        match key.code {
                            KeyCode::Esc | KeyCode::Char('t') => state.toggle_toc(),
                            KeyCode::Up | KeyCode::Char('k') => state.toc.select_prev(),
                            KeyCode::Down | KeyCode::Char('j') => state.toc.select_next(),
                            KeyCode::Char(' ') => state.toc.toggle_expand(),
                            KeyCode::Enter => {
                                if let Some(item) = state.toc.selected_item() {
                                    if let Some(idx_str) = item.id.strip_prefix("ch") {
                                        if let Ok(idx) = idx_str.parse::<usize>() {
                                            if let Some(entry) = state.toc_entries.get(idx) {
                                                let chapter_idx = entry.chapter_index;
                                                state.goto_chapter(chapter_idx);
                                                state.show_toc = false;
                                            }
                                        }
                                    }
                                }
                            }
                            KeyCode::Char('q') => break,
                            _ => {}
                        }
                    } else {
                        match key.code {
                            KeyCode::Char('q') => break,
                            KeyCode::Char('t') => state.toggle_toc(),
                            KeyCode::Right | KeyCode::Char('l') => state.page_forward(),
                            KeyCode::Left | KeyCode::Char('h') => state.page_backward(),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }

    Ok(())
}

// ============================================================================
// Content helpers
// ============================================================================

/// Parse a markdown string into render blocks, resolving images via the reader.
///
/// Consecutive non-empty, non-special lines are merged into a single paragraph
/// (standard markdown behaviour). Empty lines act as paragraph separators.
fn parse_markdown_to_render_blocks(markdown: &str, reader: &AbfReader) -> Vec<RenderBlock> {
    let mut blocks: Vec<RenderBlock> = Vec::new();
    let mut in_code_block = false;
    let mut code_buf: Vec<String> = Vec::new();
    let mut code_lang: Option<String> = None;
    let mut para_buf: Vec<String> = Vec::new();

    // Helper: flush accumulated paragraph lines into a single Paragraph block.
    // Lines ending with two trailing spaces (markdown hard break) keep their newline;
    // other consecutive lines are joined with a space.
    let flush_para = |para_buf: &mut Vec<String>, blocks: &mut Vec<RenderBlock>| {
        if para_buf.is_empty() {
            return;
        }
        let mut text = String::new();
        for (i, line) in para_buf.iter().enumerate() {
            if i > 0 {
                // Previous line ended with hard break (two trailing spaces)?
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
            code_lang = if lang.is_empty() {
                None
            } else {
                Some(lang.to_string())
            };
        } else if line.starts_with('#') {
            flush_para(&mut para_buf, &mut blocks);
            let level = line.chars().take_while(|c| *c == '#').count() as u8;
            let text = strip_markdown_escapes(line.trim_start_matches('#').trim());
            blocks.push(RenderBlock::Heading { level, text });
        } else if line.starts_with('>') {
            flush_para(&mut para_buf, &mut blocks);
            let text = strip_markdown_escapes(line.trim_start_matches('>').trim());
            blocks.push(RenderBlock::Quote { text });
        } else if line == "---" {
            flush_para(&mut para_buf, &mut blocks);
            blocks.push(RenderBlock::Separator);
        } else if let Some((alt, path)) = parse_markdown_image(line) {
            flush_para(&mut para_buf, &mut blocks);
            let filename = std::path::Path::new(&path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&path)
                .to_string();
            let data = reader.read_image(&filename).ok();
            blocks.push(RenderBlock::Image {
                alt: if alt.is_empty() { None } else { Some(alt) },
                data,
            });
        } else if line.trim().is_empty() {
            // Empty line = paragraph break
            flush_para(&mut para_buf, &mut blocks);
        } else {
            // Non-special, non-empty line: accumulate into current paragraph
            para_buf.push(line.trim().to_string());
        }
    }

    // Flush remaining paragraph and unclosed code block
    flush_para(&mut para_buf, &mut blocks);

    if in_code_block && !code_buf.is_empty() {
        blocks.push(RenderBlock::Code {
            code: code_buf.join("\n"),
            language: code_lang,
        });
    }

    blocks
}

/// Remove markdown backslash escapes: `\.` → `.`, `\*` → `*`, etc.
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

/// Parse a markdown image line `![alt](path)` → `Some((alt, path))` or `None`.
fn parse_markdown_image(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    if !line.starts_with("![") {
        return None;
    }
    let rest = &line[2..];
    let bracket_end = rest.find(']')?;
    let alt = rest[..bracket_end].to_string();
    let after = rest[bracket_end + 1..].trim_start();
    if !after.starts_with('(') {
        return None;
    }
    let paren = &after[1..];
    let paren_end = paren.find(')')?;
    Some((alt, paren[..paren_end].to_string()))
}

// ============================================================================
// TOC helpers
// ============================================================================

fn build_toc_and_capacity(
    book_title: &str,
    entries: &[FlatTocEntry],
) -> Result<(Toc, usize), Box<dyn std::error::Error>> {
    let capacity = get_terminal_capacity();

    let toc_items: Vec<TocItem> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| TocItem::new(format!("ch{}", i), e.title.clone()).with_level(e.depth))
        .collect();

    let toc_data = TocData::new(book_title, entries.len()).with_items(toc_items);
    Ok((Toc::new(toc_data), capacity))
}

fn get_terminal_capacity() -> usize {
    let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
    let content_height = height.saturating_sub(20) as usize;
    let content_width = width.saturating_sub(6) as usize;
    (content_width * content_height).max(100)
}

// ============================================================================
// Rendering
// ============================================================================

fn render_block_lines(block: &RenderBlock, lines: &mut Vec<Line<'static>>, indent: usize, content_width: usize) {
    let pad = "  ".repeat(indent);
    match block {
        RenderBlock::Heading { level, text } => {
            let style = match level {
                1 => Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
                2 => Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
                _ => Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            };
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(format!("{}{}", pad, text), style)));
            lines.push(Line::from(""));
        }
        RenderBlock::Paragraph { text } => {
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                let wrap_width = content_width.saturating_sub(indent * 2).max(20);
                // Handle hard line breaks (\n) within a paragraph —
                // wrap each segment independently so <br> is honoured.
                for segment in trimmed.split('\n') {
                    let segment = segment.trim_end_matches("  ").trim();
                    if segment.is_empty() {
                        lines.push(Line::from(""));
                    } else {
                        for line in wrap_text(segment, wrap_width) {
                            lines.push(Line::from(format!("{}{}", pad, line)));
                        }
                    }
                }
                // Single blank line after non-empty paragraph only
                let last_blank = lines.last().map(|l| l.spans.is_empty() || l.spans.iter().all(|s| s.content.trim().is_empty())).unwrap_or(false);
                if !last_blank {
                    lines.push(Line::from(""));
                }
            }
        }
        RenderBlock::Code { code, language } => {
            lines.push(Line::from(""));
            let header = language
                .as_deref()
                .map(|l| format!("{}╭─ {} ", pad, l))
                .unwrap_or_else(|| format!("{}╭─ code ", pad));
            lines.push(Line::from(Span::styled(
                header,
                Style::default().fg(Color::DarkGray),
            )));
            for code_line in code.lines() {
                lines.push(Line::from(vec![
                    Span::styled(format!("{}│ ", pad), Style::default().fg(Color::DarkGray)),
                    Span::styled(code_line.to_string(), Style::default().fg(Color::Green)),
                ]));
            }
            lines.push(Line::from(Span::styled(
                format!("{}╰─", pad),
                Style::default().fg(Color::DarkGray),
            )));
            lines.push(Line::from(""));
        }
        RenderBlock::Quote { text } => {
            lines.push(Line::from(""));
            for line in wrap_text(text.trim(), content_width.saturating_sub(indent * 2 + 4).max(20)) {
                lines.push(Line::from(Span::styled(
                    format!("{}┃ {}", pad, line),
                    Style::default().fg(Color::Gray),
                )));
            }
            lines.push(Line::from(""));
        }
        RenderBlock::Separator => {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                format!("{}────────────────────────────────", pad),
                Style::default().fg(Color::DarkGray),
            )));
            lines.push(Line::from(""));
        }
        RenderBlock::Image { alt, data: _ } => {
            lines.push(Line::from(""));
            let desc = alt.as_deref().unwrap_or("No description");
            lines.push(Line::from(Span::styled(
                format!("{}[Image: {}]", pad, desc),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::ITALIC),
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
// Terminal helpers
// ============================================================================

fn setup_terminal() -> Result<Terminal<CrosstermBackend<Stdout>>, io::Error> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    Ok(terminal.show_cursor()?)
}

fn centered_popup(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let popup_width = area.width * percent_x / 100;
    let popup_height = area.height * percent_y / 100;
    let popup_x = (area.width.saturating_sub(popup_width)) / 2;
    let popup_y = (area.height.saturating_sub(popup_height)) / 2;
    Rect {
        x: area.x + popup_x,
        y: area.y + popup_y,
        width: popup_width,
        height: popup_height,
    }
}

// ============================================================================
// Library picker (book grid UI)
// ============================================================================

async fn run_terminal_ui_async(books: Vec<Book>, books_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let mut terminal = setup_terminal()?;
        let selected = run_book_list_picker(&mut terminal, &books, &books_path)?;
        restore_terminal(&mut terminal)?;

        if let Some(path) = selected {
            run_abf_reader(path).await?;
        } else {
            break;
        }
    }
    Ok(())
}

/// Strip trailing `-N` numeric suffix from a file stem (e.g. "book-3" → "book").
fn strip_numeric_suffix(stem: &str) -> Option<&str> {
    // Find last '-' followed by only digits
    let bytes = stem.as_bytes();
    let dash = bytes.iter().rposition(|&b| b == b'-')?;
    let suffix = &stem[dash + 1..];
    if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
        Some(&stem[..dash])
    } else {
        None
    }
}

fn resolve_book_path(book: &Book, books_path: &PathBuf) -> Option<PathBuf> {
    // 1. Prefer stored ABF path if it exists on disk
    if let Some(p) = &book.metadata.abf_package_path {
        if p.exists() { return Some(p.clone()); }
        // Try relative to books_path
        if let Some(fname) = p.file_name() {
            let rel = books_path.join(fname);
            if rel.exists() { return Some(rel); }
        }
    }
    // 2. Try file_path (epub or abf)
    if let Some(p) = &book.metadata.file_path {
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if matches!(ext.as_str(), "epub" | "abf") {
            // Exact stored path
            if p.exists() { return Some(p.clone()); }

            // Same filename relative to books_path
            if let Some(fname) = p.file_name() {
                let rel = books_path.join(fname);
                if rel.exists() { return Some(rel); }

                // Strip trailing -N suffix and try again (e.g. "book-3.epub" → "book.epub")
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                if let Some(clean_stem) = strip_numeric_suffix(stem) {
                    let clean_name = format!("{}.{}", clean_stem, ext);
                    let rel_clean = books_path.join(&clean_name);
                    if rel_clean.exists() { return Some(rel_clean); }
                }
            }
        }
    }
    // 3. Scan books_path for any epub with a name matching book title slug
    None
}

fn run_book_list_picker(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    books: &[Book],
    books_path: &PathBuf,
) -> Result<Option<PathBuf>, io::Error> {
    let mut list_state = ListState::default();
    if !books.is_empty() {
        list_state.select(Some(0));
    }
    let mut status_msg: Option<String> = None;

    loop {
        let msg = status_msg.clone();
        terminal.draw(|frame| {
            let area = frame.area();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(1), Constraint::Length(2)])
                .split(area);

            let header = Paragraph::new("Atlas — Book Library")
                .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                .block(TuiBlock::default().borders(Borders::ALL));
            frame.render_widget(header, chunks[0]);

            let items: Vec<ListItem> = books
                .iter()
                .map(|book| {
                    let status = match book.read_status {
                        ReadStatus::Finished => ("✓", Color::DarkGray),
                        ReadStatus::Reading => ("~", Color::Cyan),
                        ReadStatus::Abandoned => ("!", Color::DarkGray),
                        _ => (" ", Color::White),
                    };
                    let author_str = book.author.as_deref().unwrap_or("");
                    let line = Line::from(vec![
                        Span::styled(format!("{} ", status.0), Style::default().fg(status.1)),
                        Span::styled(book.title.clone(), Style::default().fg(Color::White)),
                        Span::styled(
                            if author_str.is_empty() { String::new() } else { format!("  {}", author_str) },
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]);
                    ListItem::new(line)
                })
                .collect();

            let list = List::new(items)
                .block(TuiBlock::default().borders(Borders::ALL).title("Books"))
                .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
                .highlight_symbol("► ");
            frame.render_stateful_widget(list, chunks[1], &mut list_state);

            let footer_text = if let Some(ref err) = msg {
                format!(" {}", err)
            } else {
                " ↑/↓ navigate  Enter open  q quit".to_string()
            };
            let footer_style = if msg.is_some() {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            let footer = Paragraph::new(footer_text).style(footer_style);
            frame.render_widget(footer, chunks[2]);
        })?;

        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                status_msg = None;
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(None),
                    KeyCode::Down | KeyCode::Char('j') => {
                        let i = list_state.selected().unwrap_or(0);
                        let next = if i + 1 < books.len() { i + 1 } else { i };
                        list_state.select(Some(next));
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        let i = list_state.selected().unwrap_or(0);
                        let prev = if i > 0 { i - 1 } else { 0 };
                        list_state.select(Some(prev));
                    }
                    KeyCode::Enter => {
                        if let Some(i) = list_state.selected() {
                            if let Some(book) = books.get(i) {
                                if let Some(path) = resolve_book_path(book, books_path) {
                                    return Ok(Some(path));
                                } else {
                                    let abf = book.metadata.abf_package_path.as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| "none".to_string());
                                    let src = book.metadata.file_path.as_ref()
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| "none".to_string());
                                    status_msg = Some(format!("File not found — abf: {}  src: {}", abf, src));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}
