/// A simple status indicator component showing status with symbol and color
///
/// This is a minimal example component demonstrating the pattern for building
/// reusable TUI components.
use ratatui::{
    style::{Color, Style},
    text::Span,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Idle,
    Loading,
    Success,
    Error,
    Warning,
}

impl Status {
    pub fn symbol(&self) -> &str {
        match self {
            Status::Idle => "○",
            Status::Loading => "⊙",
            Status::Success => "✓",
            Status::Error => "✗",
            Status::Warning => "⚠",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Status::Idle => Color::Gray,
            Status::Loading => Color::Yellow,
            Status::Success => Color::Green,
            Status::Error => Color::Red,
            Status::Warning => Color::Yellow,
        }
    }
}

pub struct StatusIndicator {
    status: Status,
}

impl StatusIndicator {
    pub fn new(status: Status) -> Self {
        Self { status }
    }

    pub fn with_status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    pub fn render(&self) -> Span<'static> {
        Span::styled(
            self.status.symbol().to_string(),
            Style::default().fg(self.status.color()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_symbols() {
        assert_eq!(Status::Idle.symbol(), "○");
        assert_eq!(Status::Loading.symbol(), "⊙");
        assert_eq!(Status::Success.symbol(), "✓");
        assert_eq!(Status::Error.symbol(), "✗");
        assert_eq!(Status::Warning.symbol(), "⚠");
    }

    #[test]
    fn test_status_colors() {
        assert_eq!(Status::Success.color(), Color::Green);
        assert_eq!(Status::Error.color(), Color::Red);
        assert_eq!(Status::Loading.color(), Color::Yellow);
    }

    #[test]
    fn test_indicator_builder() {
        let indicator = StatusIndicator::new(Status::Idle).with_status(Status::Success);
        assert_eq!(indicator.status, Status::Success);
    }
}
