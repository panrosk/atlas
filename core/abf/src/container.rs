use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use crate::annotations::AnnotationStore;
use crate::manifest::AbfManifest;
use crate::reading_session::ReadingSession;

// ============================================================================
// AbfContent — generic write-path input
// ============================================================================

/// Generic content bundle that any format converter can produce.
/// `container::create_abf_from_content` writes this to a ZIP.
pub struct AbfContent {
    /// Completed manifest (format_data already filled by converter)
    pub manifest: AbfManifest,
    /// `(zip_path, markdown_bytes)` pairs, e.g. ("content/ch-000.md", ...)
    pub chapters: Vec<(String, Vec<u8>)>,
    /// Raw source bytes written to `source/<source_filename>`.
    /// `None` for sources where storing the original is not applicable.
    pub source_bytes: Option<Vec<u8>>,
    /// Additional assets written to their given zip paths (e.g. `source/assets/<name>`)
    pub assets: Vec<(String, Vec<u8>)>,
}

// ============================================================================
// Public API
// ============================================================================

/// Write `content` into a new `.abf` ZIP at `dest`.
/// Returns the path to the created file.
pub fn create_abf_from_content(content: AbfContent, dest: &Path) -> Result<PathBuf> {
    let manifest_bytes =
        serde_json::to_vec_pretty(&content.manifest).context("failed to serialize manifest")?;

    let file = std::fs::File::create(dest)
        .with_context(|| format!("failed to create ABF: {}", dest.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    // source file (optional)
    if let Some(source_bytes) = &content.source_bytes {
        let source_filename = &content.manifest.source.filename;
        zip.start_file(format!("source/{}", source_filename), options)?;
        zip.write_all(source_bytes)?;
    }

    // content chapters
    for (path, bytes) in &content.chapters {
        zip.start_file(path, options)?;
        zip.write_all(bytes)?;
    }

    // extra assets (images, feed XML, etc.)
    for (path, bytes) in &content.assets {
        zip.start_file(path, options)?;
        zip.write_all(bytes)?;
    }

    // manifest
    zip.start_file("manifest.json", options)?;
    zip.write_all(&manifest_bytes)?;

    // scaffolded empty annotations
    zip.start_file("annotations/highlights.json", options)?;
    zip.write_all(b"[]")?;
    zip.start_file("annotations/notes.json", options)?;
    zip.write_all(b"[]")?;

    // default reading session
    let initial_session = ReadingSession::default();
    zip.start_file("reading-sessions/default.json", options)?;
    zip.write_all(&serde_json::to_vec_pretty(&initial_session)?)?;

    // empty conversations directory
    zip.add_directory("conversations/", options)?;

    zip.finish().context("failed to finalize ABF ZIP")?;

    Ok(dest.to_path_buf())
}

/// Compute sha256 hash of bytes in the form "sha256:<hex>"
pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

/// Open an existing ABF file and return an `AbfHandle`.
pub fn open_abf(abf_path: &Path) -> Result<AbfHandle> {
    open_abf_internal(abf_path, true)
}

/// Open an existing ABF file without source hash verification.
///
/// This is useful for development/testing when the source hash may be incorrect.
pub fn open_abf_unchecked(abf_path: &Path) -> Result<AbfHandle> {
    open_abf_internal(abf_path, false)
}

fn open_abf_internal(abf_path: &Path, verify_hash: bool) -> Result<AbfHandle> {
    let file = std::fs::File::open(abf_path)
        .with_context(|| format!("failed to open ABF: {}", abf_path.display()))?;
    let mut archive = zip::ZipArchive::new(file)
        .with_context(|| format!("invalid Zip archive: {}", abf_path.display()))?;

    let manifest: AbfManifest = {
        let mut entry = archive
            .by_name("manifest.json")
            .context("ABF missing manifest.json")?;
        let mut content = String::new();
        entry.read_to_string(&mut content)?;
        serde_json::from_str(&content).context("failed to parse manifest.json")?
    };

    // Verify source hash only when source bytes are stored and verification is enabled
    if verify_hash {
        let source_file = format!("source/{}", manifest.source.filename);
        if let Ok(mut entry) = archive.by_name(&source_file) {
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes)?;
            let hash = sha256_hex(&bytes);
            if hash != manifest.source.hash {
                anyhow::bail!(
                    "source hash mismatch: expected {}, got {}",
                    manifest.source.hash,
                    hash
                );
            }
        }
    }

    Ok(AbfHandle {
        path: abf_path.to_path_buf(),
        manifest,
    })
}

// ============================================================================
// AbfHandle
// ============================================================================

pub struct AbfHandle {
    pub path: PathBuf,
    manifest: AbfManifest,
}

impl AbfHandle {
    pub fn read_manifest(&self) -> &AbfManifest {
        &self.manifest
    }

    pub fn read_chapter(&self, file: &str) -> Result<String> {
        let f = std::fs::File::open(&self.path)
            .with_context(|| format!("failed to open ABF: {}", self.path.display()))?;
        let mut archive = zip::ZipArchive::new(f).context("failed to open ABF as ZIP")?;
        let mut entry = archive
            .by_name(file)
            .with_context(|| format!("chapter not found in ABF: {}", file))?;
        let mut content = String::new();
        entry.read_to_string(&mut content)?;
        Ok(content)
    }

    pub fn read_image(&self, asset_name: &str) -> Result<Vec<u8>> {
        let f = std::fs::File::open(&self.path)
            .with_context(|| format!("failed to open ABF: {}", self.path.display()))?;
        let mut archive = zip::ZipArchive::new(f).context("failed to open ABF as ZIP")?;
        let zip_path = format!("source/assets/{}", asset_name);
        let mut entry = archive
            .by_name(&zip_path)
            .with_context(|| format!("image not found in ABF: {}", zip_path))?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    pub fn read_session(&self) -> Result<ReadingSession> {
        let f = std::fs::File::open(&self.path)?;
        let mut archive = zip::ZipArchive::new(f)?;
        let mut entry = archive.by_name("reading-sessions/default.json")?;
        let mut content = String::new();
        entry.read_to_string(&mut content)?;
        Ok(serde_json::from_str(&content)?)
    }

    pub fn write_session(&self, session: &ReadingSession) -> Result<()> {
        rewrite_zip_entry(&self.path, "reading-sessions/default.json", |_| {
            serde_json::to_vec_pretty(session).map_err(|e| anyhow::anyhow!(e))
        })
    }

    pub fn read_annotations(&self) -> Result<AnnotationStore> {
        let f = std::fs::File::open(&self.path)?;
        let mut archive = zip::ZipArchive::new(f)?;

        let highlights = {
            let mut entry = archive.by_name("annotations/highlights.json")?;
            let mut s = String::new();
            entry.read_to_string(&mut s)?;
            serde_json::from_str(&s)?
        };
        let notes = {
            let mut entry = archive.by_name("annotations/notes.json")?;
            let mut s = String::new();
            entry.read_to_string(&mut s)?;
            serde_json::from_str(&s)?
        };
        Ok(AnnotationStore { highlights, notes })
    }

    pub fn write_annotations(&self, store: &AnnotationStore) -> Result<()> {
        let highlights_bytes = serde_json::to_vec_pretty(&store.highlights)?;
        let notes_bytes = serde_json::to_vec_pretty(&store.notes)?;
        rewrite_zip_entries(
            &self.path,
            &[
                ("annotations/highlights.json", highlights_bytes),
                ("annotations/notes.json", notes_bytes),
            ],
        )
    }

    // ---- Highlight CRUD ----

    pub fn add_highlight(&self, highlight: crate::annotations::Highlight) -> Result<()> {
        let mut store = self.read_annotations()?;
        store.highlights.push(highlight);
        self.write_annotations(&store)
    }

    pub fn delete_highlight(&self, id: &str) -> Result<bool> {
        let mut store = self.read_annotations()?;
        let before = store.highlights.len();
        store.highlights.retain(|h| h.id != id);
        let removed = store.highlights.len() < before;
        if removed {
            self.write_annotations(&store)?;
        }
        Ok(removed)
    }

    // ---- Note CRUD ----

    pub fn add_note(&self, note: crate::annotations::Note) -> Result<()> {
        let mut store = self.read_annotations()?;
        store.notes.push(note);
        self.write_annotations(&store)
    }

    pub fn delete_note(&self, id: &str) -> Result<bool> {
        let mut store = self.read_annotations()?;
        let before = store.notes.len();
        store.notes.retain(|n| n.id != id);
        let removed = store.notes.len() < before;
        if removed {
            self.write_annotations(&store)?;
        }
        Ok(removed)
    }

    pub fn update_note_body(&self, id: &str, new_body: String) -> Result<bool> {
        let mut store = self.read_annotations()?;
        match store.notes.iter_mut().find(|n| n.id == id) {
            Some(note) => {
                note.body = new_body;
                self.write_annotations(&store)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
}

// ============================================================================
// Internal ZIP rewrite helpers
// ============================================================================

fn rewrite_zip_entry(
    abf_path: &Path,
    entry_name: &str,
    new_content: impl FnOnce(&[u8]) -> Result<Vec<u8>>,
) -> Result<()> {
    let mut old_entries: Vec<(String, Vec<u8>)> = read_all_zip_entries(abf_path)?;
    let old_content = old_entries
        .iter()
        .find(|(name, _)| name == entry_name)
        .map(|(_, data)| data.as_slice())
        .unwrap_or(&[]);
    let new_bytes = new_content(old_content)?;
    for entry in &mut old_entries {
        if entry.0 == entry_name {
            entry.1 = new_bytes.clone();
            break;
        }
    }
    write_zip(abf_path, &old_entries)
}

fn rewrite_zip_entries(abf_path: &Path, updates: &[(&str, Vec<u8>)]) -> Result<()> {
    let mut old_entries = read_all_zip_entries(abf_path)?;
    for (name, new_bytes) in updates {
        for entry in &mut old_entries {
            if entry.0 == *name {
                entry.1 = new_bytes.clone();
                break;
            }
        }
    }
    write_zip(abf_path, &old_entries)
}

fn read_all_zip_entries(abf_path: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let f = std::fs::File::open(abf_path)?;
    let mut archive = zip::ZipArchive::new(f)?;
    let mut entries = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let mut data = Vec::new();
        entry.read_to_end(&mut data)?;
        entries.push((name, data));
    }
    Ok(entries)
}

fn write_zip(abf_path: &Path, entries: &[(String, Vec<u8>)]) -> Result<()> {
    let tmp_path = abf_path.with_extension("abf.tmp");
    {
        let f = std::fs::File::create(&tmp_path)?;
        let mut zip = zip::ZipWriter::new(f);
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
