pub mod book;
pub mod collection;
pub mod discovery;
pub mod watcher;

pub use book::BookService;
pub use collection::CollectionService;
pub use discovery::{BookDiscovery, DiscoveredBook};
pub use watcher::{BookWatcher, ImportReport};
