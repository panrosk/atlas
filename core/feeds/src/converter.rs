use anyhow::Result;
use chrono::Utc;
use shared::markdown::{HtmlToMarkdown, ToMarkdown};

use abf::container::{AbfContent, sha256_hex};
use abf::manifest::{AbfManifest, BookInfo, RssFormatData, SourceInfo, TocEntry};

use crate::domain::{ParsedFeed, ParsedItem};
use crate::extractor::extract_article_body;
use crate::fetcher::fetch_article_html;

/// Convert a `ParsedFeed` into an `AbfContent`.
///
/// Content cascade per item:
///   1. `content_html` already in feed → convert to markdown
///   2. fetch article page → extract `<article>`/`<main>` → convert to markdown
///   3. `summary` field → use as markdown
///   4. placeholder text
pub async fn convert_feed_to_abf_content(feed: &ParsedFeed) -> Result<AbfContent> {
    let converter = HtmlToMarkdown::new();
    let mut chapters: Vec<(String, Vec<u8>)> = Vec::new();
    let mut toc_entries: Vec<TocEntry> = Vec::new();

    for (order, item) in feed.items.iter().enumerate() {
        let md = resolve_item_markdown(item, &converter).await;

        let filename = format!("content/ch-{:03}.md", order);
        toc_entries.push(TocEntry {
            id: format!("ch-{:03}", order),
            title: item.title.clone(),
            file: filename.clone(),
            spine_order: order,
            depth: 0,
        });
        chapters.push((filename, md.into_bytes()));
    }

    let fetched_at = Utc::now().to_rfc3339();

    // Build a synthetic "source" entry — store feed URL as source filename
    let feed_slug = slugify(&feed.title);
    let source_filename = format!("{}.feed", feed_slug);
    let source_content = feed.feed_url.as_bytes().to_vec();
    let source_hash = sha256_hex(&source_content);

    let source_info = SourceInfo {
        format: feed.format.clone(),
        filename: source_filename,
        hash: source_hash,
        size_bytes: source_content.len() as u64,
    };

    let book_info = BookInfo {
        title: feed.title.clone(),
        authors: vec![],
        language: feed.language.clone().unwrap_or_else(|| "en".to_string()),
        description: feed.description.clone(),
    };

    let rss_data = RssFormatData {
        feed_url: feed.feed_url.clone(),
        feed_title: feed.title.clone(),
        home_url: feed.home_url.clone(),
        fetched_at,
        feed_format: feed.format.clone(),
        toc: toc_entries,
    };

    let manifest = AbfManifest::new_rss(source_info, book_info, rss_data);

    Ok(AbfContent {
        manifest,
        chapters,
        source_bytes: Some(source_content),
        assets: vec![],
    })
}

async fn resolve_item_markdown(item: &ParsedItem, converter: &HtmlToMarkdown) -> String {
    // 1. Embedded HTML content
    if let Some(html) = &item.content_html {
        if !html.trim().is_empty() {
            let md = converter.convert(html).unwrap_or_default();
            if !md.trim().is_empty() {
                return format_item_md(&item.title, &md);
            }
        }
    }

    // 2. Fetch article page
    if let Some(url) = &item.url {
        if let Ok(html) = fetch_article_html(url).await {
            if let Some(body_html) = extract_article_body(url, &html) {
                let md = converter.convert(&body_html).unwrap_or_default();
                if !md.trim().is_empty() {
                    return format_item_md(&item.title, &md);
                }
            }
        }
    }

    // 3. Summary
    if let Some(summary) = &item.summary {
        if !summary.trim().is_empty() {
            return format_item_md(&item.title, summary);
        }
    }

    // 4. Placeholder
    format_item_md(&item.title, "_No content available._")
}

fn format_item_md(title: &str, body: &str) -> String {
    format!("# {}\n\n{}\n", title, body.trim())
}

/// Convert a single `ParsedItem` into an `AbfContent` (one chapter).
pub async fn convert_item_to_abf_content(feed: &ParsedFeed, item: &ParsedItem) -> Result<AbfContent> {
    let converter = HtmlToMarkdown::new();
    let md = resolve_item_markdown(item, &converter).await;

    let filename = "content/article.md".to_string();
    let toc_entry = TocEntry {
        id: "article".to_string(),
        title: item.title.clone(),
        file: filename.clone(),
        spine_order: 0,
        depth: 0,
    };

    let fetched_at = Utc::now().to_rfc3339();

    // Use article URL (or feed URL) as source identifier
    let source_url = item.url.as_deref().unwrap_or(&feed.feed_url);
    let source_content = source_url.as_bytes().to_vec();
    let source_hash = sha256_hex(&source_content);

    let source_info = SourceInfo {
        format: feed.format.clone(),
        filename: format!("{}.url", slugify(&item.title)),
        hash: source_hash,
        size_bytes: source_content.len() as u64,
    };

    let book_info = BookInfo {
        title: item.title.clone(),
        authors: item.author.as_ref().map(|a| vec![a.clone()]).unwrap_or_default(),
        language: feed.language.clone().unwrap_or_else(|| "en".to_string()),
        description: item.summary.clone(),
    };

    let rss_data = RssFormatData {
        feed_url: feed.feed_url.clone(),
        feed_title: feed.title.clone(),
        home_url: feed.home_url.clone(),
        fetched_at,
        feed_format: feed.format.clone(),
        toc: vec![toc_entry],
    };

    let manifest = AbfManifest::new_rss(source_info, book_info, rss_data);

    Ok(AbfContent {
        manifest,
        chapters: vec![(filename, md.into_bytes())],
        source_bytes: Some(source_content),
        assets: vec![],
    })
}

/// Convert a string to a URL-safe slug.
pub fn slugify(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
