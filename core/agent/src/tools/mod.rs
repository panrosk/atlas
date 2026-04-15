pub mod books;
pub mod bookmarks;
pub mod collections;
pub mod feeds;
pub mod filesystem;
pub mod highlights;
pub mod reader;

/// Maximum number of items returned by list tools.
/// Prevents sending huge JSON blobs to the model when the library is large.
pub const LIST_LIMIT: usize = 50;

pub use books::{
    GetBookTool, GetLibraryStatsTool, ListBooksTool, SearchBooksTool, UpdateBookStatusTool,
};
pub use bookmarks::{AddBookmarkTool, GetBookmarkTool, ListBookmarksTool};
pub use collections::{
    AddBookToCollectionTool, CreateCollectionTool, GetBookCollectionsTool, GetCollectionTool,
    ListCollectionsTool,
};
pub use feeds::{AddFeedTool, FetchFeedTool, ListArticlesTool, ListFeedsTool};
pub use filesystem::{CopyFileTool, FindFilesTool, LsTool, ReadFileTool, StatTool};
pub use highlights::{
    CreateHighlightTool, GetRandomHighlightTool, ListHighlightsTool, SearchHighlightsTool,
};
pub use reader::{
    AddHighlightTool, AddNoteTool, CloseReadingSessionTool, GetAnnotationsTool, GetChapterTool,
    GetCurrentChapterTool, GetTocTool, OpenReadingSessionTool, SharedReadingSession,
    append_global_turn, build_reading_context, new_shared_session,
};
