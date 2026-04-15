use anyhow::{Context, Result};
use reqwest::Client;

pub async fn fetch_feed_xml(url: &str) -> Result<String> {
    let client = Client::builder()
        .user_agent("atlas-reader/1.0")
        .build()
        .context("failed to build HTTP client")?;

    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("failed to fetch feed: {}", url))?;

    response
        .text()
        .await
        .context("failed to read feed response body")
}

pub async fn fetch_article_html(url: &str) -> Result<String> {
    let client = Client::builder()
        .user_agent("atlas-reader/1.0")
        .build()
        .context("failed to build HTTP client")?;

    let response = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("failed to fetch article: {}", url))?;

    response
        .text()
        .await
        .context("failed to read article response body")
}
