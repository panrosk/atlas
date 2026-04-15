-- Initial database schema for feeds domain
-- Version: 001
-- Description: Creates table for feed subscriptions

CREATE TABLE IF NOT EXISTS feeds (
    id TEXT PRIMARY KEY NOT NULL,
    feed_url TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    description TEXT,
    home_url TEXT,
    format TEXT NOT NULL,
    tags_json TEXT NOT NULL DEFAULT '[]',
    read_articles_json TEXT NOT NULL DEFAULT '[]',
    added_at TEXT NOT NULL,
    last_fetched_at TEXT NOT NULL,
    fetch_count INTEGER NOT NULL DEFAULT 0,
    article_count INTEGER NOT NULL DEFAULT 0
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_feeds_url ON feeds(feed_url);
CREATE INDEX IF NOT EXISTS idx_feeds_slug ON feeds(slug);
CREATE INDEX IF NOT EXISTS idx_feeds_title ON feeds(title);
