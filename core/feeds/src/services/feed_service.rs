use anyhow::{Context, Result, bail};
use chrono::Utc;
use uuid::Uuid;

use abf::container::create_abf_from_content;

use crate::converter::{convert_item_to_abf_content, slugify};
use crate::domain::{ArticleSummary, FeedMetadata, ParsedFeed};
use crate::fetcher::fetch_feed_xml;
use crate::formats::detect::{FeedFormat, detect_format};
use crate::formats::{atom::parse_atom, rss::parse_rss2};
use crate::repository::FeedRepository;
use crate::store::{FeedStore, FetchResult, derive_article_slug};

pub struct FeedService<R: FeedRepository> {
    repository: R,
    store: FeedStore,
}

impl<R: FeedRepository> FeedService<R> {
    pub fn new(repository: R, store: FeedStore) -> Self {
        Self { repository, store }
    }

    // ── Subscribe ────────────────────────────────────────────────────────────

    /// Subscribe to a feed URL. Errors if the URL is already subscribed.
    pub async fn add_feed(&self, url: &str) -> Result<FeedMetadata> {
        // Duplicate check — URL is the authoritative identity
        if let Some(existing) = self.repository.get_by_url(url).await? {
            bail!(
                "already subscribed to '{}' (slug: {})",
                existing.title,
                existing.slug
            );
        }

        // Fetch and parse
        let xml = fetch_feed_xml(url)
            .await
            .with_context(|| format!("failed to fetch feed: {}", url))?;

        let format = detect_format(&xml)
            .with_context(|| format!("could not detect feed format for: {}", url))?;

        let feed = match format {
            FeedFormat::Rss2 => parse_rss2(&xml, url)?,
            FeedFormat::Atom => parse_atom(&xml, url)?,
        };

        let slug = self.resolve_unique_slug(&feed.title).await?;
        let now = Utc::now().to_rfc3339();

        // Write article files
        self.store.create_article_dirs(&slug)?;
        let new_articles = self.write_articles(&slug, &feed).await?;

        let metadata = FeedMetadata {
            id: Uuid::new_v4().to_string(),
            feed_url: url.to_string(),
            title: feed.title.clone(),
            description: feed.description.clone(),
            home_url: feed.home_url.clone(),
            format: feed.format.clone(),
            slug: slug.clone(),
            added_at: now.clone(),
            last_fetched_at: now,
            fetch_count: 1,
            article_count: new_articles,
            tags: vec![],
            read_articles: vec![],
        };

        self.repository.insert(&metadata).await?;
        Ok(metadata)
    }

    // ── Fetch ─────────────────────────────────────────────────────────────────

    /// Re-fetch a subscribed feed by slug.
    pub async fn fetch_feed(&self, slug: &str) -> Result<FetchResult> {
        let meta = self
            .repository
            .get_by_slug(slug)
            .await?
            .with_context(|| format!("feed '{}' not found", slug))?;

        let xml = fetch_feed_xml(&meta.feed_url)
            .await
            .with_context(|| format!("failed to fetch feed: {}", meta.feed_url))?;

        let format = detect_format(&xml).context("could not detect feed format")?;
        let feed = match format {
            FeedFormat::Rss2 => parse_rss2(&xml, &meta.feed_url)?,
            FeedFormat::Atom => parse_atom(&xml, &meta.feed_url)?,
        };

        self.store.create_article_dirs(slug)?;
        let mut new_articles = 0u32;
        let mut skipped = 0u32;

        for item in &feed.items {
            let article_slug = derive_article_slug(item);
            if self.store.article_exists(slug, &article_slug) {
                skipped += 1;
                continue;
            }
            let content = convert_item_to_abf_content(&feed, item).await?;
            let dest = self.store.article_path(slug, &article_slug);
            create_abf_from_content(content, &dest)
                .with_context(|| format!("failed to write article ABF: {}", dest.display()))?;
            new_articles += 1;
        }

        let article_count = self
            .store
            .articles_dir(slug)
            .read_dir()
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| {
                        e.path().extension().and_then(|x| x.to_str()) == Some("abf")
                    })
                    .count() as u32
            })
            .unwrap_or(meta.article_count + new_articles);

        self.repository
            .update_counts(
                slug,
                &Utc::now().to_rfc3339(),
                meta.fetch_count + 1,
                article_count,
            )
            .await?;

        Ok(FetchResult { new_articles, skipped })
    }

    /// Fetch all subscribed feeds.
    pub async fn fetch_all(&self) -> Result<Vec<(String, FetchResult)>> {
        let feeds = self.repository.list_all().await?;
        let mut results = Vec::new();
        for feed in feeds {
            let result = self.fetch_feed(&feed.slug).await?;
            results.push((feed.slug, result));
        }
        Ok(results)
    }

    // ── List ──────────────────────────────────────────────────────────────────

    pub async fn list_feeds(&self) -> Result<Vec<FeedMetadata>> {
        self.repository.list_all().await
    }

    // ── Remove ───────────────────────────────────────────────────────────────

    pub async fn remove_feed(&self, slug: &str) -> Result<()> {
        let exists = self.repository.get_by_slug(slug).await?;
        if exists.is_none() {
            bail!("feed '{}' not found", slug);
        }
        self.repository.delete(slug).await?;
        self.store.remove_feed_dir(slug)?;
        Ok(())
    }

    // ── Articles ──────────────────────────────────────────────────────────────

    pub fn list_articles(&self, slug: &str) -> Result<Vec<ArticleSummary>> {
        self.store.list_articles(slug)
    }

    // ── Read state ────────────────────────────────────────────────────────────

    pub async fn mark_read(&self, slug: &str, article_id: &str) -> Result<()> {
        self.repository.mark_read(slug, article_id).await
    }

    pub async fn mark_unread(&self, slug: &str, article_id: &str) -> Result<()> {
        self.repository.mark_unread(slug, article_id).await
    }

    /// Get read article IDs for a feed.
    pub async fn get_read_ids(&self, slug: &str) -> Result<Vec<String>> {
        let meta = self
            .repository
            .get_by_slug(slug)
            .await?
            .with_context(|| format!("feed '{}' not found", slug))?;
        Ok(meta.read_articles)
    }

    // ── Internals ─────────────────────────────────────────────────────────────

    async fn resolve_unique_slug(&self, title: &str) -> Result<String> {
        let base_slug = slugify(title);
        if self.repository.get_by_slug(&base_slug).await?.is_none()
            && !self.store.feed_dir(&base_slug).exists()
        {
            return Ok(base_slug);
        }
        let mut n = 2u32;
        loop {
            let candidate = format!("{}-{}", base_slug, n);
            if self.repository.get_by_slug(&candidate).await?.is_none()
                && !self.store.feed_dir(&candidate).exists()
            {
                return Ok(candidate);
            }
            n += 1;
        }
    }

    async fn write_articles(&self, feed_slug: &str, feed: &ParsedFeed) -> Result<u32> {
        let mut count = 0u32;
        for item in &feed.items {
            let article_slug = derive_article_slug(item);
            if self.store.article_exists(feed_slug, &article_slug) {
                continue;
            }
            let content = convert_item_to_abf_content(feed, item).await?;
            let dest = self.store.article_path(feed_slug, &article_slug);
            create_abf_from_content(content, &dest)
                .with_context(|| format!("failed to write article ABF: {}", dest.display()))?;
            count += 1;
        }
        Ok(count)
    }
}
