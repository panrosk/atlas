use anyhow::{Context, Result};

use crate::domain::{ParsedFeed, ParsedItem};

pub fn parse_rss2(xml: &str, feed_url: &str) -> Result<ParsedFeed> {
    let channel: rss::Channel = xml.parse().context("failed to parse RSS 2.0")?;

    let items = channel
        .items()
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let id = item
                .guid()
                .map(|g| g.value().to_string())
                .or_else(|| item.link().map(|l| l.to_string()))
                .unwrap_or_else(|| format!("item-{}", i));

            let content_html = item
                .content()
                .map(|s| s.to_string())
                .or_else(|| item.description().map(|s| s.to_string()));

            let summary = item.description().map(|s| s.to_string());

            ParsedItem {
                id,
                title: item.title().unwrap_or("Untitled").to_string(),
                url: item.link().map(|s| s.to_string()),
                content_html,
                summary,
                published_at: item.pub_date().map(|s| s.to_string()),
                author: item.author().map(|s| s.to_string()),
            }
        })
        .collect();

    Ok(ParsedFeed {
        title: channel.title().to_string(),
        feed_url: feed_url.to_string(),
        home_url: Some(channel.link().to_string()).filter(|s| !s.is_empty()),
        description: Some(channel.description().to_string()).filter(|s| !s.is_empty()),
        language: channel.language().map(|s| s.to_string()),
        format: "rss2".to_string(),
        items,
    })
}
