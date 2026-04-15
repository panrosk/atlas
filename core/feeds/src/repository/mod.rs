use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::{FromRow, SqlitePool};

use crate::domain::FeedMetadata;

pub mod init;
pub use init::{create_in_memory_database, init_database};

// ============================================================================
// FeedRepository trait
// ============================================================================

#[async_trait]
pub trait FeedRepository: Send + Sync {
    /// Insert a new feed subscription.
    async fn insert(&self, feed: &FeedMetadata) -> Result<()>;

    /// Get a feed by its URL (authoritative identity).
    async fn get_by_url(&self, feed_url: &str) -> Result<Option<FeedMetadata>>;

    /// Get a feed by its slug.
    async fn get_by_slug(&self, slug: &str) -> Result<Option<FeedMetadata>>;

    /// List all feeds ordered by title.
    async fn list_all(&self) -> Result<Vec<FeedMetadata>>;

    /// Delete a feed by slug.
    async fn delete(&self, slug: &str) -> Result<()>;

    /// Update last_fetched_at, fetch_count, and article_count after a fetch.
    async fn update_counts(
        &self,
        slug: &str,
        last_fetched_at: &str,
        fetch_count: u32,
        article_count: u32,
    ) -> Result<()>;

    /// Add an article ID to read_articles for a feed.
    async fn mark_read(&self, slug: &str, article_id: &str) -> Result<()>;

    /// Remove an article ID from read_articles for a feed.
    async fn mark_unread(&self, slug: &str, article_id: &str) -> Result<()>;
}

// ============================================================================
// DB row type
// ============================================================================

#[derive(FromRow)]
struct FeedRow {
    id: String,
    feed_url: String,
    slug: String,
    title: String,
    description: Option<String>,
    home_url: Option<String>,
    format: String,
    tags_json: String,
    read_articles_json: String,
    added_at: String,
    last_fetched_at: String,
    fetch_count: i64,
    article_count: i64,
}

impl TryFrom<FeedRow> for FeedMetadata {
    type Error = anyhow::Error;

    fn try_from(row: FeedRow) -> Result<Self> {
        let tags: Vec<String> = serde_json::from_str(&row.tags_json)
            .with_context(|| format!("failed to parse tags_json for feed '{}'", row.slug))?;
        let read_articles: Vec<String> = serde_json::from_str(&row.read_articles_json)
            .with_context(|| {
                format!(
                    "failed to parse read_articles_json for feed '{}'",
                    row.slug
                )
            })?;
        Ok(FeedMetadata {
            id: row.id,
            feed_url: row.feed_url,
            slug: row.slug,
            title: row.title,
            description: row.description,
            home_url: row.home_url,
            format: row.format,
            tags,
            read_articles,
            added_at: row.added_at,
            last_fetched_at: row.last_fetched_at,
            fetch_count: row.fetch_count as u32,
            article_count: row.article_count as u32,
        })
    }
}

// ============================================================================
// FeedSqlite
// ============================================================================

pub struct FeedSqlite {
    pool: SqlitePool,
}

impl FeedSqlite {
    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl FeedRepository for FeedSqlite {
    async fn insert(&self, feed: &FeedMetadata) -> Result<()> {
        let tags_json = serde_json::to_string(&feed.tags).context("failed to serialize tags")?;
        let read_articles_json =
            serde_json::to_string(&feed.read_articles).context("failed to serialize read_articles")?;

        sqlx::query(
            r#"
            INSERT INTO feeds
                (id, feed_url, slug, title, description, home_url, format,
                 tags_json, read_articles_json, added_at, last_fetched_at,
                 fetch_count, article_count)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&feed.id)
        .bind(&feed.feed_url)
        .bind(&feed.slug)
        .bind(&feed.title)
        .bind(&feed.description)
        .bind(&feed.home_url)
        .bind(&feed.format)
        .bind(&tags_json)
        .bind(&read_articles_json)
        .bind(&feed.added_at)
        .bind(&feed.last_fetched_at)
        .bind(feed.fetch_count as i64)
        .bind(feed.article_count as i64)
        .execute(&self.pool)
        .await
        .context("failed to insert feed")?;

        Ok(())
    }

    async fn get_by_url(&self, feed_url: &str) -> Result<Option<FeedMetadata>> {
        let row = sqlx::query_as::<_, FeedRow>("SELECT * FROM feeds WHERE feed_url = ?")
            .bind(feed_url)
            .fetch_optional(&self.pool)
            .await
            .context("failed to query feed by url")?;

        row.map(FeedMetadata::try_from).transpose()
    }

    async fn get_by_slug(&self, slug: &str) -> Result<Option<FeedMetadata>> {
        let row = sqlx::query_as::<_, FeedRow>("SELECT * FROM feeds WHERE slug = ?")
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .context("failed to query feed by slug")?;

        row.map(FeedMetadata::try_from).transpose()
    }

    async fn list_all(&self) -> Result<Vec<FeedMetadata>> {
        let rows = sqlx::query_as::<_, FeedRow>("SELECT * FROM feeds ORDER BY title ASC")
            .fetch_all(&self.pool)
            .await
            .context("failed to list feeds")?;

        rows.into_iter().map(FeedMetadata::try_from).collect()
    }

    async fn delete(&self, slug: &str) -> Result<()> {
        sqlx::query("DELETE FROM feeds WHERE slug = ?")
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to delete feed")?;
        Ok(())
    }

    async fn update_counts(
        &self,
        slug: &str,
        last_fetched_at: &str,
        fetch_count: u32,
        article_count: u32,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE feeds SET last_fetched_at = ?, fetch_count = ?, article_count = ? WHERE slug = ?",
        )
        .bind(last_fetched_at)
        .bind(fetch_count as i64)
        .bind(article_count as i64)
        .bind(slug)
        .execute(&self.pool)
        .await
        .context("failed to update feed counts")?;
        Ok(())
    }

    async fn mark_read(&self, slug: &str, article_id: &str) -> Result<()> {
        let feed = self
            .get_by_slug(slug)
            .await?
            .with_context(|| format!("feed '{}' not found", slug))?;

        if feed.read_articles.contains(&article_id.to_string()) {
            return Ok(());
        }

        let mut ids = feed.read_articles;
        ids.push(article_id.to_string());
        let json = serde_json::to_string(&ids).context("failed to serialize read_articles")?;

        sqlx::query("UPDATE feeds SET read_articles_json = ? WHERE slug = ?")
            .bind(&json)
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to mark article as read")?;

        Ok(())
    }

    async fn mark_unread(&self, slug: &str, article_id: &str) -> Result<()> {
        let feed = self
            .get_by_slug(slug)
            .await?
            .with_context(|| format!("feed '{}' not found", slug))?;

        let ids: Vec<String> = feed
            .read_articles
            .into_iter()
            .filter(|id| id != article_id)
            .collect();
        let json = serde_json::to_string(&ids).context("failed to serialize read_articles")?;

        sqlx::query("UPDATE feeds SET read_articles_json = ? WHERE slug = ?")
            .bind(&json)
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to mark article as unread")?;

        Ok(())
    }
}
