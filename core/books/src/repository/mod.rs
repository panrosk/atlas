use anyhow::Result;
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::domain::book::{Book, BookFormat, BookId, ReadStatus, ReadingProgress};
use crate::domain::collection::{BookCollection, Collection, CollectionId};

pub mod file_storage;
pub mod init;
pub mod local_db;

pub use file_storage::LocalFileStorage;
pub use init::{create_file_database, create_in_memory_database, init_database};
pub use local_db::{BookSqlite, CollectionSqlite};

/// Repository trait for Book operations
/// Provides CRUD operations and specialized queries for book management
#[async_trait]
pub trait BookRepository: Send + Sync {
    // Core CRUD operations

    /// Create a new book in the repository
    async fn create(&self, book: Book) -> Result<()>;

    /// Get a book by its ID
    async fn get(&self, id: BookId) -> Result<Option<Book>>;

    /// Update an existing book
    async fn update(&self, id: BookId, book: Book) -> Result<()>;

    /// Delete a book by its ID
    async fn delete(&self, id: BookId) -> Result<()>;

    /// List all books in the repository
    async fn list_all(&self) -> Result<Vec<Book>>;

    // Query operations

    /// Search books by title, author, or content
    /// Uses LIKE pattern matching for flexible search
    async fn search(&self, query: &str) -> Result<Vec<Book>>;

    /// Get a book by its ISBN
    async fn get_by_isbn(&self, isbn: &str) -> Result<Option<Book>>;

    /// List books filtered by read status
    async fn list_by_status(&self, status: ReadStatus) -> Result<Vec<Book>>;

    /// List books in a specific collection
    async fn list_by_collection(&self, collection_id: CollectionId) -> Result<Vec<Book>>;

    /// List books with a specific tag
    async fn list_by_tag(&self, tag: &str) -> Result<Vec<Book>>;

    /// List recently added books
    /// Returns books ordered by added_date descending
    async fn list_recently_added(&self, limit: usize) -> Result<Vec<Book>>;

    /// List recently finished books
    /// Returns books ordered by finished_date descending
    async fn list_recently_finished(&self, limit: usize) -> Result<Vec<Book>>;

    /// List currently reading books
    /// Returns books with ReadStatus::Reading
    async fn list_currently_reading(&self) -> Result<Vec<Book>>;

    /// Update reading progress for a book
    async fn update_progress(&self, book_id: BookId, progress: ReadingProgress) -> Result<()>;

    /// Update read status for a book
    async fn update_status(&self, book_id: BookId, status: ReadStatus) -> Result<()>;

    /// Add a tag to a book
    async fn add_tag(&self, book_id: BookId, tag: String) -> Result<()>;

    /// Remove a tag from a book
    async fn remove_tag(&self, book_id: BookId, tag: String) -> Result<()>;

    // Statistics and analytics

    /// Get total count of books
    async fn count_total(&self) -> Result<i64>;

    /// Get count of books by status
    async fn count_by_status(&self, status: ReadStatus) -> Result<i64>;

    /// Get all unique tags across all books
    async fn list_all_tags(&self) -> Result<Vec<String>>;

    /// Get a book by its file hash
    async fn get_by_file_hash(&self, hash: &str) -> Result<Option<Book>>;

    /// Get all device IDs that have this book
    /// Lazy-loaded from book_devices junction table
    async fn list_devices(&self, book_id: BookId) -> Result<Vec<Uuid>>;
}

/// Repository trait for Collection (Bookshelf) operations
/// Manages collections and the many-to-many relationship between books and collections
#[async_trait]
pub trait CollectionRepository: Send + Sync {
    // Core CRUD operations

    /// Create a new collection
    async fn create(&self, collection: Collection) -> Result<()>;

    /// Get a collection by its ID
    async fn get(&self, id: CollectionId) -> Result<Option<Collection>>;

    /// Update an existing collection
    async fn update(&self, id: CollectionId, collection: Collection) -> Result<()>;

    /// Delete a collection by its ID
    /// Note: This should handle what happens to books in the collection
    async fn delete(&self, id: CollectionId) -> Result<()>;

    /// List all collections
    async fn list_all(&self) -> Result<Vec<Collection>>;

    // Hierarchy operations

    /// List root-level collections (no parent)
    async fn list_root_collections(&self) -> Result<Vec<Collection>>;

    /// List child collections of a parent collection
    async fn list_by_parent(&self, parent_id: CollectionId) -> Result<Vec<Collection>>;

    /// Get the full hierarchy path for a collection
    /// Returns a vector of collections from root to the specified collection
    async fn get_hierarchy_path(&self, id: CollectionId) -> Result<Vec<Collection>>;

    // Book-Collection relationship operations

    /// Add a book to a collection
    async fn add_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<()>;

    /// Add a book to a collection with custom sort order
    async fn add_book_with_order(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
        sort_order: i32,
    ) -> Result<()>;

    /// Remove a book from a collection
    async fn remove_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<()>;

    /// Check if a book is in a collection
    async fn has_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<bool>;

    /// Get all collections that contain a specific book
    async fn list_by_book(&self, book_id: BookId) -> Result<Vec<Collection>>;

    /// Get the book-collection relationship details
    async fn get_book_collection(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
    ) -> Result<Option<BookCollection>>;

    /// Update the sort order of a book within a collection
    async fn update_book_sort_order(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
        sort_order: i32,
    ) -> Result<()>;

    /// Reorder all books in a collection
    /// Takes a vector of (BookId, sort_order) tuples
    async fn reorder_books(
        &self,
        collection_id: CollectionId,
        book_orders: Vec<(BookId, i32)>,
    ) -> Result<()>;

    // Query operations

    /// Search collections by name
    async fn search(&self, query: &str) -> Result<Vec<Collection>>;

    /// Count total number of collections
    async fn count_total(&self) -> Result<i64>;

    /// Count books in a collection
    async fn count_books(&self, collection_id: CollectionId) -> Result<i64>;
}

/// Repository trait for File storage operations
/// Handles physical book file management in the Atlas directory
#[async_trait]
pub trait FileRepository: Send + Sync {
    /// Save a book file to the Atlas books directory
    ///
    /// # Arguments
    ///
    /// * `source_path` - Path to the source book file
    /// * `book_title` - Title of the book (used for filename)
    /// * `format` - Format of the book file
    ///
    /// # Returns
    ///
    /// Tuple of (destination_path, file_hash, file_size)
    async fn save_book_file(
        &self,
        source_path: &Path,
        book_title: &str,
        format: &BookFormat,
    ) -> Result<(PathBuf, String, u64)>;

    /// Delete a book file from the storage
    async fn delete_file(&self, file_path: &Path) -> Result<()>;

    /// Check if a file exists at the given path
    async fn exists(&self, file_path: &Path) -> Result<bool>;

    /// Get the root directory where book files are stored
    fn books_dir(&self) -> &PathBuf;
}
