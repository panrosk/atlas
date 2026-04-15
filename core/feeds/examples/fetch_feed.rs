use feeds::fetcher::fetch_feed_xml;
use feeds::formats::detect::{detect_format, FeedFormat};
use feeds::formats::{atom::parse_atom, rss::parse_rss2};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::args().nth(1).unwrap_or_else(|| {
        "https://feeds.feedblitz.com/marginalrevolution".to_string()
    });

    println!("Fetching: {}", url);
    let xml = fetch_feed_xml(&url).await?;

    let format = detect_format(&xml).ok_or_else(|| anyhow::anyhow!("could not detect feed format"))?;
    let feed = match format {
        FeedFormat::Rss2 => parse_rss2(&xml, &url)?,
        FeedFormat::Atom => parse_atom(&xml, &url)?,
    };

    println!("Title:   {}", feed.title);
    println!("Items:   {}", feed.items.len());
    for item in feed.items.iter().take(5) {
        println!("  - {}", item.title);
    }

    Ok(())
}
