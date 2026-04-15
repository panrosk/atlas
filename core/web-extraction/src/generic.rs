use scraper::{Html, Selector};

use crate::{ExtractedPage, MetadataExtractor, WebExtractor};

const ENTRY_POINT_SELECTORS: &[&str] = &[
    "#post",
    ".post-content",
    ".post-body",
    ".article-content",
    "#article-content",
    ".article_post",
    ".article-wrapper",
    ".entry-content",
    ".content-article",
    ".instapaper_body",
    ".post",
    ".markdown-body",
    "article",
    "[role='article']",
    "main",
    "[role='main']",
    "#content",
    "body",
];

pub struct GenericExtractor;

impl GenericExtractor {
    pub fn new() -> Self {
        Self
    }

    pub fn extract_page(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage> {
        let metadata = MetadataExtractor::extract(html, url)?;

        let candidates = self.find_entry_points(html);

        if candidates.is_empty() {
            anyhow::bail!("no content candidates found");
        }

        let mut best_candidate: Option<String> = None;
        let mut best_score: i64 = 0;

        for (idx, candidate_html) in candidates.iter().enumerate() {
            let base_score = ((ENTRY_POINT_SELECTORS.len() - idx) * 40) as i64;
            let content_score = self.score_content(candidate_html);
            let total = base_score + content_score;

            if total > best_score {
                best_score = total;
                best_candidate = Some(candidate_html.clone());
            }
        }

        let mut content = best_candidate.unwrap_or_default();

        let word_count = count_words(&content);

        if word_count < 200 {
            let relaxed_score = self.score_content(&content);
            if relaxed_score > best_score / 2 {}
        }

        content = self.cleanup_content(&content);

        let final_word_count = count_words(&content);
        if final_word_count < 50 {
            anyhow::bail!("extracted content too short: {} words", final_word_count);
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
            word_count: final_word_count,
        })
    }

    fn find_entry_points(&self, html: &str) -> Vec<String> {
        let doc = Html::parse_document(html);
        let mut candidates: Vec<(usize, String)> = Vec::new();

        for (idx, selector_str) in ENTRY_POINT_SELECTORS.iter().enumerate() {
            if let Ok(sel) = Selector::parse(selector_str) {
                for el in doc.select(&sel) {
                    let inner = el.inner_html();
                    if inner.len() > 100 {
                        candidates.push((idx, inner));
                    }
                }
            }
        }

        candidates.sort_by_key(|(idx, _)| *idx);

        let mut seen = std::collections::HashSet::new();
        let mut result: Vec<String> = Vec::new();

        for (_idx, html) in candidates {
            let hash = simple_hash(&html);
            if seen.contains(&hash) {
                continue;
            }
            seen.insert(hash);
            result.push(html);
        }

        result
    }

    fn score_content(&self, html: &str) -> i64 {
        let word_count = count_words(html);
        if word_count < 25 {
            return 0;
        }

        let paragraph_count = html.matches("<p").count() as i64;
        let text = strip_html(html);
        let comma_count = text.matches(',').count() as i64;
        let image_count = html.matches("<img").count() as i64;

        let link_density = self.calculate_link_density_string(html);
        let class_bonus = self.get_class_bonus_from_html(html);

        let mut score = word_count as i64;
        score += paragraph_count * 10;
        score += comma_count;
        score -= ((image_count as f64 / word_count.max(1) as f64) * 3.0) as i64;

        if class_bonus > 0 {
            score += class_bonus;
        }

        score = (score as f64 * (1.0 - link_density.min(0.5))) as i64;

        let nested_tables = html.matches("<table").count() as i64;
        score -= nested_tables * 5;

        score
    }

    fn calculate_link_density_string(&self, html: &str) -> f64 {
        let link_text_re = regex_lite::Regex::new(r"<a[^>]*>([^<]*)</a>").ok();
        let total_text_len = strip_html(html).len();
        if total_text_len == 0 {
            return 0.0;
        }

        let link_text_len = link_text_re
            .as_ref()
            .map(|re| {
                re.captures_iter(html)
                    .map(|c| c.get(1).map(|m| m.as_str().len()).unwrap_or(0))
                    .sum::<usize>()
            })
            .unwrap_or(0);

        (link_text_len as f64 / total_text_len as f64).min(0.5)
    }

    fn get_class_bonus_from_html(&self, html: &str) -> i64 {
        let class_indicators = [
            "content", "article", "post", "entry", "text", "body", "story",
        ];
        let html_lower = html.to_lowercase();

        for indicator in class_indicators {
            if html_lower.contains(indicator) {
                return 15;
            }
        }

        0
    }

    fn cleanup_content(&self, html: &str) -> String {
        let mut content = html.to_string();

        let selectors_to_remove = [
            "script", "style", "noscript", "iframe", "form", "input", "button", "nav", "footer",
            "header", "aside",
        ];

        for tag in selectors_to_remove {
            let pattern = format!(r"<{}[^>]*>.*?</{}>", tag, tag);
            if let Ok(re) = regex_lite::Regex::new(&pattern) {
                content = re.replace_all(&content, "").to_string();
            }
            let pattern2 = format!(r"<{}[^>]*/>", tag);
            if let Ok(re) = regex_lite::Regex::new(&pattern2) {
                content = re.replace_all(&content, "").to_string();
            }
        }

        let ad_patterns = [
            r#"class="[^"]*ad[^"]*""#,
            r#"id="[^"]*ad[^"]*""#,
            r#"class="[^"]*sidebar[^"]*""#,
            r#"class="[^"]*comment[^"]*""#,
            r#"id="[^"]*comment[^"]*""#,
        ];

        for pattern in ad_patterns {
            if let Ok(re) = regex_lite::Regex::new(pattern) {
                content = re.replace_all(&content, "").to_string();
            }
        }

        let boilerplate_patterns = [
            r"(?i)^this (?:article|story|piece) (?:appeared|was published) in\b",
            r"(?i)^originally (?:published|appeared) (?:in|on|at)\b",
        ];

        for pattern in &boilerplate_patterns {
            if let Ok(re) = regex_lite::Regex::new(pattern) {
                content = re.replace_all(&content, "").to_string();
            }
        }

        content.trim().to_string()
    }
}

impl Default for GenericExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl WebExtractor for GenericExtractor {
    fn matches_url(&self, _url: &url::Url) -> bool {
        true
    }

    fn can_extract(&self, _url: &url::Url, html: &str) -> bool {
        let doc = Html::parse_document(html);
        for selector_str in ENTRY_POINT_SELECTORS {
            if let Ok(sel) = Selector::parse(selector_str) {
                if doc.select(&sel).next().is_some() {
                    return true;
                }
            }
        }
        false
    }

    fn extract(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage> {
        self.extract_page(url, html)
    }
}

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn strip_html(html: &str) -> String {
    let re = regex_lite::Regex::new(r"<[^>]+>").unwrap();
    re.replace_all(html, " ").to_string()
}

fn simple_hash(s: &str) -> u64 {
    let mut h: u64 = 0;
    for c in s.chars() {
        h = h.wrapping_mul(31).wrapping_add(c as u64);
    }
    h
}
