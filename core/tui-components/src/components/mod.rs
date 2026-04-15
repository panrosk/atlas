pub mod book_card;
pub mod book_grid;
pub mod chat;
/// Reusable TUI components for building terminal UIs with ratatui
///
/// Components are designed to be:
/// - Composable: Easy to combine into larger UIs
/// - Testable: Can be tested in isolation
/// - Stateful: Manage their own state internally
/// - Themeable: Support custom colors and styles
pub mod reader;
pub mod status_indicator;
pub mod toc;

pub use book_card::{BookCard, BookCardData};
pub use book_grid::BookGrid;
pub use reader::{MarkdownReader, ReaderData, Viewport};
pub use status_indicator::StatusIndicator;
pub use toc::{Toc, TocData, TocItem};
pub use chat::{ChatMessage, ChatState, ChatView, ToolStatus, mock_chat_state, mock_streaming_state};
