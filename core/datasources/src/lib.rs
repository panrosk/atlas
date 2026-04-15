pub mod domain;
pub mod repository;

// Re-export commonly used types for easier access
pub use repository::init::init_database;
