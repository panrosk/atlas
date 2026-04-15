use std::path::{Path, PathBuf};

use anyhow::Result;
use async_trait::async_trait;
use serde_json::{json, Value};
use yoagent::types::{AgentTool, ToolContext, ToolError, ToolResult};

const FS_LIST_LIMIT: usize = 200;
const READ_DEFAULT_LIMIT: usize = 500;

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

fn expand_tilde(path: &str) -> PathBuf {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(&path[2..]);
        }
    }
    PathBuf::from(path)
}

// ============================================================================
// LsTool
// ============================================================================

pub struct LsTool;

#[async_trait]
impl AgentTool for LsTool {
    fn name(&self) -> &str {
        "ls"
    }
    fn label(&self) -> &str {
        "List Directory"
    }
    fn description(&self) -> &str {
        "List the contents of a directory. Returns file names, sizes, type (file/dir), and last-modified timestamps. Results capped at 200 entries."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path"],
            "properties": {
                "path": { "type": "string", "description": "Directory path to list (supports ~/ expansion)" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let path_str = match params.get("path").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: path"),
        };
        let path = expand_tilde(&path_str);

        if !path.exists() {
            return err("path does not exist");
        }
        if !path.is_dir() {
            return err("path is not a directory");
        }

        let entries = match std::fs::read_dir(&path) {
            Ok(e) => e,
            Err(e) => return err(format!("Failed to read directory: {e}")),
        };

        let mut items = Vec::new();
        let mut truncated = false;

        for entry in entries {
            if items.len() >= FS_LIST_LIMIT {
                truncated = true;
                break;
            }
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            let meta = entry.metadata().ok();
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size_bytes = meta.as_ref().map(|m| if m.is_file() { m.len() } else { 0 }).unwrap_or(0);
            let modified = meta
                .as_ref()
                .and_then(|m| m.modified().ok())
                .and_then(|t| {
                    t.duration_since(std::time::UNIX_EPOCH)
                        .ok()
                        .map(|d| d.as_secs())
                })
                .map(|secs| {
                    // Format as ISO 8601 date string
                    let dt = chrono::DateTime::from_timestamp(secs as i64, 0);
                    dt.map(|d| d.format("%Y-%m-%dT%H:%M:%SZ").to_string())
                        .unwrap_or_else(|| secs.to_string())
                });

            items.push(json!({
                "name": name,
                "is_dir": is_dir,
                "size_bytes": size_bytes,
                "modified": modified,
            }));
        }

        ok(json!({
            "path": path.to_string_lossy(),
            "entries": items,
            "truncated": truncated,
        }))
    }
}

// ============================================================================
// ReadFileTool
// ============================================================================

pub struct ReadFileTool;

#[async_trait]
impl AgentTool for ReadFileTool {
    fn name(&self) -> &str {
        "read_file"
    }
    fn label(&self) -> &str {
        "Read File"
    }
    fn description(&self) -> &str {
        "Read the text contents of a file. Supports optional offset (start line, 0-indexed) and limit (max lines, default 500). Returns content with total_lines and returned_lines metadata."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path"],
            "properties": {
                "path": { "type": "string", "description": "File path to read (supports ~/ expansion)" },
                "offset": { "type": "integer", "description": "Start line (0-indexed, default 0)" },
                "limit": { "type": "integer", "description": "Maximum lines to return (default 500)" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let path_str = match params.get("path").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: path"),
        };
        let path = expand_tilde(&path_str);
        let offset = params.get("offset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let limit = params.get("limit").and_then(|v| v.as_u64()).unwrap_or(READ_DEFAULT_LIMIT as u64) as usize;

        if !path.exists() {
            return err("file does not exist");
        }
        if path.is_dir() {
            return err("path is a directory, not a file");
        }

        let raw = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => return err(format!("Failed to read file: {e}")),
        };

        // Reject likely binary files
        if raw.contains(&0u8) {
            return err("file appears to be binary, only text files are supported");
        }

        let text = String::from_utf8_lossy(&raw);
        let all_lines: Vec<&str> = text.lines().collect();
        let total_lines = all_lines.len();

        let slice: Vec<&str> = all_lines.iter().skip(offset).take(limit).copied().collect();
        let returned_lines = slice.len();
        let content = slice.join("\n");

        ok(json!({
            "content": content,
            "total_lines": total_lines,
            "returned_lines": returned_lines,
            "offset": offset,
        }))
    }
}

// ============================================================================
// FindFilesTool
// ============================================================================

pub struct FindFilesTool;

fn matches_glob(name: &str, pattern: &str) -> bool {
    // Simple glob: supports * wildcard and literal matching
    // e.g. "*.epub", "book*.pdf", "readme.md"
    if pattern == "*" {
        return true;
    }
    if !pattern.contains('*') {
        return name.eq_ignore_ascii_case(pattern);
    }
    let parts: Vec<&str> = pattern.splitn(2, '*').collect();
    match parts.as_slice() {
        [prefix, suffix] => {
            let name_lower = name.to_ascii_lowercase();
            let prefix_lower = prefix.to_ascii_lowercase();
            let suffix_lower = suffix.to_ascii_lowercase();
            name_lower.starts_with(&prefix_lower) && name_lower.ends_with(&suffix_lower)
        }
        _ => name.eq_ignore_ascii_case(pattern),
    }
}

#[async_trait]
impl AgentTool for FindFilesTool {
    fn name(&self) -> &str {
        "find_files"
    }
    fn label(&self) -> &str {
        "Find Files"
    }
    fn description(&self) -> &str {
        "Recursively search a directory for files matching a glob pattern (e.g. *.epub, *.pdf, *.md). Returns file paths and sizes. Results capped at 200 entries."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path", "pattern"],
            "properties": {
                "path": { "type": "string", "description": "Base directory to search (supports ~/ expansion)" },
                "pattern": { "type": "string", "description": "Glob pattern to match filenames, e.g. *.epub" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let path_str = match params.get("path").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: path"),
        };
        let pattern = match params.get("pattern").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: pattern"),
        };
        let base = expand_tilde(&path_str);

        if !base.exists() {
            return err("path does not exist");
        }

        let mut results = Vec::new();
        let mut truncated = false;

        if let Ok(entries) = walkdir_collect(&base, &pattern, FS_LIST_LIMIT + 1) {
            for (path, size) in entries {
                if results.len() >= FS_LIST_LIMIT {
                    truncated = true;
                    break;
                }
                results.push(json!({
                    "path": path.to_string_lossy(),
                    "size_bytes": size,
                }));
            }
        }

        ok(json!({
            "matches": results,
            "truncated": truncated,
        }))
    }
}

fn walkdir_collect(base: &Path, pattern: &str, max: usize) -> Result<Vec<(PathBuf, u64)>> {
    let mut results = Vec::new();
    collect_recursive(base, pattern, &mut results, max)?;
    Ok(results)
}

fn collect_recursive(dir: &Path, pattern: &str, results: &mut Vec<(PathBuf, u64)>, max: usize) -> Result<()> {
    if results.len() >= max {
        return Ok(());
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry in entries {
        if results.len() >= max {
            break;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.is_dir() {
            collect_recursive(&path, pattern, results, max)?;
        } else if meta.is_file() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if matches_glob(&name_str, pattern) {
                results.push((path, meta.len()));
            }
        }
    }
    Ok(())
}

// ============================================================================
// StatTool
// ============================================================================

pub struct StatTool;

#[async_trait]
impl AgentTool for StatTool {
    fn name(&self) -> &str {
        "stat"
    }
    fn label(&self) -> &str {
        "File Stat"
    }
    fn description(&self) -> &str {
        "Get metadata for a path: whether it exists, is a file or directory, size in bytes, and last-modified timestamp."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["path"],
            "properties": {
                "path": { "type": "string", "description": "Path to inspect (supports ~/ expansion)" }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let path_str = match params.get("path").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: path"),
        };
        let path = expand_tilde(&path_str);

        if !path.exists() {
            return ok(json!({ "exists": false }));
        }

        let meta = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(e) => return err(format!("Failed to stat path: {e}")),
        };

        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| {
                chrono::DateTime::from_timestamp(d.as_secs() as i64, 0)
                    .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
                    .unwrap_or_default()
            });

        ok(json!({
            "exists": true,
            "is_file": meta.is_file(),
            "is_dir": meta.is_dir(),
            "size_bytes": if meta.is_file() { meta.len() } else { 0 },
            "modified": modified,
        }))
    }
}

// ============================================================================
// CopyFileTool
// ============================================================================

pub struct CopyFileTool {
    books_dir: PathBuf,
}

impl CopyFileTool {
    pub fn new(books_dir: PathBuf) -> Self {
        Self { books_dir }
    }
}

#[async_trait]
impl AgentTool for CopyFileTool {
    fn name(&self) -> &str {
        "copy_file"
    }
    fn label(&self) -> &str {
        "Copy File to Library"
    }
    fn description(&self) -> &str {
        "Copy a file into the atlas books directory. The destination is always the configured books folder — only the source path is required. On success, the BookWatcher will automatically import the file into the library."
    }
    fn parameters_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["source"],
            "properties": {
                "source": { "type": "string", "description": "Source file path to copy (supports ~/ expansion)" },
                "filename": { "type": "string", "description": "Optional destination filename. Defaults to the source filename." }
            }
        })
    }
    async fn execute(&self, params: Value, _ctx: ToolContext) -> Result<ToolResult, ToolError> {
        let source_str = match params.get("source").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => return err("Missing required parameter: source"),
        };
        let source = expand_tilde(&source_str);

        if !source.exists() {
            return err("source file does not exist");
        }
        if !source.is_file() {
            return err("source path is not a file");
        }

        let dest_filename = params
            .get("filename")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                source
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "file".to_string())
            });

        // Ensure books_dir exists
        if let Err(e) = std::fs::create_dir_all(&self.books_dir) {
            return err(format!("Failed to create books directory: {e}"));
        }

        let dest = self.books_dir.join(&dest_filename);

        // Validate destination is inside books_dir (prevent path traversal)
        let canonical_books = match self.books_dir.canonicalize() {
            Ok(p) => p,
            Err(e) => return err(format!("Failed to resolve books directory: {e}")),
        };
        // For dest we check parent since dest itself may not exist yet
        let dest_parent = match dest.parent().map(|p| p.canonicalize()) {
            Some(Ok(p)) => p,
            _ => canonical_books.clone(),
        };
        if !dest_parent.starts_with(&canonical_books) {
            return err("destination must be inside the atlas books directory");
        }

        if dest.exists() {
            return err(format!("file already exists at destination: {}", dest.display()));
        }

        match std::fs::copy(&source, &dest) {
            Ok(_) => ok(json!({
                "ok": true,
                "destination": dest.to_string_lossy(),
            })),
            Err(e) => err(format!("Failed to copy file: {e}")),
        }
    }
}
