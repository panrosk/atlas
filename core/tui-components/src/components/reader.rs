use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

/// A reader component for displaying markdown/text content with pagination
///
/// Provides:
/// - Viewport-aware text wrapping and pagination
/// - Header with title and metadata
/// - Footer with progress bar and page indicator
/// - Help overlay with keyboard shortcuts
pub struct MarkdownReader {
    content: String,
    title: String,
    source_domain: Option<String>,
    pages: Vec<String>,
    current_page: usize,
    total_pages: usize,
    viewport: Viewport,
    show_help: bool,
}

/// Viewport dimensions for pagination
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub width: usize,
    pub height: usize,
    /// Height available for content (excluding header/footer)
    pub content_height: usize,
    /// Width available for content (accounting for margins)
    pub content_width: usize,
}

impl Viewport {
    pub fn new(width: u16, height: u16) -> Self {
        let width = width as usize;
        let height = height as usize;

        // Reserve space for header (1 line + border)
        let header_height = 3;
        // Reserve space for footer (1 line + border)
        let footer_height = 3;
        // Reserve margins on sides
        let horizontal_margin = 2;

        let content_height = height.saturating_sub(header_height + footer_height);
        let content_width = width.saturating_sub(horizontal_margin * 2);

        Self {
            width,
            height,
            content_height: content_height.max(5),
            content_width: content_width.max(20),
        }
    }
}

/// Data structure for initializing the reader
#[derive(Debug, Clone)]
pub struct ReaderData {
    pub content: String,
    pub title: String,
    pub source_domain: Option<String>,
    pub initial_page: usize,
}

impl MarkdownReader {
    /// Create a new MarkdownReader with the given content and viewport
    pub fn new(data: ReaderData, viewport: Viewport) -> Self {
        let mut reader = Self {
            content: data.content.clone(),
            title: data.title,
            source_domain: data.source_domain,
            pages: Vec::new(),
            current_page: data.initial_page,
            total_pages: 0,
            viewport,
            show_help: false,
        };

        reader.paginate();
        reader
    }

    /// Paginate the content based on current viewport
    fn paginate(&mut self) {
        self.pages = paginate_content(
            &self.content,
            self.viewport.content_width,
            self.viewport.content_height,
        );
        self.total_pages = self.pages.len().max(1);

        // Ensure current page is within bounds
        if self.current_page >= self.total_pages {
            self.current_page = self.total_pages.saturating_sub(1);
        }
    }

    /// Update viewport dimensions and re-paginate
    pub fn update_viewport(&mut self, width: u16, height: u16) {
        self.viewport = Viewport::new(width, height);
        self.paginate();
    }

    /// Get the current page content
    pub fn current_page_content(&self) -> &str {
        self.pages
            .get(self.current_page)
            .map(|s| s.as_str())
            .unwrap_or("")
    }

    /// Navigate to the next page
    /// Returns true if navigation occurred, false if already at last page
    pub fn next_page(&mut self) -> bool {
        if self.current_page + 1 < self.total_pages {
            self.current_page += 1;
            true
        } else {
            false
        }
    }

    /// Navigate to the previous page
    /// Returns true if navigation occurred, false if already at first page
    pub fn prev_page(&mut self) -> bool {
        if self.current_page > 0 {
            self.current_page -= 1;
            true
        } else {
            false
        }
    }

    /// Jump to the first page
    pub fn goto_first(&mut self) {
        self.current_page = 0;
    }

    /// Jump to the last page
    pub fn goto_last(&mut self) {
        self.current_page = self.total_pages.saturating_sub(1);
    }

    /// Jump to a specific page (0-indexed)
    pub fn goto_page(&mut self, page: usize) {
        self.current_page = page.min(self.total_pages.saturating_sub(1));
    }

    /// Get current page index (0-indexed)
    pub fn current_page_index(&self) -> usize {
        self.current_page
    }

    /// Get total number of pages
    pub fn total_pages(&self) -> usize {
        self.total_pages
    }

    /// Get reading progress as a value between 0.0 and 1.0
    pub fn progress(&self) -> f64 {
        if self.total_pages == 0 {
            0.0
        } else {
            self.current_page as f64 / (self.total_pages - 1).max(1) as f64
        }
    }

    /// Toggle help overlay
    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    /// Hide help overlay
    pub fn hide_help(&mut self) {
        self.show_help = false;
    }

    /// Check if help is currently shown
    pub fn is_showing_help(&self) -> bool {
        self.show_help
    }

    /// Render the reader to the frame
    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();

        // Clear the background
        frame.render_widget(Clear, area);

        if self.show_help {
            self.render_help(frame, area);
        } else {
            // Split area into header, content, footer
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3), // Header with border
                    Constraint::Min(5),    // Content
                    Constraint::Length(3), // Footer with border
                ])
                .split(area);

            self.render_header(frame, chunks[0]);
            self.render_content(frame, chunks[1]);
            self.render_footer(frame, chunks[2]);
        }
    }

    /// Render the header with title and domain
    fn render_header(&self, frame: &mut Frame, area: Rect) {
        let title = if let Some(domain) = &self.source_domain {
            format!("{} ({})", self.title, domain)
        } else {
            self.title.clone()
        };

        let header = Paragraph::new(title)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Blue)),
            )
            .alignment(Alignment::Center);

        frame.render_widget(header, area);
    }

    /// Render the main content area
    fn render_content(&self, frame: &mut Frame, area: Rect) {
        let content = self.current_page_content();

        let text = Text::from(content.to_string());
        let paragraph = Paragraph::new(text)
            .block(
                Block::default()
                    .borders(Borders::LEFT | Borders::RIGHT)
                    .border_style(Style::default().fg(Color::Gray)),
            )
            .wrap(Wrap { trim: false });

        frame.render_widget(paragraph, area);
    }

    /// Render the footer with progress bar and page indicator
    fn render_footer(&self, frame: &mut Frame, area: Rect) {
        let progress = self.progress();
        let progress_bar = render_progress_bar(progress, 20);

        let page_info = format!("{} / {}", self.current_page + 1, self.total_pages);
        let help_hint = "Press ? for help";

        let footer_text = format!("{}  {}  {}", progress_bar, page_info, help_hint);

        let footer = Paragraph::new(footer_text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Blue)),
            )
            .alignment(Alignment::Center);

        frame.render_widget(footer, area);
    }

    /// Render help overlay
    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help_text = vec![
            Line::from(vec![Span::styled(
                "Keyboard Shortcuts",
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(Color::Yellow),
            )]),
            Line::from(""),
            Line::from("Navigation:"),
            Line::from("  →, n, Space  - Next page"),
            Line::from("  ←, p         - Previous page"),
            Line::from("  g, Home      - Go to first page"),
            Line::from("  G, End       - Go to last page"),
            Line::from(""),
            Line::from("Other:"),
            Line::from("  ?, h         - Toggle this help"),
            Line::from("  q, Esc       - Save and quit"),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Press any key to close",
                Style::default().fg(Color::Gray),
            )]),
        ];

        let help = Paragraph::new(Text::from(help_text)).block(
            Block::default()
                .title("Help")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        );

        // Center the help box
        let help_area = center_rect(area, 50, 70);
        frame.render_widget(Clear, help_area);
        frame.render_widget(help, help_area);
    }
}

/// Paginate content into pages based on viewport dimensions
fn paginate_content(content: &str, content_width: usize, content_height: usize) -> Vec<String> {
    let mut pages = Vec::new();
    let mut current_page = String::new();
    let mut current_lines = 0usize;

    for line in content.lines() {
        // Calculate how many lines this content line will take
        let line_count = estimate_line_count(line, content_width);

        if current_lines + line_count > content_height && !current_page.is_empty() {
            // Start a new page
            pages.push(current_page);
            current_page = String::new();
            current_lines = 0;
        }

        if !current_page.is_empty() {
            current_page.push('\n');
        }
        current_page.push_str(line);
        current_lines += line_count;
    }

    // Don't forget the last page
    if !current_page.is_empty() {
        pages.push(current_page);
    }

    // Ensure at least one page
    if pages.is_empty() {
        pages.push(String::new());
    }

    pages
}

/// Estimate how many terminal lines a content line will take
fn estimate_line_count(line: &str, content_width: usize) -> usize {
    if line.is_empty() {
        return 1;
    }

    let char_count = line.chars().count();
    if char_count == 0 {
        return 1;
    }

    // Calculate wrapped lines
    (char_count + content_width - 1) / content_width
}

/// Render a progress bar string
fn render_progress_bar(progress: f64, width: usize) -> String {
    let filled = (progress * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;

    format!(
        "[{}{}] {:.0}%",
        "█".repeat(filled),
        "░".repeat(empty),
        progress * 100.0
    )
}

/// Calculate a centered rectangle within the given area
fn center_rect(area: Rect, percent_x: u16, percent_y: u16) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paginate_empty_content() {
        let pages = paginate_content("", 80, 20);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0], "");
    }

    #[test]
    fn test_paginate_single_page() {
        let content = "Line 1\nLine 2\nLine 3";
        let pages = paginate_content(content, 80, 20);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0], content);
    }

    #[test]
    fn test_paginate_multiple_pages() {
        // Create content that will span multiple pages
        let lines: Vec<String> = (0..30).map(|i| format!("Line {}", i)).collect();
        let content = lines.join("\n");

        let pages = paginate_content(&content, 80, 10);
        assert!(
            pages.len() > 1,
            "Content should be paginated into multiple pages"
        );
    }

    #[test]
    fn test_viewport_calculation() {
        let vp = Viewport::new(100, 30);
        assert!(vp.content_width > 0);
        assert!(vp.content_height > 0);
        assert!(vp.content_width < vp.width);
        assert!(vp.content_height < vp.height);
    }

    #[test]
    fn test_progress_bar() {
        let bar = render_progress_bar(0.5, 10);
        assert!(bar.contains("50%"));
        assert!(bar.contains('█'));
        assert!(bar.contains('░'));
    }

    #[test]
    fn test_reader_navigation() {
        let data = ReaderData {
            content: (0..100)
                .map(|i| format!("Line {}", i))
                .collect::<Vec<_>>()
                .join("\n"),
            title: "Test".to_string(),
            source_domain: None,
            initial_page: 0,
        };

        let vp = Viewport::new(80, 10);
        let mut reader = MarkdownReader::new(data, vp);

        assert_eq!(reader.current_page_index(), 0);

        // Navigate forward
        while reader.next_page() {}
        let last_page = reader.current_page_index();
        assert!(last_page > 0);

        // Try to go past last page
        assert!(!reader.next_page());

        // Go back
        assert!(reader.prev_page());
        assert_eq!(reader.current_page_index(), last_page - 1);

        // Go to first
        reader.goto_first();
        assert_eq!(reader.current_page_index(), 0);

        // Go to last
        reader.goto_last();
        assert_eq!(reader.current_page_index(), last_page);
    }

    #[test]
    fn test_reader_progress() {
        let data = ReaderData {
            content: (0..100)
                .map(|i| format!("Line {}", i))
                .collect::<Vec<_>>()
                .join("\n"),
            title: "Test".to_string(),
            source_domain: None,
            initial_page: 0,
        };

        let vp = Viewport::new(80, 10);
        let mut reader = MarkdownReader::new(data, vp);

        // At start, progress should be 0
        assert_eq!(reader.progress(), 0.0);

        // Navigate to end
        reader.goto_last();
        assert_eq!(reader.progress(), 1.0);
    }
}
