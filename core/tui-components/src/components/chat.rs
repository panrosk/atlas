use arboard::Clipboard;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

// ============================================================================
// Chat message types
// ============================================================================

#[derive(Debug, Clone)]
pub enum ToolStatus {
    Running,
    Done,
    Error,
}

#[derive(Debug, Clone)]
pub enum ChatMessage {
    User {
        text: String,
    },
    Assistant {
        text: String,
        is_streaming: bool,
    },
    ToolExecution {
        name: String,
        input_summary: String,
        output_summary: String,
        status: ToolStatus,
    },
    Reader {
        chapter_title: String,
        chapter_index: usize,
        total_chapters: usize,
        progress: f64,
        content: String,
    },
    SystemInfo {
        text: String,
    },
}

impl ChatMessage {
    /// Returns plain-text content suitable for clipboard copy.
    fn to_plain_text(&self) -> String {
        match self {
            ChatMessage::User { text } => format!("You: {}", text),
            ChatMessage::Assistant { text, .. } => text.clone(),
            ChatMessage::ToolExecution { name, input_summary, output_summary, .. } => {
                if input_summary.is_empty() {
                    format!("[{}] {}", name, output_summary)
                } else {
                    format!("[{}] {} → {}", name, input_summary, output_summary)
                }
            }
            ChatMessage::Reader { chapter_title, chapter_index, content, .. } => {
                format!("Chapter {}: {}\n\n{}", chapter_index + 1, chapter_title, content)
            }
            ChatMessage::SystemInfo { text } => text.clone(),
        }
    }
}

// ============================================================================
// Copy mode
// ============================================================================

#[derive(Debug, Clone)]
pub struct CopyMode {
    /// Which message index the cursor is on.
    pub cursor: usize,
}

// ============================================================================
// Chat state
// ============================================================================

pub struct ChatState {
    pub messages: Vec<ChatMessage>,
    pub input_buffer: String,
    pub scroll_offset: u16,
    pub is_streaming: bool,
    pub model_name: String,
    pub copy_mode: Option<CopyMode>,
    auto_scroll: bool,
    content_height: u16,
    /// Submitted inputs, oldest first.
    input_history: Vec<String>,
    /// `None` means we're editing a fresh buffer (not browsing history).
    /// `Some(i)` means we're viewing `input_history[i]`.
    history_cursor: Option<usize>,
    /// Saved draft while browsing history so we can restore it on ↓ past end.
    history_draft: String,
}

impl ChatState {
    pub fn new(model_name: String) -> Self {
        Self {
            messages: Vec::new(),
            input_buffer: String::new(),
            scroll_offset: 0,
            is_streaming: false,
            model_name,
            copy_mode: None,
            auto_scroll: true,
            content_height: 0,
            input_history: Vec::new(),
            history_cursor: None,
            history_draft: String::new(),
        }
    }

    pub fn add_message(&mut self, message: ChatMessage) {
        if let ChatMessage::Assistant { is_streaming, .. } = &message {
            self.is_streaming = *is_streaming;
        }
        let is_reader = matches!(message, ChatMessage::Reader { .. });
        self.messages.push(message);
        if self.auto_scroll && !is_reader {
            self.scroll_to_bottom();
        }
    }

    pub fn append_to_streaming(&mut self, delta: &str) {
        // If the last message is not a streaming assistant, start a new one.
        // This handles the case where tool execution messages were pushed after
        // the previous assistant block, and the model is now responding.
        match self.messages.last() {
            Some(ChatMessage::Assistant { is_streaming: true, .. }) => {}
            _ => {
                self.messages.push(ChatMessage::Assistant {
                    text: String::new(),
                    is_streaming: true,
                });
            }
        }
        if let Some(ChatMessage::Assistant { text, .. }) = self.messages.last_mut() {
            text.push_str(delta);
            if self.auto_scroll {
                self.scroll_to_bottom();
            }
        }
    }

    pub fn finish_streaming(&mut self) {
        if let Some(ChatMessage::Assistant { is_streaming, .. }) = self.messages.last_mut() {
            *is_streaming = false;
        }
        self.is_streaming = false;
    }

    pub fn clear_input(&mut self) -> String {
        let text = std::mem::take(&mut self.input_buffer);
        if !text.is_empty() {
            self.input_history.push(text.clone());
        }
        self.history_cursor = None;
        self.history_draft = String::new();
        text
    }

    /// Navigate to the previous input (↑ in a shell).
    pub fn history_prev(&mut self) {
        if self.input_history.is_empty() {
            return;
        }
        let new_cursor = match self.history_cursor {
            None => {
                // Save draft before we start browsing.
                self.history_draft = self.input_buffer.clone();
                self.input_history.len() - 1
            }
            Some(0) => 0, // already at oldest — clamp
            Some(i) => i - 1,
        };
        self.history_cursor = Some(new_cursor);
        self.input_buffer = self.input_history[new_cursor].clone();
    }

    /// Navigate to the next input (↓ in a shell).
    pub fn history_next(&mut self) {
        match self.history_cursor {
            None => {} // not browsing
            Some(i) if i + 1 >= self.input_history.len() => {
                // Past the newest — restore draft.
                self.history_cursor = None;
                self.input_buffer = std::mem::take(&mut self.history_draft);
            }
            Some(i) => {
                self.history_cursor = Some(i + 1);
                self.input_buffer = self.input_history[i + 1].clone();
            }
        }
    }

    pub fn scroll_up(&mut self, amount: u16) {
        self.auto_scroll = false;
        self.scroll_offset = self.scroll_offset.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: u16) {
        self.scroll_offset = self.scroll_offset.saturating_add(amount);
        if self.is_at_bottom() {
            self.auto_scroll = true;
        }
    }

    pub fn scroll_to_bottom(&mut self) {
        let total = self.total_content_lines();
        self.scroll_offset = total.saturating_sub(self.content_height);
        self.auto_scroll = true;
    }

    pub fn is_at_bottom(&self) -> bool {
        let total = self.total_content_lines();
        self.scroll_offset >= total.saturating_sub(self.content_height)
    }

    fn total_content_lines(&self) -> u16 {
        let mut lines: u16 = 0;
        for msg in &self.messages {
            lines += message_line_count(msg);
            lines += 1; // spacing between messages
        }
        lines
    }

    pub fn set_content_height(&mut self, height: u16) {
        self.content_height = height;
    }

    // ---- copy mode helpers ----

    /// Enter copy mode, placing the cursor on the last message.
    pub fn enter_copy_mode(&mut self) {
        if self.messages.is_empty() {
            return;
        }
        self.copy_mode = Some(CopyMode {
            cursor: self.messages.len() - 1,
        });
    }

    pub fn exit_copy_mode(&mut self) {
        self.copy_mode = None;
    }

    pub fn copy_cursor_up(&mut self) {
        if let Some(cm) = &mut self.copy_mode {
            if cm.cursor > 0 {
                cm.cursor -= 1;
            }
        }
    }

    pub fn copy_cursor_down(&mut self) {
        if let Some(cm) = &mut self.copy_mode {
            let max = self.messages.len().saturating_sub(1);
            if cm.cursor < max {
                cm.cursor += 1;
            }
        }
    }

    /// Copy the message under the cursor to the system clipboard.
    /// Returns `true` on success.
    pub fn yank_current(&self) -> bool {
        let cursor = match &self.copy_mode {
            Some(cm) => cm.cursor,
            None => return false,
        };
        let text = match self.messages.get(cursor) {
            Some(msg) => msg.to_plain_text(),
            None => return false,
        };
        match Clipboard::new() {
            Ok(mut cb) => cb.set_text(text).is_ok(),
            Err(_) => false,
        }
    }
}

fn message_line_count(msg: &ChatMessage) -> u16 {
    match msg {
        ChatMessage::User { text } => {
            1 + text.lines().count().max(1) as u16
        }
        ChatMessage::Assistant { text, .. } => {
            1 + text.lines().count().max(1) as u16
        }
        ChatMessage::ToolExecution { .. } => {
            4 // bordered block: top border + name + result + bottom border
        }
        ChatMessage::Reader { content, .. } => {
            3 + content.lines().count().max(1) as u16 // header + content lines + footer
        }
        ChatMessage::SystemInfo { .. } => 1,
    }
}

// ============================================================================
// Chat view rendering
// ============================================================================

pub struct ChatView;

impl ChatView {
    pub fn render(frame: &mut Frame, area: Rect, state: &mut ChatState) {
        let layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // header
                Constraint::Min(1),    // messages
                Constraint::Length(3), // input
            ])
            .split(area);

        state.set_content_height(layout[1].height.saturating_sub(2));

        Self::render_header(frame, layout[0], state);
        Self::render_messages(frame, layout[1], state);
        Self::render_input(frame, layout[2], state);
    }

    fn render_header(frame: &mut Frame, area: Rect, state: &ChatState) {
        let status = if state.copy_mode.is_some() {
            Span::styled("COPY  y=yank  ↑↓=move  esc=exit", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        } else if state.is_streaming {
            Span::styled("● streaming", Style::default().fg(Color::Yellow))
        } else {
            Span::styled("●", Style::default().fg(Color::Green))
        };

        let title_line = Line::from(vec![
            Span::styled("Atlas AI", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("  ·  "),
            Span::styled(state.model_name.clone(), Style::default().fg(Color::DarkGray)),
            Span::raw("  "),
            status,
        ]);

        let header = Paragraph::new(title_line)
            .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Color::DarkGray)));

        frame.render_widget(header, area);
    }

    fn render_messages(frame: &mut Frame, area: Rect, state: &ChatState) {
        let copy_cursor = state.copy_mode.as_ref().map(|cm| cm.cursor);

        // We need to know the starting line index for each message so we can
        // apply per-line highlighting.  Build the lines, tagging which belong
        // to the cursor message.
        let mut lines: Vec<Line<'static>> = Vec::new();

        for (msg_idx, msg) in state.messages.iter().enumerate() {
            let is_selected = copy_cursor == Some(msg_idx);
            let highlight_style = if is_selected {
                Style::default().bg(Color::DarkGray).fg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let msg_start = lines.len();
            match msg {
                ChatMessage::User { text } => {
                    lines.push(Line::from(vec![
                        Span::styled("You: ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD)),
                    ]));
                    for l in text.lines() {
                        lines.push(Line::from(l.to_string()));
                    }
                }
                ChatMessage::Assistant { text, is_streaming } => {
                    lines.push(Line::from(vec![
                        Span::styled("AI: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                    ]));
                    Self::render_markdown_lines(text, &mut lines);
                    if *is_streaming {
                        if let Some(last) = lines.last_mut() {
                            let mut spans = last.spans.clone();
                            spans.push(Span::styled("█", Style::default().fg(Color::White)));
                            *last = Line::from(spans);
                        }
                    }
                }
                ChatMessage::ToolExecution { name, input_summary, output_summary, status } => {
                    let status_icon = match status {
                        ToolStatus::Running => Span::styled("⟳ ", Style::default().fg(Color::Yellow)),
                        ToolStatus::Done => Span::styled("✓ ", Style::default().fg(Color::Green)),
                        ToolStatus::Error => Span::styled("✗ ", Style::default().fg(Color::Red)),
                    };

                    lines.push(Line::from(vec![
                        Span::styled("┌─ ", Style::default().fg(Color::DarkGray)),
                        Span::styled(name.clone(), Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
                        Span::styled(" ─", Style::default().fg(Color::DarkGray)),
                    ]));
                    if !input_summary.is_empty() {
                        lines.push(Line::from(vec![
                            Span::styled("│ ", Style::default().fg(Color::DarkGray)),
                            Span::raw(input_summary.clone()),
                        ]));
                    }
                    lines.push(Line::from(vec![
                        Span::styled("│ ", Style::default().fg(Color::DarkGray)),
                        status_icon,
                        Span::raw(output_summary.clone()),
                    ]));
                    lines.push(Line::from(vec![
                        Span::styled("└───────────────────────", Style::default().fg(Color::DarkGray)),
                    ]));
                }
                ChatMessage::Reader { chapter_title, chapter_index, total_chapters, progress, content } => {
                    // Header bar
                    lines.push(Line::from(vec![
                        Span::styled("📖 ", Style::default()),
                        Span::styled(
                            format!("Chapter {} of {}  —  {}", chapter_index + 1, total_chapters, chapter_title),
                            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                        ),
                    ]));
                    lines.push(Line::from(vec![
                        Span::styled(
                            "─".repeat(60),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]));
                    // Content lines
                    for line in content.lines().take(200) {
                        if line.starts_with('#') {
                            let level = line.chars().take_while(|c| *c == '#').count();
                            let text = line.trim_start_matches('#').trim().to_string();
                            lines.push(Line::from(Span::styled(
                                text,
                                Style::default()
                                    .fg(Color::White)
                                    .add_modifier(if level == 1 { Modifier::BOLD | Modifier::UNDERLINED } else { Modifier::BOLD }),
                            )));
                        } else if line.trim().is_empty() {
                            lines.push(Line::from(""));
                        } else {
                            lines.push(Line::from(line.to_string()));
                        }
                    }
                    // Footer bar
                    lines.push(Line::from(vec![
                        Span::styled(
                            "─".repeat(60),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]));
                    lines.push(Line::from(vec![
                        Span::styled(
                            format!("{:.1}% through book", progress * 100.0),
                            Style::default().fg(Color::DarkGray),
                        ),
                    ]));
                }
                ChatMessage::SystemInfo { text } => {
                    lines.push(Line::from(vec![
                        Span::styled("ℹ ", Style::default().fg(Color::Blue)),
                        Span::styled(text.clone(), Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)),
                    ]));
                }
            }
            lines.push(Line::from("")); // spacing between messages

            // Apply highlight style to all lines belonging to this message.
            if is_selected {
                for line in &mut lines[msg_start..] {
                    *line = apply_line_style(line.clone(), highlight_style);
                }
            }
        }

        let text = Text::from(lines);
        let messages = Paragraph::new(text)
            .scroll((state.scroll_offset, 0))
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(Borders::NONE));

        frame.render_widget(messages, area);
    }

    fn render_markdown_lines(text: &str, lines: &mut Vec<Line<'static>>) {
        for line in text.lines() {
            if line.starts_with("### ") {
                lines.push(Line::from(Span::styled(
                    line[4..].to_string(),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                )));
            } else if line.starts_with("## ") {
                lines.push(Line::from(Span::styled(
                    line[3..].to_string(),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                )));
            } else if line.starts_with("# ") {
                lines.push(Line::from(Span::styled(
                    line[2..].to_string(),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
                )));
            } else if line.starts_with("```") {
                lines.push(Line::from(Span::styled(
                    line.to_string(),
                    Style::default().fg(Color::DarkGray),
                )));
            } else if line.starts_with("- ") || line.starts_with("* ") {
                lines.push(Line::from(vec![
                    Span::raw("  "),
                    Span::styled("• ", Style::default().fg(Color::DarkGray)),
                    Span::raw(line[2..].to_string()),
                ]));
            } else if line.starts_with("> ") {
                lines.push(Line::from(vec![
                    Span::styled("│ ", Style::default().fg(Color::DarkGray)),
                    Span::styled(line[2..].to_string(), Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)),
                ]));
            } else {
                lines.push(Line::from(Self::parse_inline_markdown(line)));
            }
        }
    }

    fn parse_inline_markdown(text: &str) -> Vec<Span<'static>> {
        let mut spans = Vec::new();
        let mut remaining = text;

        while !remaining.is_empty() {
            if let Some(pos) = remaining.find("**") {
                if pos > 0 {
                    spans.push(Span::raw(remaining[..pos].to_string()));
                }
                remaining = &remaining[pos + 2..];
                if let Some(end) = remaining.find("**") {
                    spans.push(Span::styled(
                        remaining[..end].to_string(),
                        Style::default().add_modifier(Modifier::BOLD),
                    ));
                    remaining = &remaining[end + 2..];
                } else {
                    spans.push(Span::raw("**".to_string()));
                }
            } else if let Some(pos) = remaining.find('*') {
                if pos > 0 {
                    spans.push(Span::raw(remaining[..pos].to_string()));
                }
                remaining = &remaining[pos + 1..];
                if let Some(end) = remaining.find('*') {
                    spans.push(Span::styled(
                        remaining[..end].to_string(),
                        Style::default().add_modifier(Modifier::ITALIC),
                    ));
                    remaining = &remaining[end + 1..];
                } else {
                    spans.push(Span::raw("*".to_string()));
                }
            } else if let Some(pos) = remaining.find('`') {
                if pos > 0 {
                    spans.push(Span::raw(remaining[..pos].to_string()));
                }
                remaining = &remaining[pos + 1..];
                if let Some(end) = remaining.find('`') {
                    spans.push(Span::styled(
                        remaining[..end].to_string(),
                        Style::default().fg(Color::Yellow),
                    ));
                    remaining = &remaining[end + 1..];
                } else {
                    spans.push(Span::raw("`".to_string()));
                }
            } else {
                spans.push(Span::raw(remaining.to_string()));
                break;
            }
        }

        if spans.is_empty() {
            spans.push(Span::raw(String::new()));
        }
        spans
    }

    fn render_input(frame: &mut Frame, area: Rect, state: &ChatState) {
        let input_text = if state.copy_mode.is_some() {
            Line::from(vec![
                Span::styled("  y / enter", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled(" copy  ", Style::default().fg(Color::DarkGray)),
                Span::styled("↑↓", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled(" move  ", Style::default().fg(Color::DarkGray)),
                Span::styled("esc", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled(" exit copy mode", Style::default().fg(Color::DarkGray)),
            ])
        } else if state.is_streaming {
            Line::from(vec![
                Span::styled("> ", Style::default().fg(Color::DarkGray)),
                Span::styled("waiting...", Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)),
            ])
        } else {
            Line::from(vec![
                Span::styled("> ", Style::default().fg(Color::Cyan)),
                Span::raw(state.input_buffer.clone()),
                Span::styled("_", Style::default().fg(Color::White).add_modifier(Modifier::SLOW_BLINK)),
            ])
        };

        let input = Paragraph::new(input_text)
            .block(Block::default().borders(Borders::TOP).border_style(Style::default().fg(Color::DarkGray)));

        frame.render_widget(input, area);
    }
}

/// Re-apply a background/foreground style across all spans in a line.
fn apply_line_style(line: Line<'static>, style: Style) -> Line<'static> {
    let spans: Vec<Span<'static>> = line
        .spans
        .into_iter()
        .map(|s| {
            Span::styled(s.content, s.style.patch(style))
        })
        .collect();
    Line::from(spans)
}

// ============================================================================
// Mock data for testing
// ============================================================================

pub fn mock_chat_state() -> ChatState {
    let mut state = ChatState::new("claude-sonnet-4-5".to_string());

    state.add_message(ChatMessage::User {
        text: "What books do I have about Rust?".to_string(),
    });

    state.add_message(ChatMessage::ToolExecution {
        name: "search_books".to_string(),
        input_summary: "query: \"Rust\"".to_string(),
        output_summary: "3 results".to_string(),
        status: ToolStatus::Done,
    });

    state.add_message(ChatMessage::Assistant {
        text: "I found **3 books** about Rust:\n\n\
               - *The Rust Programming Language*\n\
               - *Rust in Action*\n\
               - *Programming Rust, 2nd Edition*\n\n\
               Would you like to open one of them?"
            .to_string(),
        is_streaming: false,
    });

    state
}

pub fn mock_streaming_state() -> ChatState {
    let mut state = ChatState::new("claude-sonnet-4".to_string());

    state.add_message(ChatMessage::User {
        text: "Summarize my reading this week".to_string(),
    });

    state.add_message(ChatMessage::ToolExecution {
        name: "reading_stats".to_string(),
        input_summary: "period: \"this_week\"".to_string(),
        output_summary: String::new(),
        status: ToolStatus::Running,
    });

    state.add_message(ChatMessage::Assistant {
        text: "Based on your reading stats, you".to_string(),
        is_streaming: true,
    });

    state
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn test_render_mock_chat_state() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut state = mock_chat_state();

        terminal
            .draw(|frame| {
                ChatView::render(frame, frame.area(), &mut state);
            })
            .unwrap();
    }

    #[test]
    fn test_render_streaming_state() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut state = mock_streaming_state();

        terminal
            .draw(|frame| {
                ChatView::render(frame, frame.area(), &mut state);
            })
            .unwrap();
    }

    #[test]
    fn test_scroll_to_bottom_on_add_message() {
        let mut state = ChatState::new("test".to_string());
        state.set_content_height(5);

        for i in 0..20 {
            state.add_message(ChatMessage::User {
                text: format!("Message {}", i),
            });
        }

        assert!(state.is_at_bottom());
        assert!(state.auto_scroll);
    }

    #[test]
    fn test_scroll_pauses_auto_scroll() {
        let mut state = ChatState::new("test".to_string());
        state.set_content_height(5);

        for i in 0..20 {
            state.add_message(ChatMessage::User {
                text: format!("Message {}", i),
            });
        }

        state.scroll_up(5);
        assert!(!state.auto_scroll);

        let offset_before = state.scroll_offset;
        state.messages.push(ChatMessage::User {
            text: "new message".to_string(),
        });
        assert_eq!(state.scroll_offset, offset_before);
    }

    #[test]
    fn test_empty_input_returns_empty() {
        let mut state = ChatState::new("test".to_string());
        let text = state.clear_input();
        assert!(text.is_empty());
    }

    #[test]
    fn test_clear_input_returns_text() {
        let mut state = ChatState::new("test".to_string());
        state.input_buffer = "hello world".to_string();
        let text = state.clear_input();
        assert_eq!(text, "hello world");
        assert!(state.input_buffer.is_empty());
    }

    #[test]
    fn test_append_to_streaming() {
        let mut state = ChatState::new("test".to_string());
        state.add_message(ChatMessage::Assistant {
            text: "Hello".to_string(),
            is_streaming: true,
        });
        state.append_to_streaming(" world");

        if let Some(ChatMessage::Assistant { text, .. }) = state.messages.last() {
            assert_eq!(text, "Hello world");
        } else {
            panic!("Expected assistant message");
        }
    }

    #[test]
    fn test_finish_streaming() {
        let mut state = ChatState::new("test".to_string());
        state.add_message(ChatMessage::Assistant {
            text: "Done".to_string(),
            is_streaming: true,
        });
        assert!(state.is_streaming);

        state.finish_streaming();
        assert!(!state.is_streaming);

        if let Some(ChatMessage::Assistant { is_streaming, .. }) = state.messages.last() {
            assert!(!is_streaming);
        }
    }

    #[test]
    fn test_copy_mode_enter_exit() {
        let mut state = ChatState::new("test".to_string());
        state.add_message(ChatMessage::User { text: "hello".to_string() });
        state.add_message(ChatMessage::Assistant { text: "world".to_string(), is_streaming: false });

        state.enter_copy_mode();
        assert!(state.copy_mode.is_some());
        assert_eq!(state.copy_mode.as_ref().unwrap().cursor, 1);

        state.copy_cursor_up();
        assert_eq!(state.copy_mode.as_ref().unwrap().cursor, 0);

        state.copy_cursor_up(); // clamp at 0
        assert_eq!(state.copy_mode.as_ref().unwrap().cursor, 0);

        state.copy_cursor_down();
        assert_eq!(state.copy_mode.as_ref().unwrap().cursor, 1);

        state.exit_copy_mode();
        assert!(state.copy_mode.is_none());
    }

    #[test]
    fn test_message_plain_text() {
        let user = ChatMessage::User { text: "hi".to_string() };
        assert_eq!(user.to_plain_text(), "You: hi");

        let ai = ChatMessage::Assistant { text: "hello".to_string(), is_streaming: false };
        assert_eq!(ai.to_plain_text(), "hello");

        let tool = ChatMessage::ToolExecution {
            name: "search".to_string(),
            input_summary: "q: foo".to_string(),
            output_summary: "3 results".to_string(),
            status: ToolStatus::Done,
        };
        assert_eq!(tool.to_plain_text(), "[search] q: foo → 3 results");
    }
}
