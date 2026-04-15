use std::sync::Arc;

use async_trait::async_trait;
use datasources::domain::datasource::DataSource;
use highlights::HighlightService;
use serde_json::{json, Value};
use uuid::Uuid;
use yoagent::types::{AgentTool, Content, ToolContext, ToolError, ToolResult};

fn ok(value: Value) -> Result<ToolResult, ToolError> {
    Ok(ToolResult {
        content: vec![Content::Text { text: value.to_string() }],
        details: Value::Null,
    })
}

fn err(msg: impl std::fmt::Display) -> Result<ToolResult, ToolError> {
    ok(json!({ "error": msg.to_string() }))
}

fn datasource_json(ds: &DataSource) -> Value {
    match ds {
        DataSource::Book { title, author, .. } => json!({
            "type": "book",
            "title": title,
            "author": author,
        }),
        DataSource::Website { url, title, .. } => json!({
            "type": "website",
            "url": url,
            "title": title,
        }),
        DataSource::RSSFeed { feed_url, episode_title, .. } => json!({
            "type": "rss",
            "feed_url": feed_url,
            "episode_title": episode_title,
        }),
        DataSource::Podcast { episode_title, show_name, .. } => json!({
            "type": "podcast",
            "episode_title": episode_title,
            "show_name": show_name,
        }),
        DataSource::SocialMedia { platform, username, .. } => json!({
            "type": "social",
            "platform": platform,
            "username": username,
        }),
        DataSource::Other { .. } => json!({ "type": "other" }),
    }
}

// ============================================================================
// ListHighlightsTool
// ============================================================================

pub struct ListHighlightsTool(pub Arc<HighlightService>);

impl ListHighlightsTool {
    pub fn new(svc: Arc<HighlightService>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListHighlightsTool {
    fn name(&self) -> &str { "list_highlights" }
    fn label(&self) -> &str { "List Highlights" }
    fn description(&self) -> &str {
        "List all saved highlights across all sources."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.list_all_highlights().await {
            Ok(highlights) => {
                let list: Vec<Value> = highlights.iter().map(|h| json!({
                    "id": h.id(),
                    "content": h.content(),
                    "datasource": datasource_json(h.datasource()),
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// SearchHighlightsTool
// ============================================================================

pub struct SearchHighlightsTool(pub Arc<HighlightService>);

impl SearchHighlightsTool {
    pub fn new(svc: Arc<HighlightService>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for SearchHighlightsTool {
    fn name(&self) -> &str { "search_highlights" }
    fn label(&self) -> &str { "Search Highlights" }
    fn description(&self) -> &str {
        "Full-text search across saved highlights."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["query"],
            "properties": {
                "query": { "type": "string", "description": "Search query" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let query = match params.get("query").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: query"),
        };
        match self.0.search_highlights(&query).await {
            Ok(highlights) => {
                let list: Vec<Value> = highlights.iter().map(|h| json!({
                    "id": h.id(),
                    "content": h.content(),
                    "datasource": datasource_json(h.datasource()),
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetRandomHighlightTool
// ============================================================================

pub struct GetRandomHighlightTool(pub Arc<HighlightService>);

impl GetRandomHighlightTool {
    pub fn new(svc: Arc<HighlightService>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetRandomHighlightTool {
    fn name(&self) -> &str { "get_random_highlight" }
    fn label(&self) -> &str { "Random Highlight" }
    fn description(&self) -> &str {
        "Get a random highlight for serendipitous discovery."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.get_random_highlight().await {
            Ok(Some(h)) => ok(json!({
                "id": h.id(),
                "content": h.content(),
                "datasource": datasource_json(h.datasource()),
            })),
            Ok(None) => ok(json!({ "none": true })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// CreateHighlightTool
// ============================================================================

pub struct CreateHighlightTool(pub Arc<HighlightService>);

impl CreateHighlightTool {
    pub fn new(svc: Arc<HighlightService>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for CreateHighlightTool {
    fn name(&self) -> &str { "create_highlight" }
    fn label(&self) -> &str { "Create Highlight" }
    fn description(&self) -> &str {
        "Save a new highlight with its source information. \
         source_type must be one of: book, website, article."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["content", "source_title", "source_type"],
            "properties": {
                "content": { "type": "string", "description": "The highlighted text" },
                "source_title": { "type": "string", "description": "Title of the source" },
                "source_author": { "type": "string", "description": "Author (for books)" },
                "source_type": {
                    "type": "string",
                    "enum": ["book", "website", "article"]
                }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let content = match params.get("content").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: content"),
        };
        let source_title = match params.get("source_title").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: source_title"),
        };
        let source_author = params.get("source_author").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string();
        let source_type = params.get("source_type").and_then(|v| v.as_str()).unwrap_or("book");

        let datasource = match source_type {
            "book" => DataSource::Book {
                id: Uuid::new_v4(),
                title: source_title,
                author: source_author,
                cover: None,
            },
            "website" | "article" => DataSource::Website {
                id: Uuid::new_v4(),
                url: source_title,
                title: None,
            },
            other => return err(format!("Unknown source_type: {other}")),
        };

        match self.0.create_highlight(content, datasource).await {
            Ok(h) => ok(json!({
                "id": h.id(),
                "content": h.content(),
                "datasource": datasource_json(h.datasource()),
            })),
            Err(e) => err(e),
        }
    }
}
