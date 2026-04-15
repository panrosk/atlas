use web_extraction::ExtractorRegistry;

/// Try to extract article body HTML from a full page using the web-extraction registry.
/// Returns `None` if no extractor can handle the URL or extraction yields no content.
pub fn extract_article_body(url: &str, html: &str) -> Option<String> {
    let page_url = url::Url::parse(url).ok()?;
    let registry = ExtractorRegistry::default();
    let extracted = registry.extract(&page_url, html).ok()?;
    if extracted.content_html.trim().is_empty() {
        None
    } else {
        Some(extracted.content_html)
    }
}
