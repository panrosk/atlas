use anyhow::Result;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::str::FromStr;

/// List of all migrations in order
/// Each migration file is included at compile time and will be executed in order
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_initial_schema.sql"),
    include_str!("migrations/002_add_file_hash_index.sql"),
    include_str!("migrations/003_add_abf_support.sql"),
];

/// Initialize the database schema for the books domain
///
/// This function creates all necessary tables and indexes for the books repository.
/// It runs all migrations in order and is idempotent - safe to run multiple times.
///
/// # Arguments
/// * `pool` - The SQLite connection pool
///
/// # Returns
/// * `Result<()>` - Ok if successful, error otherwise
///
/// # Example
/// ```no_run
/// use sqlx::SqlitePool;
/// use books::repository::init_database;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let pool = SqlitePool::connect("sqlite::memory:").await?;
/// init_database(&pool).await?;
/// # Ok(())
/// # }
/// ```
pub async fn init_database(pool: &SqlitePool) -> Result<()> {
    use sqlx::Executor;

    // Execute all migrations in order
    for (index, migration) in MIGRATIONS.iter().enumerate() {
        pool.execute(*migration)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to run migration {}: {}", index + 1, e))?;
    }

    Ok(())
}

/// Creates an in-memory SQLite database with the books schema initialized
///
/// Useful for testing and development. The database exists only in memory
/// and is destroyed when the pool is dropped.
///
/// # Returns
/// * `Result<SqlitePool>` - A connection pool to the in-memory database
///
/// # Example
/// ```no_run
/// use books::repository::create_in_memory_database;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let pool = create_in_memory_database().await?;
/// // Use the pool for testing
/// # Ok(())
/// # }
/// ```
pub async fn create_in_memory_database() -> Result<SqlitePool> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init_database(&pool).await?;
    Ok(pool)
}

/// Creates a file-based SQLite database with the books schema initialized
///
/// Creates a persistent database file at the specified path. If the file
/// already exists, it will be opened and the schema will be initialized
/// (idempotent operation).
///
/// # Arguments
/// * `path` - Path to the database file
///
/// # Returns
/// * `Result<SqlitePool>` - A connection pool to the database
///
/// # Example
/// ```no_run
/// use books::repository::create_file_database;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let pool = create_file_database("./books.db").await?;
/// // Use the pool
/// # Ok(())
/// # }
/// ```
pub async fn create_file_database(path: &str) -> Result<SqlitePool> {
    let connection_string = format!("sqlite://{}", path);
    let options = SqliteConnectOptions::from_str(&connection_string)?.create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;
    init_database(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init_database() {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .expect("Failed to create pool");

        // Should succeed
        init_database(&pool)
            .await
            .expect("Failed to initialize database");

        // Should be idempotent - running again should not fail
        init_database(&pool)
            .await
            .expect("Failed to re-initialize database");
    }

    #[tokio::test]
    async fn test_create_in_memory_database() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create in-memory database");

        // Verify tables exist by querying them
        sqlx::query("SELECT COUNT(*) FROM books")
            .fetch_one(&pool)
            .await
            .expect("Books table does not exist");

        sqlx::query("SELECT COUNT(*) FROM collections")
            .fetch_one(&pool)
            .await
            .expect("Collections table does not exist");

        sqlx::query("SELECT COUNT(*) FROM book_collections")
            .fetch_one(&pool)
            .await
            .expect("Book_collections table does not exist");
    }

    #[tokio::test]
    async fn test_create_file_database() {
        use std::fs;

        let temp_path = "/tmp/test_books_db.sqlite";

        // Clean up if exists
        let _ = fs::remove_file(temp_path);

        let pool = create_file_database(temp_path)
            .await
            .expect("Failed to create file database");

        // Verify tables exist
        sqlx::query("SELECT COUNT(*) FROM books")
            .fetch_one(&pool)
            .await
            .expect("Books table does not exist");

        // Clean up
        drop(pool);
        let _ = fs::remove_file(temp_path);
    }

    #[tokio::test]
    async fn test_schema_tables_created() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create database");

        // Check that all expected tables exist
        let tables: Vec<String> =
            sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
                .fetch_all(&pool)
                .await
                .expect("Failed to query tables");

        assert!(tables.contains(&"books".to_string()));
        assert!(tables.contains(&"collections".to_string()));
        assert!(tables.contains(&"book_collections".to_string()));
    }

    #[tokio::test]
    async fn test_schema_indexes_created() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create database");

        // Check that indexes exist
        let indexes: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type='index' AND name LIKE 'idx_%' ORDER BY name",
        )
        .fetch_all(&pool)
        .await
        .expect("Failed to query indexes");

        // Should have multiple indexes
        assert!(!indexes.is_empty());
        assert!(indexes.contains(&"idx_books_isbn".to_string()));
        assert!(indexes.contains(&"idx_books_read_status".to_string()));
        assert!(indexes.contains(&"idx_collections_parent_id".to_string()));
        assert!(indexes.contains(&"idx_book_collections_collection_id".to_string()));
    }
}
