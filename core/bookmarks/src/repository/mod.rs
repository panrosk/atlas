use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::{FromRow, SqlitePool};

use crate::domain::{Bookmark, FetchStatus};

pub mod init;
pub use init::{create_in_memory_database, init_database};

#[async_trait]
pub trait BookmarkRepository: Send + Sync {
    /// Insert a new bookmark.
    async fn insert(&self, bookmark: &Bookmark) -> Result<()>;

    /// Get a bookmark by its URL (authoritative identity).
    async fn get_by_url(&self, url: &str) -> Result<Option<Bookmark>>;

    /// Get a bookmark by its slug.
    async fn get_by_slug(&self, slug: &str) -> Result<Option<Bookmark>>;

    /// List all bookmarks ordered by saved_at descending.
    async fn list_all(&self) -> Result<Vec<Bookmark>>;

    /// List bookmarks by fetch status.
    async fn list_by_status(&self, status: FetchStatus) -> Result<Vec<Bookmark>>;

    /// Update bookmark after successful fetch.
    async fn mark_fetched(
        &self,
        slug: &str,
        title: &str,
        excerpt: Option<&str>,
        author: Option<&str>,
        published_at: Option<&str>,
        abf_path: &str,
    ) -> Result<()>;

    /// Update bookmark fetch status.
    async fn update_status(&self, slug: &str, status: FetchStatus) -> Result<()>;

    /// Mark bookmark as read.
    async fn mark_read(&self, slug: &str) -> Result<()>;

    /// Mark bookmark as unread.
    async fn mark_unread(&self, slug: &str) -> Result<()>;

    /// Update tags for a bookmark.
    async fn update_tags(&self, slug: &str, tags: Vec<String>) -> Result<()>;

    /// Update note for a bookmark.
    async fn update_note(&self, slug: &str, note: Option<&str>) -> Result<()>;

    /// Delete a bookmark by slug.
    async fn delete(&self, slug: &str) -> Result<()>;
}

pub struct BookmarkSqlite {
    pool: SqlitePool,
}

impl BookmarkSqlite {
    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[derive(FromRow)]
struct BookmarkRow {
    id: String,
    url: String,
    slug: String,
    title: String,
    excerpt: Option<String>,
    author: Option<String>,
    published_at: Option<String>,
    source_domain: String,
    saved_at: String,
    read_at: Option<String>,
    fetch_status: String,
    abf_path: Option<String>,
    tags_json: String,
    note: Option<String>,
}

impl TryFrom<BookmarkRow> for Bookmark {
    type Error = anyhow::Error;

    fn try_from(row: BookmarkRow) -> Result<Self> {
        let tags: Vec<String> = serde_json::from_str(&row.tags_json)
            .with_context(|| format!("failed to parse tags_json for bookmark '{}'", row.slug))?;
        Ok(Bookmark {
            id: row.id,
            url: row.url,
            slug: row.slug,
            title: row.title,
            excerpt: row.excerpt,
            author: row.author,
            published_at: row.published_at,
            source_domain: row.source_domain,
            saved_at: row.saved_at,
            read_at: row.read_at,
            fetch_status: FetchStatus::from_str(&row.fetch_status),
            abf_path: row.abf_path,
            tags,
            note: row.note,
        })
    }
}

#[async_trait]
impl BookmarkRepository for BookmarkSqlite {
    async fn insert(&self, bookmark: &Bookmark) -> Result<()> {
        let tags_json = serde_json::to_string(&bookmark.tags).context("failed to serialize tags")?;

        sqlx::query(
            r#"
            INSERT INTO bookmarks
                (id, url, slug, title, excerpt, author, published_at, source_domain,
                 saved_at, read_at, fetch_status, abf_path, tags_json, note)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&bookmark.id)
        .bind(&bookmark.url)
        .bind(&bookmark.slug)
        .bind(&bookmark.title)
        .bind(&bookmark.excerpt)
        .bind(&bookmark.author)
        .bind(&bookmark.published_at)
        .bind(&bookmark.source_domain)
        .bind(&bookmark.saved_at)
        .bind(&bookmark.read_at)
        .bind(bookmark.fetch_status.as_str())
        .bind(&bookmark.abf_path)
        .bind(&tags_json)
        .bind(&bookmark.note)
        .execute(&self.pool)
        .await
        .context("failed to insert bookmark")?;

        Ok(())
    }

    async fn get_by_url(&self, url: &str) -> Result<Option<Bookmark>> {
        let row = sqlx::query_as::<_, BookmarkRow>("SELECT * FROM bookmarks WHERE url = ?")
            .bind(url)
            .fetch_optional(&self.pool)
            .await
            .context("failed to query bookmark by url")?;

        row.map(Bookmark::try_from).transpose()
    }

    async fn get_by_slug(&self, slug: &str) -> Result<Option<Bookmark>> {
        let row = sqlx::query_as::<_, BookmarkRow>("SELECT * FROM bookmarks WHERE slug = ?")
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .context("failed to query bookmark by slug")?;

        row.map(Bookmark::try_from).transpose()
    }

    async fn list_all(&self) -> Result<Vec<Bookmark>> {
        let rows = sqlx::query_as::<_, BookmarkRow>("SELECT * FROM bookmarks ORDER BY saved_at DESC")
            .fetch_all(&self.pool)
            .await
            .context("failed to list bookmarks")?;

        rows.into_iter().map(Bookmark::try_from).collect()
    }

    async fn list_by_status(&self, status: FetchStatus) -> Result<Vec<Bookmark>> {
        let rows = sqlx::query_as::<_, BookmarkRow>(
            "SELECT * FROM bookmarks WHERE fetch_status = ? ORDER BY saved_at DESC"
        )
        .bind(status.as_str())
        .fetch_all(&self.pool)
        .await
        .context("failed to list bookmarks by status")?;

        rows.into_iter().map(Bookmark::try_from).collect()
    }

    async fn mark_fetched(
        &self,
        slug: &str,
        title: &str,
        excerpt: Option<&str>,
        author: Option<&str>,
        published_at: Option<&str>,
        abf_path: &str,
    ) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE bookmarks 
            SET title = ?, excerpt = ?, author = ?, published_at = ?, fetch_status = 'fetched', abf_path = ?
            WHERE slug = ?
            "#,
        )
        .bind(title)
        .bind(excerpt)
        .bind(author)
        .bind(published_at)
        .bind(abf_path)
        .bind(slug)
        .execute(&self.pool)
        .await
        .context("failed to mark bookmark as fetched")?;

        Ok(())
    }

    async fn update_status(&self, slug: &str, status: FetchStatus) -> Result<()> {
        sqlx::query("UPDATE bookmarks SET fetch_status = ? WHERE slug = ?")
            .bind(status.as_str())
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to update bookmark status")?;

        Ok(())
    }

    async fn mark_read(&self, slug: &str) -> Result<()> {
        let now = chrono::Utc::now().to_rfc3339();
        sqlx::query("UPDATE bookmarks SET read_at = ? WHERE slug = ?")
            .bind(&now)
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to mark bookmark as read")?;

        Ok(())
    }

    async fn mark_unread(&self, slug: &str) -> Result<()> {
        sqlx::query("UPDATE bookmarks SET read_at = NULL WHERE slug = ?")
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to mark bookmark as unread")?;

        Ok(())
    }

    async fn update_tags(&self, slug: &str, tags: Vec<String>) -> Result<()> {
        let tags_json = serde_json::to_string(&tags).context("failed to serialize tags")?;
        sqlx::query("UPDATE bookmarks SET tags_json = ? WHERE slug = ?")
            .bind(&tags_json)
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to update bookmark tags")?;

        Ok(())
    }

    async fn update_note(&self, slug: &str, note: Option<&str>) -> Result<()> {
        sqlx::query("UPDATE bookmarks SET note = ? WHERE slug = ?")
            .bind(note)
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to update bookmark note")?;

        Ok(())
    }

    async fn delete(&self, slug: &str) -> Result<()> {
        sqlx::query("DELETE FROM bookmarks WHERE slug = ?")
            .bind(slug)
            .execute(&self.pool)
            .await
            .context("failed to delete bookmark")?;

        Ok(())
    }
}