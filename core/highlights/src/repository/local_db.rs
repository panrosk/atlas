use anyhow::{Context, Result};
use async_trait::async_trait;
use datasources::domain::DataSource;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::domain::highlight::Highlight;
use crate::repository::HighlightRepository;

pub struct HighlightSqlite {
    pool: SqlitePool,
}

impl HighlightSqlite {
    /// Creates a new HighlightSqlite repository with an already configured pool
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Alternative constructor that takes a reference to a pool (useful for sharing)
    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl HighlightRepository for HighlightSqlite {
    async fn create(&self, highlight: Highlight) -> Result<()> {
        let id_str = highlight.id().to_string();
        let data_source_json = serde_json::to_string(highlight.datasource())?;
        let data_source_type = highlight.datasource().get_data_source_type().to_string();
        let data_source_id = highlight.datasource().get_data_source_id().to_string();

        sqlx::query(
            "INSERT OR IGNORE INTO highlights (id, content, data_source_type, data_source_id, data_source_json) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&id_str)
        .bind(highlight.content())
        .bind(&data_source_type)
        .bind(&data_source_id)
        .bind(&data_source_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get(&self, id: Uuid) -> Result<Option<Highlight>> {
        let row = sqlx::query("SELECT id, content, data_source_json FROM highlights WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let id_str: String = row.get("id");
            let id = Uuid::parse_str(&id_str).context("Invalid UUID in highlights.id")?;
            let content: String = row.get("content");
            let json: String = row.get("data_source_json");
            let data_source: DataSource =
                serde_json::from_str(&json).context("Failed to deserialize DataSource")?;

            Ok(Some(Highlight::new(content, data_source, Some(id))))
        } else {
            Ok(None)
        }
    }

    async fn update(&self, id: Uuid, highlight: Highlight) -> Result<()> {
        let data_source_json = serde_json::to_string(highlight.datasource())?;
        let data_source_type = highlight.datasource().get_data_source_type().to_string();
        let data_source_id = highlight.datasource().get_data_source_id().to_string();

        sqlx::query(
            "UPDATE highlights SET content = ?, data_source_type = ?, data_source_id = ?, data_source_json = ? WHERE id = ?"
        )
        .bind(highlight.content())
        .bind(&data_source_type)
        .bind(&data_source_id)
        .bind(&data_source_json)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM highlights WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn list_all(&self) -> Result<Vec<Highlight>> {
        let rows = sqlx::query("SELECT id, content, data_source_json FROM highlights")
            .fetch_all(&self.pool)
            .await?;

        let highlights = rows
            .into_iter()
            .map(|row| {
                let id_str: String = row.get("id");
                let id = Uuid::parse_str(&id_str).context("Invalid UUID in highlights.id")?;
                let content: String = row.get("content");
                let json: String = row.get("data_source_json");
                let data_source: DataSource =
                    serde_json::from_str(&json).context("Failed to deserialize DataSource")?;

                Ok(Highlight::new(content, data_source, Some(id)))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(highlights)
    }

    async fn get_random(&self) -> Result<Option<Highlight>> {
        let row = sqlx::query(
            "SELECT id, content, data_source_json FROM highlights ORDER BY RANDOM() LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await?;

        if let Some(row) = row {
            let id_str: String = row.get("id");
            let id = Uuid::parse_str(&id_str).context("Invalid UUID in highlights.id")?;
            let content: String = row.get("content");
            let json: String = row.get("data_source_json");
            let data_source: DataSource =
                serde_json::from_str(&json).context("Failed to deserialize DataSource")?;

            Ok(Some(Highlight::new(content, data_source, Some(id))))
        } else {
            Ok(None)
        }
    }

    async fn search(&self, query: &str) -> Result<Vec<Highlight>> {
        let search_pattern = format!("%{}%", query);
        let rows = sqlx::query(
            "SELECT id, content, data_source_json FROM highlights WHERE content LIKE ?",
        )
        .bind(&search_pattern)
        .fetch_all(&self.pool)
        .await?;

        let highlights = rows
            .into_iter()
            .map(|row| {
                let id_str: String = row.get("id");
                let id = Uuid::parse_str(&id_str).context("Invalid UUID in highlights.id")?;
                let content: String = row.get("content");
                let json: String = row.get("data_source_json");
                let data_source: DataSource =
                    serde_json::from_str(&json).context("Failed to deserialize DataSource")?;

                Ok(Highlight::new(content, data_source, Some(id)))
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(highlights)
    }
}
