use anyhow::Result;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::str::FromStr;

const MIGRATIONS: &[&str] = &[include_str!("migrations/001_initial_schema.sql")];

pub async fn init_database(pool: &SqlitePool) -> Result<()> {
    use sqlx::Executor;

    for (index, migration) in MIGRATIONS.iter().enumerate() {
        pool.execute(*migration)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to run migration {}: {}", index + 1, e))?;
    }

    Ok(())
}

pub async fn create_in_memory_database() -> Result<SqlitePool> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init_database(&pool).await?;
    Ok(pool)
}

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

        init_database(&pool)
            .await
            .expect("Failed to initialize database");

        init_database(&pool)
            .await
            .expect("Failed to re-initialize database");
    }

    #[tokio::test]
    async fn test_create_in_memory_database() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create in-memory database");

        sqlx::query("SELECT COUNT(*) FROM devices")
            .fetch_one(&pool)
            .await
            .expect("Devices table does not exist");

        sqlx::query("SELECT COUNT(*) FROM book_devices")
            .fetch_one(&pool)
            .await
            .expect("Book_devices table does not exist");
    }

    #[tokio::test]
    async fn test_schema_tables_created() {
        let pool = create_in_memory_database()
            .await
            .expect("Failed to create database");

        let tables: Vec<String> =
            sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
                .fetch_all(&pool)
                .await
                .expect("Failed to query tables");

        assert!(tables.contains(&"devices".to_string()));
        assert!(tables.contains(&"book_devices".to_string()));
    }
}
