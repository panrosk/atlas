#[derive(Debug, Clone, PartialEq)]
pub enum FeedFormat {
    Rss2,
    Atom,
}

/// Sniff the XML root tag to determine feed format.
pub fn detect_format(xml: &str) -> Option<FeedFormat> {
    for line in xml.lines().take(20) {
        let trimmed = line.trim();
        if trimmed.contains("<rss") {
            return Some(FeedFormat::Rss2);
        }
        if trimmed.contains("<feed") {
            return Some(FeedFormat::Atom);
        }
    }
    None
}
