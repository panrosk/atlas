use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use books::converters::epub::convert_epub_to_book_content;
use books::converters::pdf::convert_pdf_to_book_content;
use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use yoagent::types::{AgentTool, ToolContext, ToolError, ToolResult};

// ============================================================================
// ReadingSessionState — shared across CLI and tools
// ============================================================================

pub struct ReadingSessionState {
    pub md_path: PathBuf,
    pub title: String,
    pub content: String,
}

pub type SharedReadingSession = Arc<Mutex<Option<ReadingSessionState>>>;

pub fn new_shared_session() -> SharedReadingSession {
    Arc::new(Mutex::new(None))
}

// ============================================================================
// Helpers
// ============================================================================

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

fn slug_title(title: &str) -> String {
    let slug: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() { "book".to_string() } else { slug }
}

fn atlas_library_path(slug: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".atlas").join("library").join(format!("{}.md", slug))
}

// ============================================================================
// Build reading context for system prompt injection
// ============================================================================

pub fn build_reading_context(state: &ReadingSessionState) -> String {
    format!(
        "\n\n---\n[Reading Session Active]\nBook: {}\nContent length: {} characters\n---",
        state.title,
        state.content.len(),
    )
}

// ============================================================================
// OpenReadingSessionTool
// ============================================================================

pub struct OpenReadingSessionTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for OpenReadingSessionTool {
    fn name(&self) -> &str { "open_reading_session" }
    fn label(&self) -> &str { "Open Book" }
    fn description(&self) -> &str {
        "Open a book for reading. Accepts .md files directly, or .epub/.pdf files which are \
         automatically converted to markdown and saved to ~/.atlas/library/<title>.md."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path"],
            "properties": {
                "path": { "type": "string", "description": "Absolute path to the book file" }
            }
        })
    }

    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let path_str = match params.get("path").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: path"),
        };
        let input_path = PathBuf::from(&path_str);
        if !input_path.exists() {
            return err(format!("File not found: {}", path_str));
        }

        let (md_path, title, content) = match input_path.extension().and_then(|e| e.to_str()) {
            Some("epub") => {
                let book_content = match convert_epub_to_book_content(&input_path) {
                    Ok(c) => c,
                    Err(e) => return err(format!("EPUB conversion failed: {}", e)),
                };
                let title = book_content.title.clone();
                let dest = atlas_library_path(&slug_title(&title));
                if let Err(e) = std::fs::create_dir_all(dest.parent().unwrap()) {
                    return err(format!("Failed to create library dir: {}", e));
                }
                let md = book_content.to_markdown();
                if let Err(e) = std::fs::write(&dest, md.as_bytes()) {
                    return err(format!("Failed to write markdown: {}", e));
                }
                (dest, title, md)
            }
            Some("pdf") => {
                let book_content = match convert_pdf_to_book_content(&input_path) {
                    Ok(c) => c,
                    Err(e) => return err(format!("PDF conversion failed: {}", e)),
                };
                let title = book_content.title.clone();
                let dest = atlas_library_path(&slug_title(&title));
                if let Err(e) = std::fs::create_dir_all(dest.parent().unwrap()) {
                    return err(format!("Failed to create library dir: {}", e));
                }
                let md = book_content.to_markdown();
                if let Err(e) = std::fs::write(&dest, md.as_bytes()) {
                    return err(format!("Failed to write markdown: {}", e));
                }
                (dest, title, md)
            }
            _ => {
                let content = match std::fs::read_to_string(&input_path) {
                    Ok(s) => s,
                    Err(e) => return err(format!("Failed to read file: {}", e)),
                };
                let title = content
                    .lines()
                    .find(|l| l.starts_with("# "))
                    .map(|l| l.trim_start_matches("# ").to_string())
                    .unwrap_or_else(|| {
                        input_path.file_stem().and_then(|s| s.to_str()).unwrap_or("Unknown").to_string()
                    });
                (input_path, title, content)
            }
        };

        let word_count = content.split_whitespace().count();
        let title_clone = title.clone();

        *self.0.lock().unwrap() = Some(ReadingSessionState { md_path, title, content });

        ok(json!({
            "ok": true,
            "title": title_clone,
            "word_count": word_count,
        }))
    }
}

// ============================================================================
// CloseReadingSessionTool
// ============================================================================

pub struct CloseReadingSessionTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for CloseReadingSessionTool {
    fn name(&self) -> &str { "close_reading_session" }
    fn label(&self) -> &str { "Close Book" }
    fn description(&self) -> &str { "Close the currently open book." }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let mut guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let title = state.title.clone();
                *guard = None;
                ok(json!({ "ok": true, "closed": title }))
            }
        }
    }
}

// ============================================================================
// GetCurrentChapterTool — returns the full content (no chapter splits)
// ============================================================================

pub struct GetCurrentChapterTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetCurrentChapterTool {
    fn name(&self) -> &str { "get_current_chapter" }
    fn label(&self) -> &str { "Get Content" }
    fn description(&self) -> &str {
        "Fetch the full markdown text of the open book."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => ok(json!({
                "title": state.title,
                "content": state.content,
            })),
        }
    }
}

// ============================================================================
// GetChapterTool — stub (no chapter splits in markdown format)
// ============================================================================

pub struct GetChapterTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetChapterTool {
    fn name(&self) -> &str { "get_chapter" }
    fn label(&self) -> &str { "Get Chapter" }
    fn description(&self) -> &str {
        "Fetch the full markdown text of the open book (chapter splits not supported in markdown format)."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "index": { "type": "integer", "description": "Ignored — use get_current_chapter instead" }
            }
        })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => ok(json!({
                "title": state.title,
                "content": state.content,
            })),
        }
    }
}

// ============================================================================
// GetTocTool — stub
// ============================================================================

pub struct GetTocTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetTocTool {
    fn name(&self) -> &str { "get_toc" }
    fn label(&self) -> &str { "Table of Contents" }
    fn description(&self) -> &str { "Get headings from the open book as a table of contents." }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let headings: Vec<Value> = state.content
                    .lines()
                    .enumerate()
                    .filter(|(_, l)| l.starts_with('#'))
                    .map(|(i, l)| json!({ "line": i, "heading": l.trim_start_matches('#').trim() }))
                    .collect();
                ok(json!(headings))
            }
        }
    }
}

// ============================================================================
// GetAnnotationsTool / AddHighlightTool / AddNoteTool — stubs
// ============================================================================

pub struct GetAnnotationsTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetAnnotationsTool {
    fn name(&self) -> &str { "get_annotations" }
    fn label(&self) -> &str { "Get Annotations" }
    fn description(&self) -> &str { "Annotations are not yet implemented in this version." }
    fn parameters_schema(&self) -> Value { json!({ "type": "object", "properties": {} }) }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        err("Annotations not yet implemented")
    }
}

pub struct AddHighlightTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for AddHighlightTool {
    fn name(&self) -> &str { "add_highlight" }
    fn label(&self) -> &str { "Add Highlight" }
    fn description(&self) -> &str { "Highlights are not yet implemented in this version." }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["text"],
            "properties": {
                "text": { "type": "string" }
            }
        })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        err("Highlights not yet implemented")
    }
}

pub struct AddNoteTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for AddNoteTool {
    fn name(&self) -> &str { "add_note" }
    fn label(&self) -> &str { "Add Note" }
    fn description(&self) -> &str { "Notes are not yet implemented in this version." }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["text", "body"],
            "properties": {
                "text": { "type": "string" },
                "body": { "type": "string" }
            }
        })
    }
    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        err("Notes not yet implemented")
    }
}
