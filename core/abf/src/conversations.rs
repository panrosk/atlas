use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::reading_session::ReadingPosition;

// ============================================================================
// Conversation turn types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ConversationTurn {
    Header(ConversationHeader),
    UserMessage {
        text: String,
    },
    AssistantMessage {
        text: String,
    },
    ReaderBlock {
        chapter_index: usize,
        chapter_title: String,
        progress: f64,
    },
    ContextPush {
        chapter_index: usize,
        chapter_title: String,
        content: String,
    },
}

/// Header stored as first line of a conversation JSONL file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationHeader {
    pub id: String,
    pub book_title: Option<String>,
    pub author: Option<String>,
    pub chapter_count: Option<usize>,
    pub position_at_open: Option<ReadingPosition>,
    pub created_at: String,
    /// First user message — populated after the session ends (used for preview)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_user_message: Option<String>,
}

/// Metadata returned by list_conversations (header only).
#[derive(Debug, Clone)]
pub struct ConversationMeta {
    pub id: String,
    pub book_title: Option<String>,
    pub created_at: String,
    pub position_at_open: Option<ReadingPosition>,
    pub first_user_message: Option<String>,
    /// JSONL filename within the ABF, e.g. "conversations/<uuid>.jsonl"
    pub zip_path: String,
}

// ============================================================================
// List conversations (reads headers only)
// ============================================================================

pub fn list_conversations(abf_path: &Path) -> Result<Vec<ConversationMeta>> {
    let f = std::fs::File::open(abf_path)
        .with_context(|| format!("failed to open ABF: {}", abf_path.display()))?;
    let mut archive = zip::ZipArchive::new(f).context("failed to open ABF as ZIP")?;
    let mut metas = Vec::new();

    let names: Vec<String> = (0..archive.len())
        .filter_map(|i| archive.by_index(i).ok().map(|e| e.name().to_string()))
        .filter(|n| n.starts_with("conversations/") && n.ends_with(".jsonl"))
        .collect();

    for name in names {
        if let Ok(mut entry) = archive.by_name(&name) {
            let mut first_line = String::new();
            let mut reader = BufReader::new(&mut entry);
            if reader.read_line(&mut first_line).is_ok() && !first_line.trim().is_empty() {
                if let Ok(ConversationTurn::Header(header)) =
                    serde_json::from_str::<ConversationTurn>(first_line.trim())
                {
                    metas.push(ConversationMeta {
                        id: header.id,
                        book_title: header.book_title,
                        created_at: header.created_at,
                        position_at_open: header.position_at_open,
                        first_user_message: header.first_user_message,
                        zip_path: name,
                    });
                }
            }
        }
    }

    // Sort newest first
    metas.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(metas)
}

// ============================================================================
// Create a new conversation in the ABF
// ============================================================================

pub fn create_conversation(abf_path: &Path, header: ConversationHeader) -> Result<String> {
    let zip_path = format!("conversations/{}.jsonl", header.id);
    let line = serde_json::to_string(&ConversationTurn::Header(header))? + "\n";

    append_to_zip_entry(abf_path, &zip_path, line.as_bytes())?;
    Ok(zip_path)
}

// ============================================================================
// Append a turn to an existing conversation
// ============================================================================

pub fn append_conversation_turn(
    abf_path: &Path,
    zip_path: &str,
    turn: ConversationTurn,
) -> Result<()> {
    let line = serde_json::to_string(&turn)? + "\n";
    append_to_zip_entry(abf_path, zip_path, line.as_bytes())
}

// ============================================================================
// Read all turns for a conversation
// ============================================================================

pub fn read_conversation(abf_path: &Path, zip_path: &str) -> Result<Vec<ConversationTurn>> {
    let f = std::fs::File::open(abf_path)?;
    let mut archive = zip::ZipArchive::new(f)?;
    let mut entry = archive
        .by_name(zip_path)
        .with_context(|| format!("conversation not found: {}", zip_path))?;
    let mut content = String::new();
    entry.read_to_string(&mut content)?;

    let turns = content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<ConversationTurn>(l).ok())
        .collect();
    Ok(turns)
}

// ============================================================================
// Append bytes to a ZIP entry (create if missing, append if exists)
// ============================================================================

fn append_to_zip_entry(abf_path: &Path, entry_name: &str, new_bytes: &[u8]) -> Result<()> {
    let f = std::fs::File::open(abf_path)?;
    let mut archive = zip::ZipArchive::new(f)?;

    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut found = false;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        if name == entry_name {
            data.extend_from_slice(new_bytes);
            found = true;
        }
        entries.push((name, data));
    }

    if !found {
        entries.push((entry_name.to_string(), new_bytes.to_vec()));
    }

    write_zip(abf_path, &entries)
}

// ============================================================================
// Sync-back from temp JSONL into ABF ZIP (kept for compatibility)
// ============================================================================

pub fn sync_conversation_back(abf_path: &Path, zip_path: &str, temp_file: &Path) -> Result<()> {
    let new_content = std::fs::read(temp_file)
        .with_context(|| format!("failed to read temp file: {}", temp_file.display()))?;

    let f = std::fs::File::open(abf_path)?;
    let mut archive = zip::ZipArchive::new(f)?;
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut found = false;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        if name == zip_path {
            entries.push((name, new_content.clone()));
            found = true;
        } else {
            entries.push((name, data));
        }
    }
    if !found {
        entries.push((zip_path.to_string(), new_content));
    }
    write_zip(abf_path, &entries)
}

// ============================================================================
// Extract conversation to temp dir (kept for compatibility)
// ============================================================================

pub fn extract_conversation(abf_path: &Path, zip_path: &str) -> Result<PathBuf> {
    let temp_dir = conversation_temp_dir(abf_path);
    std::fs::create_dir_all(&temp_dir)?;

    let filename = Path::new(zip_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("conversation.jsonl");
    let dest = temp_dir.join(filename);

    let f = std::fs::File::open(abf_path)?;
    let mut archive = zip::ZipArchive::new(f)?;
    let mut entry = archive
        .by_name(zip_path)
        .with_context(|| format!("conversation not found in ABF: {}", zip_path))?;
    let mut buf = Vec::new();
    entry.read_to_end(&mut buf)?;
    std::fs::write(&dest, &buf)?;

    Ok(dest)
}

pub fn cleanup_conversation_temp(abf_path: &Path) {
    let dir = conversation_temp_dir(abf_path);
    let _ = std::fs::remove_dir_all(dir);
}

fn conversation_temp_dir(abf_path: &Path) -> PathBuf {
    let book_name = abf_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");
    dirs_or_home()
        .join(".atlas")
        .join("temp")
        .join("abf-cache")
        .join(book_name)
}

fn dirs_or_home() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

// ============================================================================
// ZIP write helper
// ============================================================================

fn write_zip(abf_path: &Path, entries: &[(String, Vec<u8>)]) -> Result<()> {
    let tmp_path = abf_path.with_extension("abf.tmp");
    {
        let out = std::fs::File::create(&tmp_path)?;
        let mut zip = zip::ZipWriter::new(out);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            if name.ends_with('/') {
                zip.add_directory(name, options)?;
            } else {
                zip.start_file(name, options)?;
                zip.write_all(data)?;
            }
        }
        zip.finish()?;
    }
    std::fs::rename(&tmp_path, abf_path).context("failed to atomically replace ABF")?;
    Ok(())
}
