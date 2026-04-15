use anyhow::{Context, Result};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::path::Path;
use std::str::FromStr;

/// Database module for managing SQLite connections
///
/// This module provides:
/// - Connection pool management for SQLite databases
/// - Support for both file-based and in-memory databases (for testing)
///
/// Note: Each domain is responsible for its own schema initialization.
/// Use the domain-specific `init_database()` functions to initialize schemas:
/// - books::repository::init_database()
/// - highlights::repository::init_database()
/// - datasources::repository::init_database()

/// Get a SQLite connection pool for a given database path
///
/// This is the main entry point for getting a database connection in your application.
/// It handles:
/// - Creating the database file and parent directories if they don't exist
/// - Returning a ready-to-use connection pool
///
/// **Important**: This function does NOT run migrations. Each domain must initialize
/// its own schema by calling its respective `init_database()` function.
///
/// # Arguments
/// * `db_path` - Path to the SQLite database file, or ":memory:" for in-memory
///
/// # Examples
/// ```no_run
/// use shared::db::get_pool;
///
/// #[tokio::main]
/// async fn main() {
///     // Production: file-based database
///     let pool = get_pool("./data/mindshelf.db").await.unwrap();
///
///     // Initialize domain schemas (requires importing domain crates)
///     // books::repository::init_database(&pool).await.unwrap();
///     // highlights::repository::init_database(&pool).await.unwrap();
///     // datasources::repository::init_database(&pool).await.unwrap();
///
///     // Testing: in-memory database
///     let test_pool = get_pool(":memory:").await.unwrap();
/// }
/// ```
pub async fn get_pool(db_path: &str) -> Result<SqlitePool> {
    init_pool(db_path).await
}

/// Initialize a SQLite database pool
///
/// Internal function that handles the actual pool initialization.
/// Use `get_pool()` instead for cleaner top-level imports.
async fn init_pool(database_url: &str) -> Result<SqlitePool> {
    // Create parent directory if using a file path
    if database_url != ":memory:" && !database_url.starts_with("sqlite:") {
        if let Some(parent) = Path::new(database_url).parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .context("Failed to create database directory")?;
        }
    }

    // Configure connection options
    let options = if database_url == ":memory:" {
        SqliteConnectOptions::from_str("sqlite::memory:")?.create_if_missing(true)
    } else if database_url.starts_with("sqlite:") {
        SqliteConnectOptions::from_str(database_url)?.create_if_missing(true)
    } else {
        SqliteConnectOptions::from_str(&format!("sqlite://{}", database_url))?
            .create_if_missing(true)
    };

    // Create connection pool
    let pool = SqlitePool::connect_with(options)
        .await
        .context("Failed to create database connection pool")?;

    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init_memory_pool() {
        let pool = init_pool(":memory:").await;
        assert!(pool.is_ok());
    }

    #[tokio::test]
    async fn test_get_pool_with_memory() {
        let pool = get_pool(":memory:").await;
        assert!(pool.is_ok(), "Should be able to create in-memory pool");
    }

    #[tokio::test]
    async fn test_get_pool_with_file() {
        use std::fs;
        let temp_path = "/tmp/test_shared_db.sqlite";

        // Clean up if exists
        let _ = fs::remove_file(temp_path);

        let pool = get_pool(temp_path).await;
        assert!(pool.is_ok(), "Should be able to create file-based pool");

        // Clean up
        drop(pool);
        let _ = fs::remove_file(temp_path);
    }

    #[tokio::test]
    async fn test_pool_is_usable() {
        let pool = get_pool(":memory:").await.unwrap();

        // Should be able to execute basic SQL
        let result = sqlx::query("SELECT 1 as test").fetch_one(&pool).await;

        assert!(result.is_ok(), "Pool should be usable for queries");
    }
}
