use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use abf::annotations::{Highlight, Note};
use abf::container::create_abf_from_content;
use abf::conversations::{
    append_conversation_turn, create_conversation, list_conversations, read_conversation,
    ConversationHeader, ConversationTurn,
};
use abf::manifest::BookInfo;
use abf::{open_abf_unchecked, AbfHandle, AbfReader};
use books::converters::epub::convert_epub_to_abf_content;
use books::converters::pdf::convert_pdf_to_abf_content;
use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;
use yoagent::types::{AgentTool, ToolContext, ToolError, ToolResult};

// ============================================================================
// ReadingSessionState — shared across CLI and tools
// ============================================================================

pub struct ReadingSessionState {
    pub abf_path: PathBuf,
    pub handle: AbfHandle,
    pub reader: AbfReader,
    pub active_conversation_zip_path: String,
    pub book_info: BookInfo,
    pub chapter_count: usize,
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

/// Slugify a book title for use as a filename.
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

/// Returns `~/.atlas/library/<slug>.abf`.
fn atlas_library_path(slug: &str) -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(home).join(".atlas").join("library").join(format!("{}.abf", slug))
}

// ============================================================================
// Build reading context for system prompt injection
// ============================================================================

pub fn build_reading_context(state: &ReadingSessionState) -> String {
    let info = state.reader.chapter_info();
    format!(
        "\n\n---\n[Reading Session Active]\nBook: {} — {}\nChapter: {} of {} — \"{}\"\nProgress: {:.1}%\n\nNavigation (handled locally, no LLM needed):\n  /next-chapter  /prev-chapter  /goto-chapter <n>  /chapter  /history\n\nNote: Chapter content is NOT in this context. Use get_current_chapter() when you need it.\n---",
        state.book_info.title,
        state.book_info.authors.join(", "),
        info.index + 1,
        info.total,
        info.title,
        state.reader.progress() * 100.0,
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
        "Open a book for reading. Accepts .abf files directly, or .epub/.pdf files which are \
         automatically converted to ABF and saved to ~/.atlas/library/<title>.abf. Creates a new \
         reading session and conversation. After calling this, navigation slash commands \
         (/next-chapter, /prev-chapter, /goto-chapter, /chapter, /history) become available."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path"],
            "properties": {
                "path": { "type": "string", "description": "Absolute path to the .abf file" }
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

        // Convert EPUB/PDF → ABF before opening
        let abf_path = match input_path.extension().and_then(|e| e.to_str()) {
            Some("epub") => {
                let content = match convert_epub_to_abf_content(&input_path) {
                    Ok(c) => c,
                    Err(e) => return err(format!("EPUB conversion failed: {}", e)),
                };
                let title = slug_title(&content.manifest.book.title);
                let dest = atlas_library_path(&title);
                if let Err(e) = std::fs::create_dir_all(dest.parent().unwrap()) {
                    return err(format!("Failed to create library dir: {}", e));
                }
                match create_abf_from_content(content, &dest) {
                    Ok(p) => p,
                    Err(e) => return err(format!("Failed to write ABF: {}", e)),
                }
            }
            Some("pdf") => {
                let content = match convert_pdf_to_abf_content(&input_path) {
                    Ok(c) => c,
                    Err(e) => return err(format!("PDF conversion failed: {}", e)),
                };
                let title = slug_title(&content.manifest.book.title);
                let dest = atlas_library_path(&title);
                if let Err(e) = std::fs::create_dir_all(dest.parent().unwrap()) {
                    return err(format!("Failed to create library dir: {}", e));
                }
                match create_abf_from_content(content, &dest) {
                    Ok(p) => p,
                    Err(e) => return err(format!("Failed to write ABF: {}", e)),
                }
            }
            _ => input_path,
        };

        let handle = match open_abf_unchecked(&abf_path) {
            Ok(h) => h,
            Err(e) => return err(format!("Failed to open ABF: {}", e)),
        };

        let book_info = handle.read_manifest().book.clone();
        let manifest = handle.read_manifest();
        let chapter_count = manifest
            .format_data
            .epub
            .as_ref()
            .map(|e| if e.spine.is_empty() { e.toc.len() } else { e.spine.len() })
            .or_else(|| manifest.format_data.pdf.as_ref().map(|p| p.toc.len()))
            .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.len()))
            .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.len()))
            .unwrap_or(0);

        let reader = match AbfReader::open(handle) {
            Ok(r) => r,
            Err(e) => return err(format!("Failed to open reader: {}", e)),
        };

        let info = reader.chapter_info();
        let conv_id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        let header = ConversationHeader {
            id: conv_id.clone(),
            book_title: Some(book_info.title.clone()),
            author: Some(book_info.authors.join(", ")),
            chapter_count: Some(chapter_count),
            position_at_open: Some(abf::ReadingPosition {
                file: info.file.clone(),
                char_offset: info.char_offset,
                progress: reader.progress(),
            }),
            created_at: now,
            first_user_message: None,
        };

        // Re-open handle for state (reader consumed the first one)
        let handle2 = match open_abf_unchecked(&abf_path) {
            Ok(h) => h,
            Err(e) => return err(format!("Failed to re-open ABF: {}", e)),
        };

        let zip_path = match create_conversation(&abf_path, header) {
            Ok(p) => p,
            Err(e) => return err(format!("Failed to create conversation: {}", e)),
        };

        let state = ReadingSessionState {
            abf_path,
            handle: handle2,
            reader,
            active_conversation_zip_path: zip_path,
            book_info: book_info.clone(),
            chapter_count,
        };

        *self.0.lock().unwrap() = Some(state);

        // Re-read info from state now that it's stored
        let progress = {
            let guard = self.0.lock().unwrap();
            guard.as_ref().map(|s| s.reader.progress()).unwrap_or(0.0)
        };

        ok(json!({
            "ok": true,
            "title": book_info.title,
            "authors": book_info.authors,
            "chapter_count": chapter_count,
            "current_chapter": info.index + 1,
            "current_chapter_title": info.title,
            "progress": format!("{:.1}%", progress * 100.0),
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
    fn description(&self) -> &str {
        "Close the currently open book, saving reading position."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let mut guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                if let Err(e) = state.reader.save() {
                    return err(format!("Failed to save position: {}", e));
                }
                let title = state.book_info.title.clone();
                *guard = None;
                ok(json!({ "ok": true, "closed": title }))
            }
        }
    }
}

// ============================================================================
// GetCurrentChapterTool
// ============================================================================

pub struct GetCurrentChapterTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetCurrentChapterTool {
    fn name(&self) -> &str { "get_current_chapter" }
    fn label(&self) -> &str { "Get Current Chapter" }
    fn description(&self) -> &str {
        "Fetch the full markdown text of the chapter the reader is currently on."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let mut guard = self.0.lock().unwrap();
        match guard.as_mut() {
            None => err("No book is currently open"),
            Some(ref mut state) => {
                let info = state.reader.chapter_info();
                match state.reader.chapter_content() {
                    Ok(content) => ok(json!({
                        "chapter_index": info.index,
                        "chapter_title": info.title,
                        "total_chapters": info.total,
                        "content": content,
                    })),
                    Err(e) => err(format!("Failed to read chapter: {}", e)),
                }
            }
        }
    }
}

// ============================================================================
// GetChapterTool
// ============================================================================

pub struct GetChapterTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetChapterTool {
    fn name(&self) -> &str { "get_chapter" }
    fn label(&self) -> &str { "Get Chapter" }
    fn description(&self) -> &str {
        "Fetch the full markdown text of a specific chapter by index (0-based)."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["index"],
            "properties": {
                "index": { "type": "integer", "description": "Chapter index (0-based)" }
            }
        })
    }

    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let index = match params.get("index").and_then(|v| v.as_u64()) {
            Some(i) => i as usize,
            None => return err("Missing required parameter: index"),
        };

        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let manifest = state.handle.read_manifest();
                let chapters = get_chapter_list(manifest);
                if index >= chapters.len() {
                    return err(format!(
                        "Chapter {} does not exist — book has {} chapters",
                        index,
                        chapters.len()
                    ));
                }
                let (title, file) = &chapters[index];
                match state.handle.read_chapter(file) {
                    Ok(content) => ok(json!({
                        "chapter_index": index,
                        "chapter_title": title,
                        "total_chapters": chapters.len(),
                        "content": content,
                    })),
                    Err(e) => err(format!("Failed to read chapter: {}", e)),
                }
            }
        }
    }
}

// ============================================================================
// GetTocTool
// ============================================================================

pub struct GetTocTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetTocTool {
    fn name(&self) -> &str { "get_toc" }
    fn label(&self) -> &str { "Table of Contents" }
    fn description(&self) -> &str {
        "Get the table of contents for the open book. Marks the current chapter."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let current = state.reader.chapter_info().index;
                let manifest = state.handle.read_manifest();
                let chapters = get_chapter_list(manifest);
                let toc: Vec<Value> = chapters
                    .iter()
                    .enumerate()
                    .map(|(i, (title, _))| json!({
                        "index": i,
                        "title": title,
                        "current": i == current,
                    }))
                    .collect();
                ok(json!(toc))
            }
        }
    }
}

// ============================================================================
// GetAnnotationsTool
// ============================================================================

pub struct GetAnnotationsTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for GetAnnotationsTool {
    fn name(&self) -> &str { "get_annotations" }
    fn label(&self) -> &str { "Get Annotations" }
    fn description(&self) -> &str {
        "Get all highlights and notes from the open book."
    }
    fn parameters_schema(&self) -> Value {
        json!({ "type": "object", "properties": {} })
    }

    async fn execute(&self, _params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                match state.handle.read_annotations() {
                    Ok(store) => ok(json!({
                        "highlights": store.highlights.iter().map(|h| json!({
                            "id": h.id,
                            "text": h.text,
                            "file": h.file,
                            "created_at": h.created_at,
                        })).collect::<Vec<_>>(),
                        "notes": store.notes.iter().map(|n| json!({
                            "id": n.id,
                            "text": n.text,
                            "body": n.body,
                            "file": n.file,
                            "created_at": n.created_at,
                        })).collect::<Vec<_>>(),
                    })),
                    Err(e) => err(format!("Failed to read annotations: {}", e)),
                }
            }
        }
    }
}

// ============================================================================
// AddHighlightTool
// ============================================================================

pub struct AddHighlightTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for AddHighlightTool {
    fn name(&self) -> &str { "add_highlight" }
    fn label(&self) -> &str { "Add Highlight" }
    fn description(&self) -> &str {
        "Add a highlight to the current chapter. Provide the text to highlight."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["text"],
            "properties": {
                "text": { "type": "string", "description": "The text to highlight" }
            }
        })
    }

    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let text = match params.get("text").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: text"),
        };

        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let info = state.reader.chapter_info();
                let id = Uuid::new_v4().to_string();
                let highlight = Highlight {
                    id: id.clone(),
                    file: info.file.clone(),
                    start: info.char_offset,
                    end: info.char_offset + text.len(),
                    text,
                    created_at: Utc::now().to_rfc3339(),
                };
                match state.handle.add_highlight(highlight) {
                    Ok(()) => ok(json!({ "ok": true, "id": id })),
                    Err(e) => err(format!("Failed to add highlight: {}", e)),
                }
            }
        }
    }
}

// ============================================================================
// AddNoteTool
// ============================================================================

pub struct AddNoteTool(pub SharedReadingSession);

#[async_trait]
impl AgentTool for AddNoteTool {
    fn name(&self) -> &str { "add_note" }
    fn label(&self) -> &str { "Add Note" }
    fn description(&self) -> &str {
        "Add a note to the current chapter. Provide anchor text and note body."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["text", "body"],
            "properties": {
                "text": { "type": "string", "description": "Anchor text (the passage being noted)" },
                "body": { "type": "string", "description": "The note content" }
            }
        })
    }

    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let text = match params.get("text").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: text"),
        };
        let body = match params.get("body").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: body"),
        };

        let guard = self.0.lock().unwrap();
        match guard.as_ref() {
            None => err("No book is currently open"),
            Some(state) => {
                let info = state.reader.chapter_info();
                let id = Uuid::new_v4().to_string();
                let note = Note {
                    id: id.clone(),
                    file: info.file.clone(),
                    start: info.char_offset,
                    end: info.char_offset + text.len(),
                    text,
                    body,
                    created_at: Utc::now().to_rfc3339(),
                };
                match state.handle.add_note(note) {
                    Ok(()) => ok(json!({ "ok": true, "id": id })),
                    Err(e) => err(format!("Failed to add note: {}", e)),
                }
            }
        }
    }
}

// ============================================================================
// Helper: get ordered chapter list from manifest
// ============================================================================

fn get_chapter_list(manifest: &abf::AbfManifest) -> Vec<(String, String)> {
    if let Some(epub) = &manifest.format_data.epub {
        if !epub.spine.is_empty() {
            let toc_titles: std::collections::HashMap<&str, &str> = epub
                .toc
                .iter()
                .map(|e| (e.file.as_str(), e.title.as_str()))
                .collect();
            let mut entries: Vec<_> = epub.spine.iter().collect();
            entries.sort_by_key(|e| e.spine_order);
            return entries
                .iter()
                .map(|e| {
                    let title = toc_titles.get(e.file.as_str()).unwrap_or(&"").to_string();
                    (title, e.file.clone())
                })
                .collect();
        }
        let mut toc: Vec<_> = epub.toc.iter().collect();
        toc.sort_by_key(|e| e.spine_order);
        return toc.iter().map(|e| (e.title.clone(), e.file.clone())).collect();
    }
    let toc = manifest
        .format_data
        .pdf
        .as_ref()
        .map(|p| p.toc.as_slice())
        .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.as_slice()))
        .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.as_slice()))
        .unwrap_or(&[]);
    let mut sorted: Vec<_> = toc.iter().collect();
    sorted.sort_by_key(|e| e.spine_order);
    sorted.iter().map(|e| (e.title.clone(), e.file.clone())).collect()
}

// ============================================================================
// Global conversation store (when no book is open)
// ============================================================================

pub fn append_global_turn(turn: &ConversationTurn) {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let dir = PathBuf::from(home).join(".atlas").join("conversations").join("global");
    let _ = std::fs::create_dir_all(&dir);
    let date = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let path = dir.join(format!("{}.jsonl", date));
    if let Ok(line) = serde_json::to_string(turn) {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap_or_else(|_| std::fs::File::create(&path).unwrap());
        use std::io::Write;
        let _ = writeln!(file, "{}", line);
    }
}

// ============================================================================
// Public re-export of conversation helpers for CLI use
// ============================================================================

pub fn append_turn(session: &ReadingSessionState, turn: ConversationTurn) {
    let _ = append_conversation_turn(
        &session.abf_path,
        &session.active_conversation_zip_path,
        turn,
    );
}

pub fn get_history(session: &ReadingSessionState) -> Result<Vec<abf::ConversationMeta>> {
    list_conversations(&session.abf_path)
}

pub fn get_conversation_turns(
    session: &ReadingSessionState,
    zip_path: &str,
) -> Result<Vec<ConversationTurn>> {
    read_conversation(&session.abf_path, zip_path)
}
