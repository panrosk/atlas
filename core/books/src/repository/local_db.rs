use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, Row, SqlitePool};
use uuid::Uuid;

use crate::domain::book::{Book, BookId, ReadStatus, ReadingProgress};
use crate::domain::collection::{BookCollection, Collection, CollectionId};
use crate::repository::{BookRepository, CollectionRepository};

/// Database row representation for Book
/// Uses FromRow derive for automatic deserialization from SQLite
#[derive(FromRow)]
struct BookRow {
    id: String,
    title: String,
    author: Option<String>,
    isbn: Option<String>,
    source_type: String,           // JSON
    format: String,                // JSON
    read_status: String,           // JSON
    metadata_json: String,         // JSON
    tags_json: String,             // JSON
    progress_json: Option<String>, // JSON
    added_date: String,            // RFC3339
    modified_date: String,         // RFC3339
    started_date: Option<String>,  // RFC3339
    finished_date: Option<String>, // RFC3339
}

impl TryFrom<BookRow> for Book {
    type Error = anyhow::Error;

    fn try_from(row: BookRow) -> Result<Self> {
        Ok(Book {
            id: Uuid::parse_str(&row.id).context("Invalid UUID in books.id")?,
            title: row.title,
            author: row.author,
            isbn: row.isbn,
            source_type: serde_json::from_str(&row.source_type)
                .context("Failed to deserialize SourceType")?,
            format: serde_json::from_str(&row.format)
                .context("Failed to deserialize BookFormat")?,
            read_status: serde_json::from_str(&row.read_status)
                .context("Failed to deserialize ReadStatus")?,
            metadata: serde_json::from_str(&row.metadata_json)
                .context("Failed to deserialize BookMetadata")?,
            tags: serde_json::from_str(&row.tags_json).context("Failed to deserialize tags")?,
            progress: row
                .progress_json
                .as_ref()
                .map(|json| serde_json::from_str(json))
                .transpose()
                .context("Failed to deserialize ReadingProgress")?,
            added_date: DateTime::parse_from_rfc3339(&row.added_date)
                .context("Failed to parse added_date")?
                .with_timezone(&Utc),
            modified_date: DateTime::parse_from_rfc3339(&row.modified_date)
                .context("Failed to parse modified_date")?
                .with_timezone(&Utc),
            started_date: row
                .started_date
                .as_ref()
                .map(|s| DateTime::parse_from_rfc3339(s))
                .transpose()
                .context("Failed to parse started_date")?
                .map(|dt| dt.with_timezone(&Utc)),
            finished_date: row
                .finished_date
                .as_ref()
                .map(|s| DateTime::parse_from_rfc3339(s))
                .transpose()
                .context("Failed to parse finished_date")?
                .map(|dt| dt.with_timezone(&Utc)),
            collections: vec![], // Loaded separately
            device_ids: vec![],  // Loaded separately via BookDeviceRepository
        })
    }
}

/// Helper to convert Book to database-ready values
/// Returns all values needed for INSERT/UPDATE
fn book_to_db_values(
    book: &Book,
) -> Result<(
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    String,
    Option<String>,
    Option<String>,
)> {
    Ok((
        book.id.to_string(),
        book.title.clone(),
        book.author.clone(),
        book.isbn.clone(),
        serde_json::to_string(&book.source_type)?,
        serde_json::to_string(&book.format)?,
        serde_json::to_string(&book.read_status)?,
        serde_json::to_string(&book.metadata)?,
        serde_json::to_string(&book.tags)?,
        book.progress
            .as_ref()
            .map(|p| serde_json::to_string(p))
            .transpose()?,
        book.added_date.to_rfc3339(),
        book.modified_date.to_rfc3339(),
        book.started_date.as_ref().map(|d| d.to_rfc3339()),
        book.finished_date.as_ref().map(|d| d.to_rfc3339()),
    ))
}

/// Database row representation for Collection
#[derive(FromRow)]
struct CollectionRow {
    id: String,
    name: String,
    description: Option<String>,
    parent_id: Option<String>,
    sort_order: i32,
    color: Option<String>,
    icon: Option<String>,
    created_date: String,
    modified_date: String,
}

impl TryFrom<CollectionRow> for Collection {
    type Error = anyhow::Error;

    fn try_from(row: CollectionRow) -> Result<Self> {
        Ok(Collection {
            id: Uuid::parse_str(&row.id).context("Invalid UUID in collections.id")?,
            name: row.name,
            description: row.description,
            parent_id: row
                .parent_id
                .as_ref()
                .map(|s| Uuid::parse_str(s))
                .transpose()
                .context("Invalid UUID in collections.parent_id")?,
            sort_order: row.sort_order,
            color: row.color,
            icon: row.icon,
            created_date: DateTime::parse_from_rfc3339(&row.created_date)
                .context("Failed to parse created_date")?
                .with_timezone(&Utc),
            modified_date: DateTime::parse_from_rfc3339(&row.modified_date)
                .context("Failed to parse modified_date")?
                .with_timezone(&Utc),
        })
    }
}

/// Helper to convert Collection to database-ready values
fn collection_to_db_values(
    collection: &Collection,
) -> (
    String,
    String,
    Option<String>,
    Option<String>,
    i32,
    Option<String>,
    Option<String>,
    String,
    String,
) {
    (
        collection.id.to_string(),
        collection.name.clone(),
        collection.description.clone(),
        collection.parent_id.as_ref().map(|id| id.to_string()),
        collection.sort_order,
        collection.color.clone(),
        collection.icon.clone(),
        collection.created_date.to_rfc3339(),
        collection.modified_date.to_rfc3339(),
    )
}

/// Database row for BookCollection relationship
#[derive(FromRow)]
struct BookCollectionRow {
    book_id: String,
    collection_id: String,
    added_date: String,
    sort_order: Option<i32>,
}

impl TryFrom<BookCollectionRow> for BookCollection {
    type Error = anyhow::Error;

    fn try_from(row: BookCollectionRow) -> Result<Self> {
        Ok(BookCollection {
            book_id: Uuid::parse_str(&row.book_id).context("Invalid UUID in book_id")?,
            collection_id: Uuid::parse_str(&row.collection_id)
                .context("Invalid UUID in collection_id")?,
            added_date: DateTime::parse_from_rfc3339(&row.added_date)
                .context("Failed to parse added_date")?
                .with_timezone(&Utc),
            sort_order: row.sort_order,
        })
    }
}

/// SQLite implementation of the BookRepository trait
/// Manages book persistence using SQLite database
pub struct BookSqlite {
    pool: SqlitePool,
}

impl BookSqlite {
    /// Creates a new BookSqlite repository with an already configured pool
    ///
    /// # Arguments
    /// * `pool` - An owned SqlitePool instance
    ///
    /// # Example
    /// ```no_run
    /// use sqlx::SqlitePool;
    /// use books::repository::BookSqlite;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let pool = SqlitePool::connect("sqlite::memory:").await?;
    /// let repo = BookSqlite::new(pool);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Alternative constructor that clones a pool reference
    /// Useful when sharing a pool across multiple repositories
    ///
    /// # Arguments
    /// * `pool` - A reference to a SqlitePool
    ///
    /// # Example
    /// ```no_run
    /// use sqlx::SqlitePool;
    /// use books::repository::BookSqlite;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let pool = SqlitePool::connect("sqlite::memory:").await?;
    /// let repo = BookSqlite::with_pool(&pool);
    /// // Pool can still be used elsewhere
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }

    /// Helper to load collection IDs for a book
    async fn load_collection_ids(&self, book_id: &BookId) -> Result<Vec<CollectionId>> {
        let rows = sqlx::query("SELECT collection_id FROM book_collections WHERE book_id = ?")
            .bind(book_id.to_string())
            .fetch_all(&self.pool)
            .await?;

        let collection_ids = rows
            .into_iter()
            .map(|row| {
                let collection_id_str: String = row.get("collection_id");
                Uuid::parse_str(&collection_id_str).context("Invalid UUID in collection_id")
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(collection_ids)
    }

    /// Helper to convert BookRows to Books with collections loaded
    async fn rows_to_books(&self, rows: Vec<BookRow>) -> Result<Vec<Book>> {
        let mut books = Vec::new();
        for row in rows {
            let mut book: Book = row.try_into()?;
            book.collections = self.load_collection_ids(&book.id).await?;
            books.push(book);
        }
        Ok(books)
    }
}

#[async_trait]
impl BookRepository for BookSqlite {
    async fn create(&self, book: Book) -> Result<()> {
        let (
            id_str,
            title,
            author,
            isbn,
            source_type_json,
            format_json,
            read_status_json,
            metadata_json,
            tags_json,
            progress_json,
            added_date,
            modified_date,
            started_date,
            finished_date,
        ) = book_to_db_values(&book)?;

        sqlx::query(
            "INSERT INTO books (
                id, title, author, isbn, source_type, format, read_status,
                metadata_json, tags_json, progress_json, added_date, modified_date,
                started_date, finished_date
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id_str)
        .bind(&title)
        .bind(&author)
        .bind(&isbn)
        .bind(&source_type_json)
        .bind(&format_json)
        .bind(&read_status_json)
        .bind(&metadata_json)
        .bind(&tags_json)
        .bind(&progress_json)
        .bind(&added_date)
        .bind(&modified_date)
        .bind(&started_date)
        .bind(&finished_date)
        .execute(&self.pool)
        .await?;

        // Insert book-collection relationships
        for collection_id in &book.collections {
            let now = Utc::now().to_rfc3339();
            sqlx::query(
                "INSERT INTO book_collections (book_id, collection_id, added_date) VALUES (?, ?, ?)"
            )
            .bind(&id_str)
            .bind(collection_id.to_string())
            .bind(&now)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    async fn get(&self, id: BookId) -> Result<Option<Book>> {
        let row: Option<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let mut book: Book = row.try_into()?;
            book.collections = self.load_collection_ids(&id).await?;
            Ok(Some(book))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, id: BookId, book: Book) -> Result<()> {
        let (
            _id_str,
            title,
            author,
            isbn,
            source_type_json,
            format_json,
            read_status_json,
            metadata_json,
            tags_json,
            progress_json,
            _added_date,
            modified_date,
            started_date,
            finished_date,
        ) = book_to_db_values(&book)?;

        sqlx::query(
            "UPDATE books SET
                title = ?, author = ?, isbn = ?, source_type = ?, format = ?,
                read_status = ?, metadata_json = ?, tags_json = ?, progress_json = ?,
                modified_date = ?, started_date = ?, finished_date = ?
             WHERE id = ?",
        )
        .bind(&title)
        .bind(&author)
        .bind(&isbn)
        .bind(&source_type_json)
        .bind(&format_json)
        .bind(&read_status_json)
        .bind(&metadata_json)
        .bind(&tags_json)
        .bind(&progress_json)
        .bind(&modified_date)
        .bind(&started_date)
        .bind(&finished_date)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        // Update collections: delete all and re-insert
        sqlx::query("DELETE FROM book_collections WHERE book_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        let now = Utc::now().to_rfc3339();
        for collection_id in &book.collections {
            sqlx::query(
                "INSERT INTO book_collections (book_id, collection_id, added_date) VALUES (?, ?, ?)"
            )
            .bind(id.to_string())
            .bind(collection_id.to_string())
            .bind(&now)
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    async fn delete(&self, id: BookId) -> Result<()> {
        // Delete book-collection relationships first
        sqlx::query("DELETE FROM book_collections WHERE book_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        // Delete the book
        sqlx::query("DELETE FROM books WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn list_all(&self) -> Result<Vec<Book>> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books",
        )
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn search(&self, query: &str) -> Result<Vec<Book>> {
        let search_pattern = format!("%{}%", query);
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books
             WHERE title LIKE ? OR author LIKE ?",
        )
        .bind(&search_pattern)
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn get_by_isbn(&self, isbn: &str) -> Result<Option<Book>> {
        let row: Option<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books WHERE isbn = ?",
        )
        .bind(isbn)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let mut book: Book = row.try_into()?;
            book.collections = self.load_collection_ids(&book.id).await?;
            Ok(Some(book))
        } else {
            Ok(None)
        }
    }

    async fn list_by_status(&self, status: ReadStatus) -> Result<Vec<Book>> {
        let status_json = serde_json::to_string(&status)?;
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books WHERE read_status = ?",
        )
        .bind(&status_json)
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn list_by_collection(&self, collection_id: CollectionId) -> Result<Vec<Book>> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT b.id, b.title, b.author, b.isbn, b.source_type, b.format, b.read_status,
             b.metadata_json, b.tags_json, b.progress_json, b.added_date, b.modified_date,
             b.started_date, b.finished_date
             FROM books b
             INNER JOIN book_collections bc ON b.id = bc.book_id
             WHERE bc.collection_id = ?
             ORDER BY bc.sort_order ASC, bc.added_date DESC",
        )
        .bind(collection_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn list_by_tag(&self, tag: &str) -> Result<Vec<Book>> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut books = Vec::new();
        for row in rows {
            let mut book: Book = row.try_into()?;
            // Check if tag exists in the book's tags
            if book.tags.iter().any(|t| t == tag) {
                book.collections = self.load_collection_ids(&book.id).await?;
                books.push(book);
            }
        }

        Ok(books)
    }

    async fn list_recently_added(&self, limit: usize) -> Result<Vec<Book>> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books
             ORDER BY added_date DESC LIMIT ?",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn list_recently_finished(&self, limit: usize) -> Result<Vec<Book>> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books
             WHERE finished_date IS NOT NULL
             ORDER BY finished_date DESC LIMIT ?",
        )
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        self.rows_to_books(rows).await
    }

    async fn list_currently_reading(&self) -> Result<Vec<Book>> {
        self.list_by_status(ReadStatus::Reading).await
    }

    async fn update_progress(&self, book_id: BookId, progress: ReadingProgress) -> Result<()> {
        let progress_json = serde_json::to_string(&progress)?;
        let modified_date = Utc::now().to_rfc3339();

        sqlx::query("UPDATE books SET progress_json = ?, modified_date = ? WHERE id = ?")
            .bind(&progress_json)
            .bind(&modified_date)
            .bind(book_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn update_status(&self, book_id: BookId, status: ReadStatus) -> Result<()> {
        let status_json = serde_json::to_string(&status)?;
        let modified_date = Utc::now().to_rfc3339();

        sqlx::query("UPDATE books SET read_status = ?, modified_date = ? WHERE id = ?")
            .bind(&status_json)
            .bind(&modified_date)
            .bind(book_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn add_tag(&self, book_id: BookId, tag: String) -> Result<()> {
        // Get current book
        let book = self.get(book_id).await?.context("Book not found")?;

        // Add tag if it doesn't exist
        let mut tags = book.tags;
        if !tags.contains(&tag) {
            tags.push(tag);
        }

        let tags_json = serde_json::to_string(&tags)?;
        let modified_date = Utc::now().to_rfc3339();

        sqlx::query("UPDATE books SET tags_json = ?, modified_date = ? WHERE id = ?")
            .bind(&tags_json)
            .bind(&modified_date)
            .bind(book_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn remove_tag(&self, book_id: BookId, tag: String) -> Result<()> {
        // Get current book
        let book = self.get(book_id).await?.context("Book not found")?;

        // Remove tag
        let tags: Vec<String> = book.tags.into_iter().filter(|t| t != &tag).collect();

        let tags_json = serde_json::to_string(&tags)?;
        let modified_date = Utc::now().to_rfc3339();

        sqlx::query("UPDATE books SET tags_json = ?, modified_date = ? WHERE id = ?")
            .bind(&tags_json)
            .bind(&modified_date)
            .bind(book_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn count_total(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM books")
            .fetch_one(&self.pool)
            .await?;

        let count: i64 = row.get("count");
        Ok(count)
    }

    async fn count_by_status(&self, status: ReadStatus) -> Result<i64> {
        let status_json = serde_json::to_string(&status)?;
        let row = sqlx::query("SELECT COUNT(*) as count FROM books WHERE read_status = ?")
            .bind(&status_json)
            .fetch_one(&self.pool)
            .await?;

        let count: i64 = row.get("count");
        Ok(count)
    }

    async fn list_all_tags(&self) -> Result<Vec<String>> {
        let rows = sqlx::query("SELECT tags_json FROM books")
            .fetch_all(&self.pool)
            .await?;

        let mut all_tags = std::collections::HashSet::new();
        for row in rows {
            let tags_json: String = row.get("tags_json");
            let tags: Vec<String> = serde_json::from_str(&tags_json)?;
            for tag in tags {
                all_tags.insert(tag);
            }
        }

        let mut tags: Vec<String> = all_tags.into_iter().collect();
        tags.sort();
        Ok(tags)
    }

    async fn get_by_file_hash(&self, hash: &str) -> Result<Option<Book>> {
        // We need to search in the metadata_json for file_hash
        // Since it's stored as JSON, we'll fetch all books and filter
        // TODO: This could be optimized with a dedicated column or JSON query
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, author, isbn, source_type, format, read_status,
             metadata_json, tags_json, progress_json, added_date, modified_date,
             started_date, finished_date FROM books",
        )
        .fetch_all(&self.pool)
        .await?;

        for row in rows {
            let mut book: Book = row.try_into()?;

            // Check if this book's file_hash matches
            if let Some(book_hash) = &book.metadata.file_hash {
                if book_hash == hash {
                    book.collections = self.load_collection_ids(&book.id).await?;
                    return Ok(Some(book));
                }
            }
        }

        Ok(None)
    }

    async fn list_devices(&self, book_id: BookId) -> Result<Vec<Uuid>> {
        let rows = sqlx::query("SELECT device_id FROM book_devices WHERE book_id = ?")
            .bind(book_id.to_string())
            .fetch_all(&self.pool)
            .await?;

        let device_ids = rows
            .into_iter()
            .map(|row| {
                let device_id_str: String = row.get("device_id");
                Uuid::parse_str(&device_id_str).context("Invalid UUID in device_id")
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(device_ids)
    }
}

/// SQLite implementation of the CollectionRepository trait
/// Manages collection/bookshelf persistence using SQLite database
pub struct CollectionSqlite {
    pool: SqlitePool,
}

impl CollectionSqlite {
    /// Creates a new CollectionSqlite repository with an already configured pool
    ///
    /// # Arguments
    /// * `pool` - An owned SqlitePool instance
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Alternative constructor that clones a pool reference
    /// Useful when sharing a pool across multiple repositories
    ///
    /// # Arguments
    /// * `pool` - A reference to a SqlitePool
    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl CollectionRepository for CollectionSqlite {
    async fn create(&self, collection: Collection) -> Result<()> {
        let (
            id_str,
            name,
            description,
            parent_id_str,
            sort_order,
            color,
            icon,
            created_date,
            modified_date,
        ) = collection_to_db_values(&collection);

        sqlx::query(
            "INSERT INTO collections (
                id, name, description, parent_id, sort_order, color, icon,
                created_date, modified_date
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id_str)
        .bind(&name)
        .bind(&description)
        .bind(&parent_id_str)
        .bind(sort_order)
        .bind(&color)
        .bind(&icon)
        .bind(&created_date)
        .bind(&modified_date)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get(&self, id: CollectionId) -> Result<Option<Collection>> {
        let row: Option<CollectionRow> = sqlx::query_as(
            "SELECT id, name, description, parent_id, sort_order, color, icon,
             created_date, modified_date FROM collections WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn update(&self, id: CollectionId, collection: Collection) -> Result<()> {
        let (
            _id_str,
            name,
            description,
            parent_id_str,
            sort_order,
            color,
            icon,
            _created_date,
            modified_date,
        ) = collection_to_db_values(&collection);

        sqlx::query(
            "UPDATE collections SET
                name = ?, description = ?, parent_id = ?, sort_order = ?,
                color = ?, icon = ?, modified_date = ?
             WHERE id = ?",
        )
        .bind(&name)
        .bind(&description)
        .bind(&parent_id_str)
        .bind(sort_order)
        .bind(&color)
        .bind(&icon)
        .bind(&modified_date)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: CollectionId) -> Result<()> {
        // Delete book-collection relationships first
        sqlx::query("DELETE FROM book_collections WHERE collection_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        // Delete the collection
        sqlx::query("DELETE FROM collections WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn list_all(&self) -> Result<Vec<Collection>> {
        let rows: Vec<CollectionRow> = sqlx::query_as(
            "SELECT id, name, description, parent_id, sort_order, color, icon,
             created_date, modified_date FROM collections
             ORDER BY sort_order ASC, name ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<_>>>()
    }

    async fn list_root_collections(&self) -> Result<Vec<Collection>> {
        let rows: Vec<CollectionRow> = sqlx::query_as(
            "SELECT id, name, description, parent_id, sort_order, color, icon,
             created_date, modified_date FROM collections
             WHERE parent_id IS NULL
             ORDER BY sort_order ASC, name ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<_>>>()
    }

    async fn list_by_parent(&self, parent_id: CollectionId) -> Result<Vec<Collection>> {
        let rows: Vec<CollectionRow> = sqlx::query_as(
            "SELECT id, name, description, parent_id, sort_order, color, icon,
             created_date, modified_date FROM collections
             WHERE parent_id = ?
             ORDER BY sort_order ASC, name ASC",
        )
        .bind(parent_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<_>>>()
    }

    async fn get_hierarchy_path(&self, id: CollectionId) -> Result<Vec<Collection>> {
        let mut path = Vec::new();
        let mut current_id = Some(id);

        while let Some(cid) = current_id {
            let collection = self
                .get(cid)
                .await?
                .context("Collection not found in hierarchy")?;

            current_id = collection.parent_id;
            path.push(collection);
        }

        // Reverse to get root-to-leaf order
        path.reverse();
        Ok(path)
    }

    async fn add_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT OR IGNORE INTO book_collections (book_id, collection_id, added_date)
             VALUES (?, ?, ?)",
        )
        .bind(book_id.to_string())
        .bind(collection_id.to_string())
        .bind(&now)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn add_book_with_order(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
        sort_order: i32,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT OR REPLACE INTO book_collections (book_id, collection_id, added_date, sort_order)
             VALUES (?, ?, ?, ?)"
        )
        .bind(book_id.to_string())
        .bind(collection_id.to_string())
        .bind(&now)
        .bind(sort_order)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn remove_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<()> {
        sqlx::query("DELETE FROM book_collections WHERE book_id = ? AND collection_id = ?")
            .bind(book_id.to_string())
            .bind(collection_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn has_book(&self, collection_id: CollectionId, book_id: BookId) -> Result<bool> {
        let row = sqlx::query(
            "SELECT COUNT(*) as count FROM book_collections
             WHERE book_id = ? AND collection_id = ?",
        )
        .bind(book_id.to_string())
        .bind(collection_id.to_string())
        .fetch_one(&self.pool)
        .await?;

        let count: i64 = row.get("count");
        Ok(count > 0)
    }

    async fn list_by_book(&self, book_id: BookId) -> Result<Vec<Collection>> {
        let rows: Vec<CollectionRow> = sqlx::query_as(
            "SELECT c.id, c.name, c.description, c.parent_id, c.sort_order, c.color, c.icon,
             c.created_date, c.modified_date
             FROM collections c
             INNER JOIN book_collections bc ON c.id = bc.collection_id
             WHERE bc.book_id = ?
             ORDER BY c.name ASC",
        )
        .bind(book_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<_>>>()
    }

    async fn get_book_collection(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
    ) -> Result<Option<BookCollection>> {
        let row: Option<BookCollectionRow> = sqlx::query_as(
            "SELECT book_id, collection_id, added_date, sort_order
             FROM book_collections
             WHERE book_id = ? AND collection_id = ?",
        )
        .bind(book_id.to_string())
        .bind(collection_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn update_book_sort_order(
        &self,
        collection_id: CollectionId,
        book_id: BookId,
        sort_order: i32,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE book_collections SET sort_order = ?
             WHERE book_id = ? AND collection_id = ?",
        )
        .bind(sort_order)
        .bind(book_id.to_string())
        .bind(collection_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn reorder_books(
        &self,
        collection_id: CollectionId,
        book_orders: Vec<(BookId, i32)>,
    ) -> Result<()> {
        // Use a transaction for atomic updates
        let mut tx = self.pool.begin().await?;

        for (book_id, sort_order) in book_orders {
            sqlx::query(
                "UPDATE book_collections SET sort_order = ?
                 WHERE book_id = ? AND collection_id = ?",
            )
            .bind(sort_order)
            .bind(book_id.to_string())
            .bind(collection_id.to_string())
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    async fn search(&self, query: &str) -> Result<Vec<Collection>> {
        let search_pattern = format!("%{}%", query);
        let rows: Vec<CollectionRow> = sqlx::query_as(
            "SELECT id, name, description, parent_id, sort_order, color, icon,
             created_date, modified_date FROM collections
             WHERE name LIKE ? OR description LIKE ?
             ORDER BY name ASC",
        )
        .bind(&search_pattern)
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter()
            .map(|row| row.try_into())
            .collect::<Result<Vec<_>>>()
    }

    async fn count_total(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM collections")
            .fetch_one(&self.pool)
            .await?;

        let count: i64 = row.get("count");
        Ok(count)
    }

    async fn count_books(&self, collection_id: CollectionId) -> Result<i64> {
        let row =
            sqlx::query("SELECT COUNT(*) as count FROM book_collections WHERE collection_id = ?")
                .bind(collection_id.to_string())
                .fetch_one(&self.pool)
                .await?;

        let count: i64 = row.get("count");
        Ok(count)
    }
}
