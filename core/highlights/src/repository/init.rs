use anyhow::Result;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::str::FromStr;

/// SQL schema for initializing the highlights database
const SCHEMA_SQL: &str = include_str!("migrations/001_initial_schema.sql");

/// Initialize the database schema for the highlights domain
///
/// This function creates all necessary tables and indexes for the highlights repository.
/// It's idempotent - safe to run multiple times.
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
/// use highlights::repository::init_database;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let pool = SqlitePool::connect("sqlite::memory:").await?;
/// init_database(&pool).await?;
/// # Ok(())
/// # }
/// ```
pub async fn init_database(pool: &SqlitePool) -> Result<()> {
    // Execute the entire schema as a batch
    // SQLite can handle multiple statements when using execute_many
    use sqlx::Executor;

    pool.execute(SCHEMA_SQL).await?;

    Ok(())
}

/// Creates an in-memory SQLite database with the highlights schema initialized
///
/// Useful for testing and development. The database exists only in memory
/// and is destroyed when the pool is dropped.
///
/// # Returns
/// * `Result<SqlitePool>` - A connection pool to the in-memory database
///
/// # Example
/// ```no_run
/// use highlights::repository::create_in_memory_database;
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

/// Creates a file-based SQLite database with the highlights schema initialized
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
/// use highlights::repository::create_file_database;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let pool = create_file_database("./highlights.db").await?;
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

        // Verify highlights table exists by querying it
        sqlx::query("SELECT COUNT(*) FROM highlights")
            .fetch_one(&pool)
            .await
            .expect("Highlights table does not exist");
    }

    #[tokio::test]
    async fn test_create_file_database() {
        use std::fs;

        let temp_path = "/tmp/test_highlights_db.sqlite";

        // Clean up if exists
        let _ = fs::remove_file(temp_path);

        let pool = create_file_database(temp_path)
            .await
            .expect("Failed to create file database");

        // Verify highlights table exists
        sqlx::query("SELECT COUNT(*) FROM highlights")
            .fetch_one(&pool)
            .await
            .expect("Highlights table does not exist");

        // Clean up
        drop(pool);
        let _ = fs::remove_file(temp_path);
    }

    #[tokio::test]
    async fn test_schema_tables_created() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create database");

        // Check that highlights table exists
        let tables: Vec<String> =
            sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
                .fetch_all(&pool)
                .await
                .expect("Failed to query tables");

        assert!(tables.contains(&"highlights".to_string()));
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
        assert!(indexes.contains(&"idx_highlights_data_source_type".to_string()));
        assert!(indexes.contains(&"idx_highlights_created_at".to_string()));
    }
}
