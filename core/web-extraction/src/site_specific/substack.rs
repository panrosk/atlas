use scraper::{Html, Selector};

use crate::{ExtractedPage, MetadataExtractor, WebExtractor};

pub struct SubstackExtractor {
    generic: crate::GenericExtractor,
}

impl SubstackExtractor {
    pub fn new() -> Self {
        Self {
            generic: crate::GenericExtractor::new(),
        }
    }

    /// Strip Substack noise from raw HTML before DOM parsing.
    ///
    /// Removes, in order:
    /// 1. script / noscript / style blocks (raw JS/CSS leaks)
    /// 2. Substack data-component noise divs (SubscribeWidget, PostFooter, etc.)
    /// 3. Class-based noise patterns
    fn strip_noise(html: &str) -> String {
        let mut out = html.to_string();

        // 1. Remove script/noscript/style/iframe completely
        for tag in &["script", "noscript", "style", "iframe"] {
            let pat = format!(r"(?si)<{tag}[^>]*>.*?</{tag}>");
            if let Ok(re) = regex_lite::Regex::new(&pat) {
                out = re.replace_all(&out, "").to_string();
            }
        }

        // 2. Remove Substack data-component blocks.
        // Strategy: remove the entire opening tag of each noise component so the
        // DOM parser never sees it as a content node. We also strip everything
        // from the opening tag to the next </div> — for deeply-nested widgets we
        // run the pass multiple times so inner remnants are cleaned up too.
        let component_names = [
            "SubscribeWidget",
            "PostFooter",
            "RelatedPosts",
            "Comments",
            "NotesCTABar",
        ];
        for _ in 0..6 {
            for name in &component_names {
                let pat = format!(
                    r#"(?si)<[a-z][^>]*data-component-name="{name}"[^>]*>.*?</div>"#
                );
                if let Ok(re) = regex_lite::Regex::new(&pat) {
                    out = re.replace_all(&out, "").to_string();
                }
            }
            // Also run class-based removal each iteration
            let class_patterns = [
                "subscribe-widget",
                "subscription-widget-wrap",
                "paywall",
                "post-footer",
                "post-ufi",
                "comments-section",
                "comment-list",
            ];
            for cls in &class_patterns {
                let pat = format!(r#"(?si)<[a-z][^>]*class="[^"]*{cls}[^"]*"[^>]*>.*?</div>"#);
                if let Ok(re) = regex_lite::Regex::new(&pat) {
                    out = re.replace_all(&out, "").to_string();
                }
            }
        }

        out
    }

    fn extract_substack(html: &str, url: &url::Url) -> anyhow::Result<ExtractedPage> {
        let metadata = MetadataExtractor::extract(html, url)?;

        // Strip noise first, then parse DOM
        let clean = Self::strip_noise(html);
        let doc = Html::parse_document(&clean);

        // Find the article content node — in priority order
        let content_selectors = [
            ".available-content",
            ".body.markup",
            ".post-content",
            "article .markup",
            "article",
        ];

        let content = content_selectors
            .iter()
            .find_map(|sel_str| {
                let sel = Selector::parse(sel_str).ok()?;
                let el = doc.select(&sel).next()?;
                let inner = el.inner_html();
                if inner.trim().is_empty() { None } else { Some(inner) }
            });

        let content = match content {
            Some(c) => c.trim().to_string(),
            None => anyhow::bail!("no Substack content found"),
        };

        let word_count = content.split_whitespace().count();
        if word_count < 50 {
            anyhow::bail!("extracted Substack content too short: {} words", word_count);
        }

        Ok(ExtractedPage {
            title: metadata.title,
            author: metadata.author,
            description: metadata.description,
            content_html: content,
            published: metadata.published,
            domain: metadata.domain,
            favicon: metadata.favicon,
            image: metadata.image,
            word_count,
        })
    }
}

impl Default for SubstackExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl WebExtractor for SubstackExtractor {
    fn matches_url(&self, url: &url::Url) -> bool {
        url.host_str()
            .map(|h| h.ends_with(".substack.com") || h == "substack.com")
            .unwrap_or(false)
    }

    fn can_extract(&self, _url: &url::Url, html: &str) -> bool {
        let doc = Html::parse_document(html);

        let has_h1 = Selector::parse("h1")
            .ok()
            .and_then(|s| doc.select(&s).next())
            .is_some();

        let para_count = Selector::parse("p")
            .ok()
            .map(|s| doc.select(&s).count())
            .unwrap_or(0);

        has_h1 && para_count > 3
    }

    fn extract(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage> {
        Self::extract_substack(html, url)
            .or_else(|_| self.generic.extract(url, html))
    }
}
