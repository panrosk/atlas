pub mod kindle;

use crate::commands::AppContext;
use anyhow::Result;
use highlights::domain::highlight::Highlight;
use kindle::KindleExtractor;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct HighlightData {
    pub content: String,
    pub datasource: DataSourceData,
}

#[derive(Debug, Deserialize)]
pub struct DataSourceData {
    #[serde(rename = "type")]
    #[allow(dead_code)]
    pub source_type: String,
    pub title: String,
    pub author: String,
    pub cover: Option<String>,
}

#[async_trait::async_trait]
pub trait ExtractionProvider: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn extract(&self, ctx: &AppContext) -> Result<Vec<Highlight>>;
}

pub fn get_available_extractors() -> Vec<Box<dyn ExtractionProvider>> {
    vec![
        Box::new(KindleExtractor::new()),
        // Add new extractors here
    ]
}
