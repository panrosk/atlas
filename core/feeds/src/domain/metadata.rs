use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedMetadata {
    pub id: String,
    pub feed_url: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_url: Option<String>,
    /// "rss2" or "atom"
    pub format: String,
    /// URL-safe folder name under feeds_root
    pub slug: String,
    pub added_at: String,
    pub last_fetched_at: String,
    pub fetch_count: u32,
    pub article_count: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Set of article IDs the user has read
    #[serde(default)]
    pub read_articles: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ArticleSummary {
    /// Canonical article ID from the feed (guid / Atom id)
    pub id: String,
    /// Slug used as filename (without .abf)
    pub slug: String,
    pub title: String,
    pub published_at: Option<String>,
    pub abf_path: PathBuf,
}
