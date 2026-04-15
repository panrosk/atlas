use anyhow::{Context, Result};
use atom_syndication::Feed;

use crate::domain::{ParsedFeed, ParsedItem};

pub fn parse_atom(xml: &str, feed_url: &str) -> Result<ParsedFeed> {
    let feed: Feed = xml.parse().context("failed to parse Atom feed")?;

    let home_url = feed
        .links()
        .iter()
        .find(|l| l.rel() == "alternate" || l.rel() == "")
        .map(|l| l.href().to_string());

    let items = feed
        .entries()
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let id = if entry.id().is_empty() {
                format!("entry-{}", i)
            } else {
                entry.id().to_string()
            };

            let url = entry
                .links()
                .iter()
                .find(|l| l.rel() == "alternate" || l.rel() == "")
                .map(|l| l.href().to_string());

            let content_html = entry
                .content()
                .and_then(|c| c.value().map(|s| s.to_string()));

            let summary = entry.summary().map(|s| s.value.clone());

            let author = entry
                .authors()
                .first()
                .map(|a| a.name().to_string());

            let published_at = entry
                .published()
                .map(|dt| dt.to_rfc3339())
                .or_else(|| Some(entry.updated().to_rfc3339()));

            ParsedItem {
                id,
                title: entry.title().value.clone(),
                url,
                content_html,
                summary,
                published_at,
                author,
            }
        })
        .collect();

    let description = feed
        .subtitle()
        .map(|s| s.value.clone());

    Ok(ParsedFeed {
        title: feed.title().value.clone(),
        feed_url: feed_url.to_string(),
        home_url,
        description,
        language: feed.lang().map(|s| s.to_string()),
        format: "atom".to_string(),
        items,
    })
}
