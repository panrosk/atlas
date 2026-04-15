use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use books::domain::book::ReadStatus;
use books::services::book::ListBooksOptions;
use books::{BookService, BookSqlite, LocalFileStorage};
use serde_json::{json, Value};
use uuid::Uuid;
use yoagent::types::{AgentTool, ToolContext, ToolError, ToolResult};

use crate::tools::LIST_LIMIT;

type BookSvc = BookService<BookSqlite, LocalFileStorage>;

fn ok(value: Value) -> Result<ToolResult, ToolError> {
    Ok(ToolResult {
        content: vec![yoagent::types::Content::Text {
            text: value.to_string(),
        }],
        details: Value::Null,
    })
}

fn err(msg: impl std::fmt::Display) -> Result<ToolResult, ToolError> {
    ok(json!({ "error": msg.to_string() }))
}

// ============================================================================
// ListBooksTool
// ============================================================================

pub struct ListBooksTool(pub Arc<BookSvc>);

impl ListBooksTool {
    pub fn new(svc: Arc<BookSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListBooksTool {
    fn name(&self) -> &str {
        "list_books"
    }
    fn label(&self) -> &str {
        "List Books"
    }
    fn description(&self) -> &str {
        "List all books in the library. Optionally filter by reading status: \
         'ToRead', 'Reading', 'Finished', 'Abandoned', 'Reference'."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "status": {
                    "type": "string",
                    "enum": ["ToRead", "Reading", "Finished", "Abandoned", "Reference"],
                    "description": "Filter by reading status (optional)"
                }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let status = params.get("status").and_then(|s| s.as_str()).and_then(|s| {
            match s {
                "ToRead" => Some(ReadStatus::ToRead),
                "Reading" => Some(ReadStatus::Reading),
                "Finished" => Some(ReadStatus::Finished),
                "Abandoned" => Some(ReadStatus::Abandoned),
                "Reference" => Some(ReadStatus::Reference),
                _ => None,
            }
        });
        let options = ListBooksOptions { status, ..Default::default() };
        match self.0.list_books(options).await {
            Ok(books) => {
                let list: Vec<Value> = books
                    .iter()
                    .take(LIST_LIMIT)
                    .map(|b| {
                        json!({
                            "id": b.id,
                            "title": b.title,
                            "author": b.author,
                            "status": format!("{:?}", b.read_status),
                            "progress": b.progress.as_ref().map(|p| p.progress_percent),
                            "format": format!("{:?}", b.format),
                            "tags": b.tags
                        })
                    })
                    .collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetBookTool
// ============================================================================

pub struct GetBookTool(pub Arc<BookSvc>);

impl GetBookTool {
    pub fn new(svc: Arc<BookSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetBookTool {
    fn name(&self) -> &str {
        "get_book"
    }
    fn label(&self) -> &str {
        "Get Book"
    }
    fn description(&self) -> &str {
        "Get full details of a single book by its UUID."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["id"],
            "properties": {
                "id": { "type": "string", "description": "Book UUID" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let id_str = match params.get("id").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: id"),
        };
        let id = match Uuid::parse_str(&id_str) {
            Ok(u) => u,
            Err(_) => return err(format!("Invalid UUID: {id_str}")),
        };
        match self.0.get_book(id).await {
            Ok(Some(b)) => ok(json!({
                "id": b.id,
                "title": b.title,
                "author": b.author,
                "isbn": b.isbn,
                "format": format!("{:?}", b.format),
                "status": format!("{:?}", b.read_status),
                "progress": b.progress.as_ref().map(|p| p.progress_percent),
                "tags": b.tags,
                "collections": b.collections,
                "added_date": b.added_date,
                "started_date": b.started_date,
                "finished_date": b.finished_date,
                "rating": b.metadata.rating,
                "description": b.metadata.description,
            })),
            Ok(None) => err("Book not found"),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// SearchBooksTool
// ============================================================================

pub struct SearchBooksTool(pub Arc<BookSvc>);

impl SearchBooksTool {
    pub fn new(svc: Arc<BookSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for SearchBooksTool {
    fn name(&self) -> &str {
        "search_books"
    }
    fn label(&self) -> &str {
        "Search Books"
    }
    fn description(&self) -> &str {
        "Full-text search across book titles and authors."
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
        match self.0.search_books(&query).await {
            Ok(books) => {
                let list: Vec<Value> = books
                    .iter()
                    .take(LIST_LIMIT)
                    .map(|b| json!({
                        "id": b.id,
                        "title": b.title,
                        "author": b.author,
                        "status": format!("{:?}", b.read_status),
                        "format": format!("{:?}", b.format),
                        "tags": b.tags
                    }))
                    .collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetLibraryStatsTool
// ============================================================================

pub struct GetLibraryStatsTool(pub Arc<BookSvc>);

impl GetLibraryStatsTool {
    pub fn new(svc: Arc<BookSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetLibraryStatsTool {
    fn name(&self) -> &str {
        "get_library_stats"
    }
    fn label(&self) -> &str {
        "Library Stats"
    }
    fn description(&self) -> &str {
        "Get aggregate stats about the library: total books, counts by status."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.get_library_stats().await {
            Ok(stats) => ok(json!({
                "total": stats.total_books,
                "to_read": stats.books_to_read,
                "reading": stats.books_reading,
                "finished": stats.books_finished,
                "abandoned": stats.books_abandoned,
            })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// UpdateBookStatusTool
// ============================================================================

pub struct UpdateBookStatusTool(pub Arc<BookSvc>);

impl UpdateBookStatusTool {
    pub fn new(svc: Arc<BookSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for UpdateBookStatusTool {
    fn name(&self) -> &str {
        "update_book_status"
    }
    fn label(&self) -> &str {
        "Update Book Status"
    }
    fn description(&self) -> &str {
        "Change a book's reading status. Valid values: ToRead, Reading, Finished, Abandoned, Reference."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["id", "status"],
            "properties": {
                "id": { "type": "string", "description": "Book UUID" },
                "status": {
                    "type": "string",
                    "enum": ["ToRead", "Reading", "Finished", "Abandoned", "Reference"]
                }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let id_str = match params.get("id").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: id"),
        };
        let id = match Uuid::parse_str(&id_str) {
            Ok(u) => u,
            Err(_) => return err(format!("Invalid UUID: {id_str}")),
        };
        let status = match params.get("status").and_then(|v| v.as_str()) {
            Some("ToRead") => ReadStatus::ToRead,
            Some("Reading") => ReadStatus::Reading,
            Some("Finished") => ReadStatus::Finished,
            Some("Abandoned") => ReadStatus::Abandoned,
            Some("Reference") => ReadStatus::Reference,
            Some(s) => return err(format!("Invalid status: {s}")),
            None => return err("Missing required parameter: status"),
        };
        match self.0.update_status(id, status).await {
            Ok(()) => ok(json!({ "ok": true })),
            Err(e) => err(e),
        }
    }
}
