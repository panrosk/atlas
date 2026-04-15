use crate::domain::highlight::Highlight;
use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

pub mod init;
pub mod local_db;

pub use init::{create_file_database, create_in_memory_database, init_database};
pub use local_db::HighlightSqlite;

// This trait implementations is need since no native async trade. Note to self
#[async_trait]
pub trait HighlightRepository: Send + Sync {
    async fn create(&self, highlight: Highlight) -> Result<()>;
    async fn get(&self, id: Uuid) -> Result<Option<Highlight>>;
    async fn update(&self, id: Uuid, highlight: Highlight) -> Result<()>;
    async fn delete(&self, id: Uuid) -> Result<()>;
    async fn list_all(&self) -> Result<Vec<Highlight>>;
    async fn get_random(&self) -> Result<Option<Highlight>>;
    async fn search(&self, query: &str) -> Result<Vec<Highlight>>;
}
