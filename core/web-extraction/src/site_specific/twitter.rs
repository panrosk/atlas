use scraper::{Html, Selector};

use crate::{ExtractedPage, MetadataExtractor, WebExtractor};

pub struct TwitterExtractor;

impl TwitterExtractor {
    pub fn new() -> Self {
        Self
    }

    fn extract_tweets(&self, doc: &Html) -> Vec<String> {
        let mut tweets = Vec::new();

        let tweet_sel = Selector::parse("article[data-testid='tweet']").ok();
        if let Some(sel) = tweet_sel {
            for tweet_el in doc.select(&sel) {
                let mut tweet_text = String::new();

                let text_sel = Selector::parse("[data-testid='tweetText']").ok();
                if let Some(text_sel) = text_sel {
                    if let Some(text_el) = tweet_el.select(&text_sel).next() {
                        tweet_text = text_el.text().collect::<Vec<_>>().join(" ");
                    }
                }

                if tweet_text.is_empty() {
                    let all_text = tweet_el.text().collect::<Vec<_>>().join(" ");
                    let lines: Vec<&str> =
                        all_text.lines().filter(|l| !l.trim().is_empty()).collect();
                    tweet_text = lines.join("\n");
                }

                if !tweet_text.trim().is_empty() {
                    tweets.push(tweet_text.trim().to_string());
                }
            }
        }

        if tweets.is_empty() {
            let article_sel = Selector::parse("article").ok();
            if let Some(sel) = article_sel {
                for article_el in doc.select(&sel) {
                    let text = article_el.text().collect::<Vec<_>>().join(" ");
                    let cleaned = text
                        .lines()
                        .map(|l| l.trim())
                        .filter(|l| !l.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n");

                    if !cleaned.is_empty() && cleaned.len() > 20 {
                        tweets.push(cleaned);
                    }
                }
            }
        }

        tweets
    }
}

impl Default for TwitterExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl WebExtractor for TwitterExtractor {
    fn matches_url(&self, url: &url::Url) -> bool {
        let host = url.host_str().unwrap_or("");
        let path = url.path();

        let is_twitter = host == "twitter.com"
            || host == "x.com"
            || host == "www.twitter.com"
            || host == "www.x.com";
        let is_status = path.contains("/status/") || path.contains("/i/status/");

        is_twitter && is_status
    }

    fn can_extract(&self, _url: &url::Url, html: &str) -> bool {
        let doc = Html::parse_document(html);

        let tweet_sel = Selector::parse("article[data-testid='tweet']").ok();
        if let Some(sel) = tweet_sel {
            if doc.select(&sel).count() > 0 {
                return true;
            }
        }

        let article_sel = Selector::parse("article").ok();
        if let Some(sel) = article_sel {
            if doc.select(&sel).count() > 0 {
                return true;
            }
        }

        false
    }

    fn extract(&self, url: &url::Url, html: &str) -> anyhow::Result<ExtractedPage> {
        let doc = Html::parse_document(html);
        let metadata = MetadataExtractor::extract(html, url)?;

        let tweets = self.extract_tweets(&doc);

        if tweets.is_empty() {
            anyhow::bail!("no tweets found in thread");
        }

        let content_html = tweets
            .iter()
            .map(|t| format!("<p>{}</p>", t.replace('\n', "<br>")))
            .collect::<Vec<_>>()
            .join("\n");

        let word_count: usize = tweets.iter().map(|t| t.split_whitespace().count()).sum();

        Ok(ExtractedPage {
            title: metadata.title.or(Some(format!(
                "Tweet thread from {}",
                url.host_str().unwrap_or("Twitter")
            ))),
            author: metadata.author,
            description: metadata.description,
            content_html,
            published: metadata.published,
            domain: metadata.domain,
            favicon: metadata.favicon,
            image: metadata.image,
            word_count,
        })
    }
}
