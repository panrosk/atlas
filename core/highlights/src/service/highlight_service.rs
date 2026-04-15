use crate::domain::highlight::Highlight;
use crate::repository::HighlightRepository;
use anyhow::Result;
use datasources::domain::DataSource;
use datasources::repository::DataSourceRepository;
use std::sync::Arc;

/// Service layer for managing highlights with proper datasource deduplication
pub struct HighlightService {
    highlight_repo: Arc<dyn HighlightRepository>,
    datasource_repo: Arc<dyn DataSourceRepository>,
}

impl HighlightService {
    /// Creates a new HighlightService with the given repositories
    pub fn new(
        highlight_repo: Arc<dyn HighlightRepository>,
        datasource_repo: Arc<dyn DataSourceRepository>,
    ) -> Self {
        Self {
            highlight_repo,
            datasource_repo,
        }
    }

    /// Creates a highlight with proper datasource deduplication
    ///
    /// This method ensures that datasources are deduplicated by:
    /// 1. Checking if a datasource with the same natural key already exists
    /// 2. If it exists, using the existing datasource
    /// 3. If it doesn't exist, creating a new datasource
    /// 4. Creating the highlight with the canonical datasource
    pub async fn create_highlight(
        &self,
        content: String,
        datasource: DataSource,
    ) -> Result<Highlight> {
        // Deduplicate datasource using find_or_create
        // This will return existing datasource if found, or create new one
        let canonical_datasource = self.datasource_repo.find_or_create(&datasource).await?;

        // Create highlight with canonical datasource (with correct ID)
        let highlight = Highlight::new(content, canonical_datasource, None);

        // Save highlight to database
        self.highlight_repo.create(highlight.clone()).await?;

        Ok(highlight)
    }

    /// Batch create highlights (useful for extractors)
    ///
    /// This method processes multiple highlights efficiently, deduplicating
    /// datasources along the way. Returns a vector of results, where each
    /// result is either a successfully created highlight or an error.
    pub async fn create_highlights_batch(
        &self,
        highlights_data: Vec<(String, DataSource)>,
    ) -> Vec<Result<Highlight>> {
        let mut results = Vec::new();

        for (content, datasource) in highlights_data {
            let result = self.create_highlight(content, datasource).await;
            results.push(result);
        }

        results
    }

    /// Get a highlight by ID (delegates to repository)
    pub async fn get_highlight(&self, id: uuid::Uuid) -> Result<Option<Highlight>> {
        self.highlight_repo.get(id).await
    }

    /// List all highlights (delegates to repository)
    pub async fn list_all_highlights(&self) -> Result<Vec<Highlight>> {
        self.highlight_repo.list_all().await
    }

    /// Get a random highlight (delegates to repository)
    pub async fn get_random_highlight(&self) -> Result<Option<Highlight>> {
        self.highlight_repo.get_random().await
    }

    /// Search highlights by content (delegates to repository)
    pub async fn search_highlights(&self, query: &str) -> Result<Vec<Highlight>> {
        self.highlight_repo.search(query).await
    }

    /// Delete a highlight by ID (delegates to repository)
    pub async fn delete_highlight(&self, id: uuid::Uuid) -> Result<()> {
        self.highlight_repo.delete(id).await
    }

    /// Update a highlight (delegates to repository)
    pub async fn update_highlight(&self, id: uuid::Uuid, highlight: Highlight) -> Result<()> {
        self.highlight_repo.update(id, highlight).await
    }
}
