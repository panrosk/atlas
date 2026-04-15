use std::sync::Arc;

use async_trait::async_trait;
use books::domain::book::BookId;
use books::domain::collection::CollectionId;
use books::services::collection::CreateCollectionInput;
use books::{CollectionService, CollectionSqlite};
use serde_json::{json, Value};
use uuid::Uuid;
use yoagent::types::{AgentTool, Content, ToolContext, ToolError, ToolResult};

type CollSvc = CollectionService<CollectionSqlite>;

fn ok(value: Value) -> Result<ToolResult, ToolError> {
    Ok(ToolResult {
        content: vec![Content::Text { text: value.to_string() }],
        details: Value::Null,
    })
}

fn err(msg: impl std::fmt::Display) -> Result<ToolResult, ToolError> {
    ok(json!({ "error": msg.to_string() }))
}

fn parse_uuid(val: &Value, field: &str) -> Result<Uuid, Result<ToolResult, ToolError>> {
    val.get(field)
        .and_then(|v| v.as_str())
        .ok_or_else(|| err(format!("Missing required parameter: {field}")))
        .and_then(|s| {
            Uuid::parse_str(s).map_err(|_| err(format!("Invalid UUID for {field}: {s}")))
        })
}

// ============================================================================
// ListCollectionsTool
// ============================================================================

pub struct ListCollectionsTool(pub Arc<CollSvc>);

impl ListCollectionsTool {
    pub fn new(svc: Arc<CollSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for ListCollectionsTool {
    fn name(&self) -> &str { "list_collections" }
    fn label(&self) -> &str { "List Collections" }
    fn description(&self) -> &str {
        "List all collections in the library."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        match self.0.list_all_collections().await {
            Ok(cols) => {
                let list: Vec<Value> = cols.iter().map(|c| json!({
                    "id": c.id,
                    "name": c.name,
                    "description": c.description,
                    "parent_id": c.parent_id,
                    "sort_order": c.sort_order,
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetCollectionTool
// ============================================================================

pub struct GetCollectionTool(pub Arc<CollSvc>);

impl GetCollectionTool {
    pub fn new(svc: Arc<CollSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetCollectionTool {
    fn name(&self) -> &str { "get_collection" }
    fn label(&self) -> &str { "Get Collection" }
    fn description(&self) -> &str {
        "Get a single collection by its UUID."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["id"],
            "properties": {
                "id": { "type": "string", "description": "Collection UUID" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let id: CollectionId = match parse_uuid(&params, "id") {
            Ok(u) => u,
            Err(e) => return e,
        };
        match self.0.get_collection(id).await {
            Ok(Some(c)) => ok(json!({
                "id": c.id,
                "name": c.name,
                "description": c.description,
                "parent_id": c.parent_id,
                "sort_order": c.sort_order,
                "color": c.color,
                "icon": c.icon,
            })),
            Ok(None) => err("Collection not found"),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// CreateCollectionTool
// ============================================================================

pub struct CreateCollectionTool(pub Arc<CollSvc>);

impl CreateCollectionTool {
    pub fn new(svc: Arc<CollSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for CreateCollectionTool {
    fn name(&self) -> &str { "create_collection" }
    fn label(&self) -> &str { "Create Collection" }
    fn description(&self) -> &str {
        "Create a new collection. Optionally nest it under a parent collection."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["name"],
            "properties": {
                "name": { "type": "string", "description": "Collection name" },
                "description": { "type": "string", "description": "Optional description" },
                "parent_id": { "type": "string", "description": "Optional parent collection UUID" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let name = match params.get("name").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: name"),
        };
        let description = params.get("description").and_then(|v| v.as_str()).map(|s| s.to_string());
        let parent_id = params.get("parent_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok());

        let input = CreateCollectionInput {
            name,
            description,
            parent_id,
            color: None,
            icon: None,
        };
        match self.0.create_collection(input).await {
            Ok(c) => ok(json!({
                "id": c.id,
                "name": c.name,
                "description": c.description,
                "parent_id": c.parent_id,
            })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// AddBookToCollectionTool
// ============================================================================

pub struct AddBookToCollectionTool(pub Arc<CollSvc>);

impl AddBookToCollectionTool {
    pub fn new(svc: Arc<CollSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for AddBookToCollectionTool {
    fn name(&self) -> &str { "add_book_to_collection" }
    fn label(&self) -> &str { "Add Book to Collection" }
    fn description(&self) -> &str {
        "Add a book to an existing collection."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["collection_id", "book_id"],
            "properties": {
                "collection_id": { "type": "string", "description": "Collection UUID" },
                "book_id": { "type": "string", "description": "Book UUID" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let collection_id: CollectionId = match parse_uuid(&params, "collection_id") {
            Ok(u) => u,
            Err(e) => return e,
        };
        let book_id: BookId = match parse_uuid(&params, "book_id") {
            Ok(u) => u,
            Err(e) => return e,
        };
        match self.0.add_book_to_collection(collection_id, book_id).await {
            Ok(()) => ok(json!({ "ok": true })),
            Err(e) => err(e),
        }
    }
}

// ============================================================================
// GetBookCollectionsTool
// ============================================================================

pub struct GetBookCollectionsTool(pub Arc<CollSvc>);

impl GetBookCollectionsTool {
    pub fn new(svc: Arc<CollSvc>) -> Self {
        Self(svc)
    }
}

#[async_trait]
impl AgentTool for GetBookCollectionsTool {
    fn name(&self) -> &str { "get_book_collections" }
    fn label(&self) -> &str { "Get Book's Collections" }
    fn description(&self) -> &str {
        "List all collections that a given book belongs to."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["book_id"],
            "properties": {
                "book_id": { "type": "string", "description": "Book UUID" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let book_id: BookId = match parse_uuid(&params, "book_id") {
            Ok(u) => u,
            Err(e) => return e,
        };
        match self.0.get_book_collections(book_id).await {
            Ok(cols) => {
                let list: Vec<Value> = cols.iter().map(|c| json!({
                    "id": c.id,
                    "name": c.name,
                    "description": c.description,
                    "parent_id": c.parent_id,
                })).collect();
                ok(json!(list))
            }
            Err(e) => err(e),
        }
    }
}
