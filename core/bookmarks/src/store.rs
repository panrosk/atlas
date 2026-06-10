use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

// ============================================================================
// BookmarkStore — pure file I/O for bookmark markdown files
// ============================================================================

pub struct BookmarkStore {
    pub bookmarks_root: PathBuf,
}

impl BookmarkStore {
    pub fn new(bookmarks_root: PathBuf) -> Self {
        Self { bookmarks_root }
    }

    // ── Paths ────────────────────────────────────────────────────────────────

    pub fn bookmark_dir(&self, slug: &str) -> PathBuf {
        self.bookmarks_root.join(slug)
    }

    pub fn bookmark_path(&self, slug: &str) -> PathBuf {
        self.bookmark_dir(slug).join("article.md")
    }

    // ── Directory management ─────────────────────────────────────────────────

    pub fn create_bookmark_dir(&self, slug: &str) -> Result<()> {
        std::fs::create_dir_all(self.bookmark_dir(slug))
            .with_context(|| format!("failed to create bookmark dir for: {}", slug))
    }

    pub fn remove_bookmark_dir(&self, slug: &str) -> Result<()> {
        let dir = self.bookmark_dir(slug);
        if dir.exists() {
            std::fs::remove_dir_all(&dir)
                .with_context(|| format!("failed to remove bookmark dir: {}", dir.display()))?;
        }
        Ok(())
    }

    // ── List bookmarks for TUI ───────────────────────────────────────────────

    pub fn list_bookmarks(&self, slugs: Vec<String>) -> Result<Vec<BookmarkSummary>> {
        let mut summaries = Vec::new();

        for slug in slugs {
            let path = self.bookmark_path(&slug);

            let title = std::fs::read_to_string(&path)
                .ok()
                .and_then(|content| {
                    content
                        .lines()
                        .find(|l| l.starts_with("# "))
                        .map(|l| l.trim_start_matches("# ").to_string())
                })
                .unwrap_or_else(|| slug.clone());

            summaries.push(BookmarkSummary {
                slug,
                title,
                md_path: path,
                created_at: String::new(),
            });
        }

        Ok(summaries)
    }
}

// ============================================================================
// BookmarkSummary — for TUI display
// ============================================================================

pub struct BookmarkSummary {
    pub slug: String,
    pub title: String,
    pub md_path: PathBuf,
    pub created_at: String,
}

// ============================================================================
// Open a bookmark for reading
// ============================================================================

pub fn open_bookmark(path: &Path) -> Result<String> {
    std::fs::read_to_string(path)
        .with_context(|| format!("failed to read bookmark: {}", path.display()))
}
