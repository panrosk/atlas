pub mod generic;
pub mod metadata;
pub mod registry;
pub mod site_specific;

pub use crate::generic::GenericExtractor;
pub use crate::metadata::MetadataExtractor;
pub use crate::metadata::PageMetadata;
pub use crate::registry::ExtractorRegistry;

#[derive(Debug, Clone)]
pub struct ExtractedPage {
    pub title: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub content_html: String,
    pub published: Option<String>,
    pub domain: String,
    pub favicon: Option<String>,
    pub image: Option<String>,
    pub word_count: usize,
}

pub trait WebExtractor: Send + Sync {
    fn matches_url(&self, url: &url::Url) -> bool;
    fn can_extract(&self, url: &url::Url, html: &str) -> bool;
    fn extract(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage>;
    fn needs_api(&self) -> bool {
        false
    }
}
