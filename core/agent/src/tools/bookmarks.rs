use std::sync::Arc;

use async_trait::async_trait;
use bookmarks::{BookmarkService, BookmarkSqlite};
use serde_json::{json, Value};
use yoagent::types::{AgentTool, Content, ToolContext, ToolError, ToolResult};

type BookmarkSvc = BookmarkService<BookmarkSqlite>;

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
// ListBookmarksTool
// ============================================================================

pub struct ListBookmarksTool(pub Arc<BookmarkSvc>);

impl ListBookmarksTool {
    pub fn new(svc: Arc<BookmarkSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListBookmarksTool {
    fn name(&self) -> &str { "list_bookmarks" }
    fn label(&self) -> &str { "List Bookmarks" }
    fn description(&self) -> &str {
        "List all read-it-later bookmarks."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.list_bookmarks().await {
            Ok(bookmarks) => {
                let list: Vec<Value> = bookmarks.iter().map(|b| json!({
                    "slug": b.slug,
                    "url": b.url,
                    "title": b.title,
                    "tags": b.tags,
                    "note": b.note,
                    "status": b.fetch_status.as_str(),
                    "saved_at": b.saved_at,
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// AddBookmarkTool
// ============================================================================

pub struct AddBookmarkTool(pub Arc<BookmarkSvc>);

impl AddBookmarkTool {
    pub fn new(svc: Arc<BookmarkSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for AddBookmarkTool {
    fn name(&self) -> &str { "add_bookmark" }
    fn label(&self) -> &str { "Add Bookmark" }
    fn description(&self) -> &str {
        "Save a URL as a read-it-later bookmark."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["url"],
            "properties": {
                "url": { "type": "string", "description": "URL to bookmark" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let url = match params.get("url").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: url"),
        };
        match self.0.add_bookmark(&url).await {
            Ok(b) => ok(json!({
                "slug": b.slug,
                "url": b.url,
                "title": b.title,
                "status": b.fetch_status.as_str(),
                "saved_at": b.saved_at,
            })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetBookmarkTool
// ============================================================================

pub struct GetBookmarkTool(pub Arc<BookmarkSvc>);

impl GetBookmarkTool {
    pub fn new(svc: Arc<BookmarkSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetBookmarkTool {
    fn name(&self) -> &str { "get_bookmark" }
    fn label(&self) -> &str { "Get Bookmark" }
    fn description(&self) -> &str {
        "Get a single bookmark by its slug."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["slug"],
            "properties": {
                "slug": { "type": "string", "description": "Bookmark slug" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let slug = match params.get("slug").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: slug"),
        };
        match self.0.get_bookmark(&slug).await {
            Ok(Some(b)) => ok(json!({
                "slug": b.slug,
                "url": b.url,
                "title": b.title,
                "excerpt": b.excerpt,
                "author": b.author,
                "tags": b.tags,
                "note": b.note,
                "status": b.fetch_status.as_str(),
                "saved_at": b.saved_at,
                "read_at": b.read_at,
            })),
            Ok(None) => err("Bookmark not found"),
            Err(e) => err(e),
        }
    }
}
