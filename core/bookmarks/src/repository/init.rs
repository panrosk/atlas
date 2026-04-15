use anyhow::Result;
use sqlx::SqlitePool;

const MIGRATIONS: &[&str] = &[include_str!("migrations/001_bookmarks_schema.sql")];

/// Initialize the database schema for the bookmarks domain.
/// Idempotent — safe to run multiple times.
pub async fn init_database(pool: &SqlitePool) -> Result<()> {
    use sqlx::Executor;
    for (index, migration) in MIGRATIONS.iter().enumerate() {
        pool.execute(*migration)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to run bookmarks migration {}: {}", index + 1, e))?;
    }
    Ok(())
}

/// Creates an in-memory SQLite database with the bookmarks schema initialized.
/// Useful for testing.
pub async fn create_in_memory_database() -> Result<SqlitePool> {
    let pool = SqlitePool::connect("sqlite::memory:").await?;
    init_database(&pool).await?;
    Ok(pool)
}