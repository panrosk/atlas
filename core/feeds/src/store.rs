use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use abf::container::open_abf;
use abf::AbfReader;

use crate::domain::ArticleSummary;

// ============================================================================
// FetchResult
// ============================================================================

pub struct FetchResult {
    pub new_articles: u32,
    pub skipped: u32,
}

// ============================================================================
// FeedStore — pure file I/O
// ============================================================================

pub struct FeedStore {
    pub feeds_root: PathBuf,
}

impl FeedStore {
    pub fn new(feeds_root: PathBuf) -> Self {
        Self { feeds_root }
    }

    // ── Paths ────────────────────────────────────────────────────────────────

    pub fn feed_dir(&self, slug: &str) -> PathBuf {
        self.feeds_root.join(slug)
    }

    pub fn articles_dir(&self, slug: &str) -> PathBuf {
        self.feed_dir(slug).join("articles")
    }

    pub fn article_path(&self, feed_slug: &str, article_slug: &str) -> PathBuf {
        self.articles_dir(feed_slug).join(format!("{}.abf", article_slug))
    }

    // ── Article existence ────────────────────────────────────────────────────

    pub fn article_exists(&self, feed_slug: &str, article_slug: &str) -> bool {
        self.article_path(feed_slug, article_slug).exists()
    }

    // ── Directory management ─────────────────────────────────────────────────

    pub fn create_article_dirs(&self, slug: &str) -> Result<()> {
        std::fs::create_dir_all(self.articles_dir(slug))
            .with_context(|| format!("failed to create feed dir for: {}", slug))
    }

    pub fn remove_feed_dir(&self, slug: &str) -> Result<()> {
        let dir = self.feed_dir(slug);
        if dir.exists() {
            std::fs::remove_dir_all(&dir)
                .with_context(|| format!("failed to remove feed dir: {}", dir.display()))?;
        }
        Ok(())
    }

    // ── List articles ────────────────────────────────────────────────────────

    pub fn list_articles(&self, slug: &str) -> Result<Vec<ArticleSummary>> {
        let articles_dir = self.articles_dir(slug);
        if !articles_dir.exists() {
            return Ok(vec![]);
        }

        let mut summaries = Vec::new();
        for entry in std::fs::read_dir(&articles_dir)
            .with_context(|| format!("failed to read articles dir: {}", articles_dir.display()))?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("abf") {
                continue;
            }

            let article_slug = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();

            let (title, published_at, article_id) = match open_abf(&path) {
                Ok(handle) => {
                    let manifest = handle.read_manifest();
                    let title = manifest.book.title.clone();
                    let published_at = manifest
                        .format_data
                        .rss
                        .as_ref()
                        .and_then(|r| r.toc.first())
                        .map(|_| manifest.created_at.clone());
                    let id = manifest.source.hash.clone();
                    (title, published_at, id)
                }
                Err(_) => (article_slug.clone(), None, article_slug.clone()),
            };

            summaries.push(ArticleSummary {
                id: article_id,
                slug: article_slug,
                title,
                published_at,
                abf_path: path,
            });
        }

        summaries.sort_by(|a, b| b.slug.cmp(&a.slug));
        Ok(summaries)
    }
}

// ============================================================================
// Article slug derivation
// ============================================================================

pub fn derive_article_slug(item: &crate::domain::ParsedItem) -> String {
    use crate::converter::slugify;
    let base = if !item.id.is_empty() {
        item.id.as_str()
    } else if let Some(url) = &item.url {
        url.as_str()
    } else {
        item.title.as_str()
    };
    slugify(base)
}

// ============================================================================
// Open an article for reading
// ============================================================================

pub fn open_article(path: &Path) -> Result<AbfReader> {
    let handle = open_abf(path)?;
    AbfReader::open(handle)
}
