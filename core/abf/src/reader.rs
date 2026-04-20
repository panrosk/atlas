use std::ops::Range;

use anyhow::{Context, Result};
use unicode_width::UnicodeWidthChar;

use crate::container::AbfHandle;
use crate::manifest::TocEntry;
use crate::reading_session::{compute_progress, PageLayout, ReadingPosition, ReadingSession};

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone)]
pub struct ChapterInfo {
    pub index: usize,
    pub total: usize,
    pub title: String,
    pub file: String,
    pub char_offset: usize,
}

#[derive(Debug, Clone)]
pub struct TocEntryWithIndex {
    pub entry: TocEntry,
    pub chapter_index: Option<usize>,
}

struct ChapterEntry {
    title: String,
    file: String,
}

const CONTENT_CACHE_CAPACITY: usize = 10;

/// Stateful reader over an open ABF file.
pub struct AbfReader {
    handle: AbfHandle,
    chapters: Vec<ChapterEntry>,
    file_sizes: Vec<(String, usize)>,
    current_index: usize,
    /// Byte offset within the current chapter. Authoritative for save/restore.
    /// When a page layout is active, `current_position` drives rendering; this
    /// field is reset to 0 on chapter transitions.
    char_offset: usize,
    page_layout: Option<PageLayout>,
    current_position: usize,
    last_viewport: Option<(usize, usize)>,
    /// In-memory cache: chapter index → markdown text. Capped at CONTENT_CACHE_CAPACITY.
    content_cache: std::collections::HashMap<usize, String>,
}

// ============================================================================
// Open and restore
// ============================================================================

impl AbfReader {
    pub fn open(handle: AbfHandle) -> Result<Self> {
        let manifest = handle.read_manifest();

        // For epub with spine data, use the spine (all content files in reading order).
        // For old epub abfs without spine, or other formats, fall back to toc entries.
        let chapters: Vec<ChapterEntry> = if let Some(epub) = &manifest.format_data.epub {
            if !epub.spine.is_empty() {
                // Build a title lookup from the TOC
                let toc_titles: std::collections::HashMap<&str, &str> = epub
                    .toc
                    .iter()
                    .map(|e| (e.file.as_str(), e.title.as_str()))
                    .collect();

                let mut entries: Vec<_> = epub.spine.iter().collect();
                entries.sort_by_key(|e| e.spine_order);
                entries
                    .iter()
                    .map(|e| ChapterEntry {
                        title: toc_titles.get(e.file.as_str()).unwrap_or(&"").to_string(),
                        file: e.file.clone(),
                    })
                    .collect()
            } else {
                // Old abf without spine — fall back to toc
                let mut toc_sorted: Vec<_> = epub.toc.iter().collect();
                toc_sorted.sort_by_key(|e| e.spine_order);
                toc_sorted
                    .iter()
                    .map(|e| ChapterEntry {
                        title: e.title.clone(),
                        file: e.file.clone(),
                    })
                    .collect()
            }
        } else {
            let toc: &[TocEntry] = manifest
                .format_data
                .pdf
                .as_ref()
                .map(|p| p.toc.as_slice())
                .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.as_slice()))
                .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.as_slice()))
                .unwrap_or(&[]);

            let mut toc_sorted: Vec<_> = toc.iter().collect();
            toc_sorted.sort_by_key(|e| e.spine_order);
            toc_sorted
                .iter()
                .map(|e| ChapterEntry {
                    title: e.title.clone(),
                    file: e.file.clone(),
                })
                .collect()
        };

        let file_sizes = read_chapter_sizes(&handle, &chapters)?;

        let (current_index, char_offset) = match handle.read_session() {
            Ok(session) => restore_position(&session, &chapters),
            Err(_) => (0, 0),
        };

        Ok(AbfReader {
            handle,
            chapters,
            file_sizes,
            current_index,
            char_offset,
            page_layout: None,
            current_position: 0,
            last_viewport: None,
            content_cache: std::collections::HashMap::new(),
        })
    }
}

fn restore_position(session: &ReadingSession, chapters: &[ChapterEntry]) -> (usize, usize) {
    if let Some(pos) = &session.position {
        if let Some(i) = chapters.iter().position(|c| c.file == pos.file) {
            return (i, pos.char_offset);
        }
        eprintln!(
            "abf: saved position file '{}' not found; resetting to start",
            pos.file
        );
    }
    (0, 0)
}

fn read_chapter_sizes(
    handle: &AbfHandle,
    chapters: &[ChapterEntry],
) -> Result<Vec<(String, usize)>> {
    let f = std::fs::File::open(&handle.path)
        .with_context(|| format!("failed to open ABF: {}", handle.path.display()))?;
    let mut archive = zip::ZipArchive::new(f).context("failed to open ABF as ZIP")?;

    let mut sizes = Vec::with_capacity(chapters.len());
    for ch in chapters {
        let size = match archive.by_name(&ch.file) {
            Ok(entry) => entry.size() as usize,
            Err(_) => 0,
        };
        sizes.push((ch.file.clone(), size));
    }
    Ok(sizes)
}

// ============================================================================
// Content and metadata access
// ============================================================================

impl AbfReader {
    pub fn chapter_info(&self) -> ChapterInfo {
        let ch = &self.chapters[self.current_index];
        ChapterInfo {
            index: self.current_index,
            total: self.chapters.len(),
            title: ch.title.clone(),
            file: ch.file.clone(),
            char_offset: self.char_offset,
        }
    }

    pub fn chapter_content(&mut self) -> Result<String> {
        let idx = self.current_index;
        if let Some(cached) = self.content_cache.get(&idx) {
            return Ok(cached.clone());
        }
        let file = &self.chapters[idx].file;
        let text = self.handle.read_chapter(file)?;
        evict_cache_if_needed(&mut self.content_cache, idx, CONTENT_CACHE_CAPACITY);
        self.content_cache.insert(idx, text.clone());
        Ok(text)
    }

    pub fn current_page_content(&mut self) -> Result<String> {
        let content = self.chapter_content()?;

        if let Some(layout) = &self.page_layout {
            let (_, local_page) = layout.resolve(self.current_position);
            let line_boundaries =
                line_page_boundaries(&content, layout.page_size, layout.content_width);
            let start = line_boundaries.get(local_page).copied().unwrap_or(0);
            let end = line_boundaries
                .get(local_page + 1)
                .copied()
                .unwrap_or(content.len());
            Ok(content[start..end].to_string())
        } else {
            Ok(content)
        }
    }

    /// Slice the current page out of pre-loaded chapter text.
    /// Use this when you already have the chapter content in memory to avoid re-reading from disk.
    pub fn slice_page(&self, content: &str) -> String {
        if let Some(layout) = &self.page_layout {
            let (_, local_page) = layout.resolve(self.current_position);
            let line_boundaries =
                line_page_boundaries(content, layout.page_size, layout.content_width);
            let start = line_boundaries.get(local_page).copied().unwrap_or(0);
            let end = line_boundaries
                .get(local_page + 1)
                .copied()
                .unwrap_or(content.len());
            content[start..end].to_string()
        } else {
            content.to_string()
        }
    }

    pub fn read_image(&self, asset_name: &str) -> Result<Vec<u8>> {
        self.handle.read_image(asset_name)
    }
}

// ============================================================================
// Viewport and layout
// ============================================================================

impl AbfReader {
    pub fn reset_viewport(&mut self) {
        self.last_viewport = None;
    }

    pub fn set_viewport(&mut self, content_width: usize, content_height: usize) {
        let vp = (content_width, content_height);
        if self.last_viewport == Some(vp) {
            return;
        }
        self.last_viewport = Some(vp);

        let page_size = content_height.max(1);
        let mut layout = PageLayout::new(&self.file_sizes, page_size, content_width);

        for chapter_index in 0..self.chapters.len() {
            if let Ok(content) = self.handle.read_chapter(&self.chapters[chapter_index].file) {
                let boundaries = line_page_boundaries(&content, page_size, content_width);
                let page_count = boundaries.len().max(1);
                layout.cache_chapter(chapter_index, page_count);
                // Text is not retained — chapter_content() caches on demand
            }
        }
        layout.rebuild_offsets();

        let local_page = self.char_offset / layout.page_size;
        let max_local = layout
            .effective_page_count(self.current_index)
            .saturating_sub(1);
        let local_page = local_page.min(max_local);

        self.current_position = layout.global_pos(self.current_index, local_page);
        self.page_layout = Some(layout);
    }
}

// ============================================================================
// Navigation
// ============================================================================

impl AbfReader {
    pub fn next_page(&mut self) -> bool {
        let layout = match &self.page_layout {
            Some(l) => l,
            None => return false,
        };

        if self.current_position + 1 >= layout.total_positions {
            return false;
        }

        let new_pos = self.current_position + 1;
        let (new_chapter, _new_local) = layout.resolve(new_pos);

        if new_chapter != self.current_index {
            self.current_index = new_chapter;
            self.char_offset = 0;
        }

        self.current_position = new_pos;
        true
    }

    pub fn prev_page(&mut self) -> bool {
        if self.current_position == 0 {
            return false;
        }

        let layout = match &self.page_layout {
            Some(l) => l,
            None => return false,
        };

        let new_pos = self.current_position - 1;
        let (new_chapter, _new_local) = layout.resolve(new_pos);

        if new_chapter != self.current_index {
            self.current_index = new_chapter;
            self.char_offset = 0;
        }

        self.current_position = new_pos;
        true
    }

    pub fn goto_page(&mut self, global_pos: usize) {
        let layout = match &self.page_layout {
            Some(l) => l,
            None => return,
        };

        let global_pos = global_pos.min(layout.total_positions.saturating_sub(1));
        let (new_chapter, _new_local) = layout.resolve(global_pos);

        if new_chapter != self.current_index {
            self.char_offset = 0;
        }
        self.current_index = new_chapter;
        self.current_position = global_pos;
    }

    pub fn next_chapter(&mut self) -> Result<bool> {
        if self.current_index + 1 >= self.chapters.len() {
            return Ok(false);
        }
        self.current_index += 1;
        self.char_offset = 0;
        if let Some(layout) = &self.page_layout {
            self.current_position = layout.global_pos(self.current_index, 0);
        }
        Ok(true)
    }

    pub fn prev_chapter(&mut self) -> Result<bool> {
        if self.current_index == 0 {
            return Ok(false);
        }
        self.current_index -= 1;
        self.char_offset = 0;
        if let Some(layout) = &self.page_layout {
            self.current_position = layout.global_pos(self.current_index, 0);
        }
        Ok(true)
    }

    pub fn goto_chapter(&mut self, index: usize) -> Result<()> {
        if index >= self.chapters.len() {
            anyhow::bail!(
                "chapter index {} out of bounds (total: {})",
                index,
                self.chapters.len()
            );
        }
        self.current_index = index;
        self.char_offset = 0;
        if let Some(layout) = &self.page_layout {
            self.current_position = layout.global_pos(index, 0);
        }
        Ok(())
    }

    pub fn toc(&self) -> Vec<TocEntryWithIndex> {
        let manifest = self.handle.read_manifest();

        let toc: &[TocEntry] = manifest
            .format_data
            .epub
            .as_ref()
            .map(|e| e.toc.as_slice())
            .or_else(|| manifest.format_data.pdf.as_ref().map(|p| p.toc.as_slice()))
            .or_else(|| manifest.format_data.rss.as_ref().map(|r| r.toc.as_slice()))
            .or_else(|| manifest.format_data.web.as_ref().map(|w| w.toc.as_slice()))
            .unwrap_or(&[]);

        toc.iter()
            .map(|entry| {
                let chapter_index = self.chapters.iter().position(|c| c.file == entry.file);
                TocEntryWithIndex {
                    entry: entry.clone(),
                    chapter_index,
                }
            })
            .collect()
    }

    pub fn goto_toc_entry(&mut self, entry: &TocEntry) -> Result<()> {
        let index = self
            .chapters
            .iter()
            .position(|c| c.file == entry.file)
            .ok_or_else(|| anyhow::anyhow!("TOC entry file not found: {}", entry.file))?;

        self.goto_chapter(index)
    }
}

// ============================================================================
// Offset and progress
// ============================================================================

impl AbfReader {
    pub fn set_offset(&mut self, char_offset: usize) {
        self.char_offset = char_offset;
    }

    pub fn progress(&self) -> f64 {
        if let Some(layout) = &self.page_layout {
            if layout.total_positions == 0 {
                return 0.0;
            }
            (self.current_position as f64 / layout.total_positions as f64).clamp(0.0, 1.0)
        } else {
            let current_file = &self.chapters[self.current_index].file;
            compute_progress(&self.file_sizes, current_file, self.char_offset)
        }
    }

    pub fn current_position(&self) -> usize {
        self.current_position
    }

    pub fn total_positions(&self) -> usize {
        self.page_layout
            .as_ref()
            .map(|l| l.total_positions)
            .unwrap_or(self.chapters.len())
    }

    pub fn has_next_page(&self) -> bool {
        if let Some(layout) = &self.page_layout {
            self.current_position + 1 < layout.total_positions
        } else {
            self.current_index + 1 < self.chapters.len()
        }
    }

    pub fn has_prev_page(&self) -> bool {
        self.current_position > 0
    }

    pub fn chapter_has_next_page(&self) -> bool {
        if self.page_layout.is_none() {
            return false;
        }

        let range = self.chapter_page_range(self.current_index);
        self.current_position + 1 < range.end
    }

    pub fn chapter_has_prev_page(&self) -> bool {
        if self.page_layout.is_none() {
            return false;
        }

        let range = self.chapter_page_range(self.current_index);
        self.current_position > range.start
    }

    pub fn chapter_start_page(&self, chapter_index: usize) -> usize {
        let layout = match &self.page_layout {
            Some(l) => l,
            None => return 0,
        };

        if chapter_index >= self.chapters.len() {
            return 0;
        }

        layout.global_pos(chapter_index, 0)
    }

    pub fn chapter_end_page(&self, chapter_index: usize) -> usize {
        let layout = match &self.page_layout {
            Some(l) => l,
            None => return 0,
        };

        if chapter_index >= self.chapters.len() {
            return 0;
        }

        let pages = layout.effective_page_count(chapter_index);
        layout.global_pos(chapter_index, 0) + pages
    }

    pub fn chapter_page_range(&self, chapter_index: usize) -> Range<usize> {
        let start = self.chapter_start_page(chapter_index);
        let end = self.chapter_end_page(chapter_index);
        start..end
    }

    pub fn resize(&mut self, content_width: usize, content_height: usize) {
        self.last_viewport = None;
        self.set_viewport(content_width, content_height);
    }
}

// ============================================================================
// Persistence
// ============================================================================

impl AbfReader {
    pub fn save(&self) -> Result<()> {
        let current_file = &self.chapters[self.current_index].file;
        let progress = self.progress();

        let existing_stats = self
            .handle
            .read_session()
            .map(|s| s.stats)
            .unwrap_or_default();

        let session = ReadingSession {
            position: Some(ReadingPosition {
                file: current_file.clone(),
                char_offset: self.char_offset,
                progress,
            }),
            stats: existing_stats,
        };

        self.handle.write_session(&session)
    }
}

// ============================================================================
// Helpers
// ============================================================================

fn evict_cache_if_needed(
    cache: &mut std::collections::HashMap<usize, String>,
    current_index: usize,
    cap: usize,
) {
    if cache.len() >= cap {
        if let Some(&victim) = cache.keys().max_by_key(|&&k| {
            (k as isize - current_index as isize).unsigned_abs()
        }) {
            cache.remove(&victim);
        }
    }
}

fn line_page_boundaries(content: &str, page_rows: usize, content_width: usize) -> Vec<usize> {
    let mut boundaries = vec![0usize];
    let mut rows_used: usize = 0;
    let mut byte_pos: usize = 0;
    let width = content_width.max(1);

    for line in content.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        let display_width: usize = bare
            .chars()
            .map(|c| UnicodeWidthChar::width(c).unwrap_or(0))
            .sum();
        let line_rows = if display_width == 0 {
            1
        } else {
            (display_width + width - 1) / width
        };

        if rows_used + line_rows > page_rows && rows_used > 0 {
            boundaries.push(byte_pos);
            rows_used = line_rows;
        } else {
            rows_used += line_rows;
        }
        byte_pos += line.len();
    }

    boundaries
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_page_boundaries_cjk() {
        // Each CJK char is 2 display columns wide.
        // content_width=4 fits 2 CJK chars per row.
        // page_rows=1: after 2 chars (4 cols) the next line starts a new page.
        let content = "中中\n中中\n";
        let boundaries = line_page_boundaries(content, 1, 4);
        assert_eq!(boundaries.len(), 2, "should produce 2 page boundaries");
        assert_eq!(boundaries[0], 0);
        // "中中\n" is 7 bytes (3 bytes per CJK char × 2 + 1 newline)
        assert_eq!(boundaries[1], 7);
    }

    #[test]
    fn test_line_page_boundaries_ascii() {
        // ASCII behaviour unchanged: each char is 1 column
        let content = "hello\nworld\n";
        // width=10 fits both lines on one page
        let boundaries = line_page_boundaries(content, 2, 10);
        assert_eq!(boundaries.len(), 1);
    }
}
