use crate::domain::datasource::{DataSource, DataSourceType};
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

pub mod init;
pub mod local_db;

pub use init::{create_file_database, create_in_memory_database, init_database};

#[async_trait]
pub trait DataSourceRepository: Send + Sync {
    /// Find an existing datasource by its natural key (title+author for books, url for websites, etc)
    async fn find_by_natural_key(&self, datasource: &DataSource) -> Result<Option<DataSource>>;

    /// Create a new datasource
    async fn create(&self, datasource: &DataSource) -> Result<DataSource>;

    /// Find or create (upsert) - returns datasource with correct ID
    async fn find_or_create(&self, datasource: &DataSource) -> Result<DataSource>;

    /// Get by ID
    async fn get(&self, id: Uuid) -> Result<Option<DataSource>>;

    /// List all datasources (useful for UI)
    async fn list_all(&self) -> Result<Vec<DataSource>>;

    /// List by type
    async fn list_by_type(&self, datasource_type: DataSourceType) -> Result<Vec<DataSource>>;
}
