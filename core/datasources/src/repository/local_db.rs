use anyhow::{Context, Result};
use async_trait::async_trait;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::domain::datasource::{DataSource, DataSourceType};
use crate::repository::DataSourceRepository;

pub struct SqliteDataSourceRepository {
    pool: SqlitePool,
}

impl SqliteDataSourceRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl DataSourceRepository for SqliteDataSourceRepository {
    async fn find_by_natural_key(&self, datasource: &DataSource) -> Result<Option<DataSource>> {
        match datasource {
            DataSource::Book { title, author, .. } => {
                let row = sqlx::query(
                    "SELECT id, metadata_json FROM datasources
                     WHERE type = 'Book' AND title = ? AND author = ?",
                )
                .bind(title)
                .bind(author)
                .fetch_optional(&self.pool)
                .await?;

                if let Some(row) = row {
                    let metadata_json: String = row.get("metadata_json");
                    let datasource: DataSource = serde_json::from_str(&metadata_json)
                        .context("Failed to deserialize DataSource")?;
                    Ok(Some(datasource))
                } else {
                    Ok(None)
                }
            }
            DataSource::Website { url, .. } => {
                let row = sqlx::query(
                    "SELECT id, metadata_json FROM datasources
                     WHERE type = 'Website' AND url = ?",
                )
                .bind(url)
                .fetch_optional(&self.pool)
                .await?;

                if let Some(row) = row {
                    let metadata_json: String = row.get("metadata_json");
                    let datasource: DataSource = serde_json::from_str(&metadata_json)
                        .context("Failed to deserialize DataSource")?;
                    Ok(Some(datasource))
                } else {
                    Ok(None)
                }
            }
            DataSource::Podcast {
                episode_title,
                show_name,
                ..
            } => {
                let row = sqlx::query(
                    "SELECT id, metadata_json FROM datasources
                     WHERE type = 'Podcast' AND title = ? AND author = ?",
                )
                .bind(episode_title)
                .bind(show_name)
                .fetch_optional(&self.pool)
                .await?;

                if let Some(row) = row {
                    let metadata_json: String = row.get("metadata_json");
                    let datasource: DataSource = serde_json::from_str(&metadata_json)
                        .context("Failed to deserialize DataSource")?;
                    Ok(Some(datasource))
                } else {
                    Ok(None)
                }
            }
            DataSource::RSSFeed { feed_url, .. } => {
                let row = sqlx::query(
                    "SELECT id, metadata_json FROM datasources
                     WHERE type = 'RSSFeed' AND url = ?",
                )
                .bind(feed_url)
                .fetch_optional(&self.pool)
                .await?;

                if let Some(row) = row {
                    let metadata_json: String = row.get("metadata_json");
                    let datasource: DataSource = serde_json::from_str(&metadata_json)
                        .context("Failed to deserialize DataSource")?;
                    Ok(Some(datasource))
                } else {
                    Ok(None)
                }
            }
            DataSource::SocialMedia {
                platform, username, ..
            } => {
                let row = sqlx::query(
                    "SELECT id, metadata_json FROM datasources
                     WHERE type = 'SocialMedia' AND platform = ? AND (? IS NULL OR author = ?)",
                )
                .bind(platform)
                .bind(username.as_ref())
                .bind(username.as_ref())
                .fetch_optional(&self.pool)
                .await?;

                if let Some(row) = row {
                    let metadata_json: String = row.get("metadata_json");
                    let datasource: DataSource = serde_json::from_str(&metadata_json)
                        .context("Failed to deserialize DataSource")?;
                    Ok(Some(datasource))
                } else {
                    Ok(None)
                }
            }
            DataSource::Other { .. } => Ok(None),
        }
    }

    async fn create(&self, datasource: &DataSource) -> Result<DataSource> {
        let id = datasource.get_data_source_id();
        let ds_type = datasource.get_data_source_type();
        let metadata_json = serde_json::to_string(datasource)?;

        match datasource {
            DataSource::Book { title, author, .. } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, title, author, metadata_json)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(title)
                .bind(author)
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
            DataSource::Website { url, title, .. } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, url, title, metadata_json)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(url)
                .bind(title.as_ref())
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
            DataSource::Podcast {
                episode_title,
                show_name,
                ..
            } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, title, author, metadata_json)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(episode_title)
                .bind(show_name)
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
            DataSource::RSSFeed { feed_url, .. } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, url, metadata_json)
                     VALUES (?, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(feed_url)
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
            DataSource::SocialMedia {
                platform, username, ..
            } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, platform, author, metadata_json)
                     VALUES (?, ?, ?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(platform)
                .bind(username.as_ref())
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
            DataSource::Other { .. } => {
                sqlx::query(
                    "INSERT INTO datasources (id, type, metadata_json)
                     VALUES (?, ?, ?)",
                )
                .bind(id.to_string())
                .bind(ds_type.to_string())
                .bind(&metadata_json)
                .execute(&self.pool)
                .await?;
            }
        }

        Ok(datasource.clone())
    }

    async fn find_or_create(&self, datasource: &DataSource) -> Result<DataSource> {
        if let Some(existing) = self.find_by_natural_key(datasource).await? {
            Ok(existing)
        } else {
            self.create(datasource).await
        }
    }

    async fn get(&self, id: Uuid) -> Result<Option<DataSource>> {
        let row = sqlx::query("SELECT metadata_json FROM datasources WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        if let Some(row) = row {
            let metadata_json: String = row.get("metadata_json");
            let datasource: DataSource =
                serde_json::from_str(&metadata_json).context("Failed to deserialize DataSource")?;
            Ok(Some(datasource))
        } else {
            Ok(None)
        }
    }

    async fn list_all(&self) -> Result<Vec<DataSource>> {
        let rows = sqlx::query("SELECT metadata_json FROM datasources")
            .fetch_all(&self.pool)
            .await?;

        let datasources = rows
            .into_iter()
            .map(|row| {
                let metadata_json: String = row.get("metadata_json");
                serde_json::from_str(&metadata_json).context("Failed to deserialize DataSource")
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(datasources)
    }

    async fn list_by_type(&self, datasource_type: DataSourceType) -> Result<Vec<DataSource>> {
        let rows = sqlx::query("SELECT metadata_json FROM datasources WHERE type = ?")
            .bind(datasource_type.to_string())
            .fetch_all(&self.pool)
            .await?;

        let datasources = rows
            .into_iter()
            .map(|row| {
                let metadata_json: String = row.get("metadata_json");
                serde_json::from_str(&metadata_json).context("Failed to deserialize DataSource")
            })
            .collect::<Result<Vec<_>>>()?;

        Ok(datasources)
    }
}
