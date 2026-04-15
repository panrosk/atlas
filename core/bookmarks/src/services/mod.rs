use anyhow::{Context, Result, bail};
use chrono::Utc;
use uuid::Uuid;

use abf::container::create_abf_from_content;
use abf::manifest::{AbfManifest, BookInfo, SourceInfo, WebFormatData, TocEntry};
use shared::markdown::{HtmlToMarkdown, ToMarkdown};
use web_extraction::{ExtractorRegistry, MetadataExtractor};

use crate::domain::{Bookmark, FetchStatus};
use crate::repository::BookmarkRepository;
use crate::store::BookmarkStore;

pub struct BookmarkService<R: BookmarkRepository> {
    repository: R,
    store: BookmarkStore,
}

impl<R: BookmarkRepository> BookmarkService<R> {
    pub fn new(repository: R, store: BookmarkStore) -> Self {
        Self { repository, store }
    }

    pub async fn get_bookmark(&self, slug: &str) -> Result<Option<Bookmark>> {
        self.repository.get_by_slug(slug).await
    }

    // ── Add bookmark ────────────────────────────────────────────────────────────

    pub async fn add_bookmark(&self, url: &str) -> Result<Bookmark> {
        if let Some(existing) = self.repository.get_by_url(url).await? {
            bail!(
                "bookmark already exists '{}' (slug: {})",
                existing.title,
                existing.slug
            );
        }

        let source_domain = extract_domain(url)?;
        let id = Uuid::new_v4().to_string();
        let mut bookmark = Bookmark::new(id, url.to_string(), source_domain);

        self.repository.insert(&bookmark).await?;
        self.fetch_and_archive(&bookmark.slug).await?;

        let bookmark = self.repository.get_by_slug(&bookmark.slug).await?
            .context("bookmark not found after fetch")?;

        Ok(bookmark)
    }

    // ── Fetch and archive ─────────────────────────────────────────────────────

    async fn fetch_and_archive(&self, slug: &str) -> Result<()> {
        let bookmark = self.repository.get_by_slug(slug).await?
            .context("bookmark not found")?;

        self.repository.update_status(slug, FetchStatus::Fetching).await?;

        let html = match fetch_article_html(&bookmark.url).await {
            Ok(html) => html,
            Err(e) => {
                self.repository.update_status(slug, FetchStatus::Failed).await?;
                bail!("failed to fetch: {}", e);
            }
        };

        let page_url = url::Url::parse(&bookmark.url)
            .with_context(|| format!("invalid URL: {}", bookmark.url))?;

        let registry = ExtractorRegistry::default();
        let extracted = match registry.extract(&page_url, &html) {
            Ok(page) => page,
            Err(_) => {
                self.repository.update_status(slug, FetchStatus::Paywalled).await?;
                bail!("could not extract article content");
            }
        };

        let body_html = extracted.content_html;

        if body_html.split_whitespace().count() < 100 {
            self.repository.update_status(slug, FetchStatus::Failed).await?;
            bail!("extracted content too short (< 100 words)");
        }

        let metadata = MetadataExtractor::extract(&html, &page_url)?;
        let title = metadata.title
            .or(extracted.title)
            .unwrap_or_else(|| bookmark.url.clone());
        let author = metadata.author.or(extracted.author);
        let published_at = metadata.published;
        let excerpt = create_excerpt(&body_html);

        self.store.create_bookmark_dir(slug)?;

        let abf_path = self.store.bookmark_path(slug);
        let content = create_web_abf(
            &bookmark.url,
            &title,
            author.as_deref(),
            published_at.as_deref(),
            &bookmark.source_domain,
            &bookmark.saved_at,
            &body_html,
            &bookmark.tags,
            bookmark.note.as_deref(),
        )?;

        create_abf_from_content(content, &abf_path)
            .context("failed to write ABF")?;

        self.repository.mark_fetched(
            slug,
            &title,
            Some(&excerpt),
            author.as_deref(),
            published_at.as_deref(),
            abf_path.to_str().unwrap(),
        ).await?;

        Ok(())
    }

    // ── List bookmarks ────────────────────────────────────────────────────────

    pub async fn list_bookmarks(&self) -> Result<Vec<Bookmark>> {
        self.repository.list_all().await
    }

    pub async fn list_by_status(&self, status: FetchStatus) -> Result<Vec<Bookmark>> {
        self.repository.list_by_status(status).await
    }

    // ── Read state ────────────────────────────────────────────────────────────

    pub async fn mark_read(&self, slug: &str) -> Result<()> {
        self.repository.mark_read(slug).await
    }

    pub async fn mark_unread(&self, slug: &str) -> Result<()> {
        self.repository.mark_unread(slug).await
    }

    // ── Tags ─────────────────────────────────────────────────────────────────

    pub async fn add_tag(&self, slug: &str, tag: String) -> Result<()> {
        let bookmark = self.repository.get_by_slug(slug).await?
            .context("bookmark not found")?;
        
        let mut tags = bookmark.tags;
        if !tags.contains(&tag) {
            tags.push(tag);
            self.repository.update_tags(slug, tags).await?;
        }
        Ok(())
    }

    pub async fn remove_tag(&self, slug: &str, tag: &str) -> Result<()> {
        let bookmark = self.repository.get_by_slug(slug).await?
            .context("bookmark not found")?;
        
        let tags: Vec<String> = bookmark.tags.into_iter().filter(|t| t != tag).collect();
        self.repository.update_tags(slug, tags).await?;
        Ok(())
    }

    // ── Notes ────────────────────────────────────────────────────────────────

    pub async fn update_note(&self, slug: &str, note: Option<String>) -> Result<()> {
        self.repository.update_note(slug, note.as_deref()).await
    }

    // ── Delete ───────────────────────────────────────────────────────────────

    pub async fn delete_bookmark(&self, slug: &str) -> Result<()> {
        self.repository.delete(slug).await?;
        self.store.remove_bookmark_dir(slug)?;
        Ok(())
    }

    // ── Fetch failed ─────────────────────────────────────────────────────────

    pub async fn retry_failed(&self) -> Result<u32> {
        let failed = self.repository.list_by_status(FetchStatus::Failed).await?;
        let pending = self.repository.list_by_status(FetchStatus::Pending).await?;
        
        let to_retry: Vec<_> = failed.into_iter().chain(pending.into_iter()).collect();
        let mut retried = 0;

        for bookmark in to_retry {
            if let Err(e) = self.fetch_and_archive(&bookmark.slug).await {
                eprintln!("Retry failed for {}: {}", bookmark.slug, e);
            } else {
                retried += 1;
            }
        }

        Ok(retried)
    }

    pub async fn retry_one(&self, slug: &str) -> Result<()> {
        self.fetch_and_archive(slug).await
    }
}

// ============================================================================
// Helpers
// ============================================================================

fn extract_domain(url: &str) -> Result<String> {
    let parsed = url::Url::parse(url)
        .with_context(|| format!("invalid URL: {}", url))?;
    
    Ok(parsed.host_str()
        .with_context(|| format!("no host in URL: {}", url))?
        .to_string())
}

async fn fetch_article_html(url: &str) -> Result<String> {
    let client = reqwest::Client::builder()
        .user_agent("atlas-reader/1.0")
        .build()
        .context("failed to build HTTP client")?;

    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("failed to fetch: {}", url))?;

    response
        .text()
        .await
        .context("failed to read response body")
}


fn create_excerpt(html: &str) -> String {
    let converter = HtmlToMarkdown::new();
    let md = converter.convert(html).unwrap_or_default();
    md.chars().take(200).collect::<String>()
}

fn create_web_abf(
    source_url: &str,
    title: &str,
    author: Option<&str>,
    published_at: Option<&str>,
    source_domain: &str,
    saved_at: &str,
    body_html: &str,
    tags: &[String],
    note: Option<&str>,
) -> Result<abf::AbfContent> {
    let converter = HtmlToMarkdown::new();
    let md = converter.convert(body_html).unwrap_or_default();

    let toc_entry = TocEntry {
        id: "article".to_string(),
        title: title.to_string(),
        file: "content/article.md".to_string(),
        spine_order: 0,
        depth: 0,
    };

    let fetched_at = Utc::now().to_rfc3339();

    let source_content = source_url.as_bytes().to_vec();
    let source_hash = format!("sha256:{}", sha256_hex(&source_content));

    let source_info = SourceInfo {
        format: "web".to_string(),
        filename: format!("{}.url", slugify(source_url)),
        hash: source_hash,
        size_bytes: source_content.len() as u64,
    };

    let book_info = BookInfo {
        title: title.to_string(),
        authors: author.map(String::from).into_iter().collect(),
        language: "en".to_string(),
        description: None,
    };

    let web_data = WebFormatData {
        source_url: source_url.to_string(),
        saved_at: saved_at.to_string(),
        fetched_at: fetched_at.to_string(),
        source_domain: source_domain.to_string(),
        published_at: published_at.map(String::from),
        tags: tags.to_vec(),
        note: note.map(String::from),
        toc: vec![toc_entry.clone()],
    };

    let manifest = AbfManifest::new_web(source_info, book_info, web_data);

    Ok(abf::AbfContent {
        manifest,
        chapters: vec![("content/article.md".to_string(), md.into_bytes())],
        source_bytes: Some(source_content),
        assets: vec![],
    })
}

fn slugify(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn sha256_hex(data: &[u8]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}
