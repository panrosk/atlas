use shared::markdown::{HtmlToMarkdown, ToMarkdown};

use crate::domain::{ParsedFeed, ParsedItem};
use crate::extractor::extract_article_body;
use crate::fetcher::fetch_article_html;

/// Convert a single `ParsedItem` into a markdown string.
pub async fn convert_item_to_markdown(_feed: &ParsedFeed, item: &ParsedItem) -> String {
    let converter = HtmlToMarkdown::new();
    resolve_item_markdown(item, &converter).await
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
