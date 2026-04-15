use std::sync::Arc;

use async_trait::async_trait;
use feeds::{FeedService, FeedSqlite};
use serde_json::{json, Value};
use yoagent::types::{AgentTool, Content, ToolContext, ToolError, ToolResult};

type FeedSvc = FeedService<FeedSqlite>;

fn ok(value: Value) -> Result<ToolResult, ToolError> {
    Ok(ToolResult {
        content: vec![Content::Text { text: value.to_string() }],
        details: Value::Null,
    })
}

fn err(msg: impl std::fmt::Display) -> Result<ToolResult, ToolError> {
    ok(json!({ "error": msg.to_string() }))
}

// ============================================================================
// ListFeedsTool
// ============================================================================

pub struct ListFeedsTool(pub Arc<FeedSvc>);

impl ListFeedsTool {
    pub fn new(svc: Arc<FeedSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListFeedsTool {
    fn name(&self) -> &str { "list_feeds" }
    fn label(&self) -> &str { "List Feeds" }
    fn description(&self) -> &str {
        "List all subscribed RSS/Atom feeds."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.list_feeds().await {
            Ok(feeds) => {
                let list: Vec<Value> = feeds.iter().map(|f| json!({
                    "slug": f.slug,
                    "title": f.title,
                    "url": f.feed_url,
                    "last_fetched_at": f.last_fetched_at,
                    "article_count": f.article_count,
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// AddFeedTool
// ============================================================================

pub struct AddFeedTool(pub Arc<FeedSvc>);

impl AddFeedTool {
    pub fn new(svc: Arc<FeedSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for AddFeedTool {
    fn name(&self) -> &str { "add_feed" }
    fn label(&self) -> &str { "Add Feed" }
    fn description(&self) -> &str {
        "Subscribe to a new RSS or Atom feed by URL."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["url"],
            "properties": {
                "url": { "type": "string", "description": "Feed URL" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let url = match params.get("url").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: url"),
        };
        match self.0.add_feed(&url).await {
            Ok(f) => ok(json!({
                "slug": f.slug,
                "title": f.title,
                "url": f.feed_url,
                "article_count": f.article_count,
            })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// FetchFeedTool
// ============================================================================

pub struct FetchFeedTool(pub Arc<FeedSvc>);

impl FetchFeedTool {
    pub fn new(svc: Arc<FeedSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for FetchFeedTool {
    fn name(&self) -> &str { "fetch_feed" }
    fn label(&self) -> &str { "Fetch Feed" }
    fn description(&self) -> &str {
        "Fetch new articles for a subscribed feed by its slug."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["slug"],
            "properties": {
                "slug": { "type": "string", "description": "Feed slug" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let slug = match params.get("slug").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: slug"),
        };
        match self.0.fetch_feed(&slug).await {
            Ok(result) => ok(json!({
                "new_articles": result.new_articles,
                "skipped": result.skipped,
            })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// ListArticlesTool
// ============================================================================

pub struct ListArticlesTool(pub Arc<FeedSvc>);

impl ListArticlesTool {
    pub fn new(svc: Arc<FeedSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListArticlesTool {
    fn name(&self) -> &str { "list_articles" }
    fn label(&self) -> &str { "List Articles" }
    fn description(&self) -> &str {
        "List articles for a given feed by its slug."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["slug"],
            "properties": {
                "slug": { "type": "string", "description": "Feed slug" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let slug = match params.get("slug").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: slug"),
        };
        match self.0.list_articles(&slug) {
            Ok(articles) => {
                let list: Vec<Value> = articles.iter().map(|a| json!({
                    "id": a.id,
                    "slug": a.slug,
                    "title": a.title,
                    "published_at": a.published_at,
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}
