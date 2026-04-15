/// Unified internal model for RSS 2.0 and Atom 1.0 feeds.

#[derive(Debug, Clone)]
pub struct ParsedFeed {
    pub title: String,
    pub feed_url: String,
    pub home_url: Option<String>,
    pub description: Option<String>,
    pub language: Option<String>,
    /// "rss2" or "atom"
    pub format: String,
    pub items: Vec<ParsedItem>,
}

#[derive(Debug, Clone)]
pub struct ParsedItem {
    pub id: String,
    pub title: String,
    pub url: Option<String>,
    /// Pre-rendered HTML content (from content:encoded or Atom <content>)
    pub content_html: Option<String>,
    /// Plain-text summary / description
    pub summary: Option<String>,
    pub published_at: Option<String>,
    pub author: Option<String>,
}
