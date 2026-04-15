pub mod domain;
pub mod repository;
pub mod service;

// Re-export commonly used types for easier access
pub use repository::init::init_database;
pub use repository::{HighlightRepository, HighlightSqlite};
pub use service::HighlightService;
