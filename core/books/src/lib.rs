pub mod converters;
pub mod domain;
pub mod repository;
pub mod services;

pub mod utils;

pub use abf::{AbfReader, ChapterInfo};

// Re-export commonly used types for easier access
pub use repository::init::init_database;
pub use repository::{
    BookRepository, BookSqlite, CollectionRepository, CollectionSqlite, FileRepository,
    LocalFileStorage,
};
pub use services::{
    BookDiscovery, BookService, BookWatcher, CollectionService, DiscoveredBook, ImportReport,
};
