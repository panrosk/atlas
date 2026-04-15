-- Initial database schema for bookmarks domain
-- Version: 001
-- Description: Creates table for saved web bookmarks

CREATE TABLE IF NOT EXISTS bookmarks (
    id TEXT PRIMARY KEY NOT NULL,
    url TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    excerpt TEXT,
    author TEXT,
    published_at TEXT,
    source_domain TEXT NOT NULL,
    saved_at TEXT NOT NULL,
    read_at TEXT,
    fetch_status TEXT NOT NULL DEFAULT 'pending',
    abf_path TEXT,
    tags_json TEXT NOT NULL DEFAULT '[]',
    note TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_bookmarks_url ON bookmarks(url);
CREATE UNIQUE INDEX IF NOT EXISTS idx_bookmarks_slug ON bookmarks(slug);
CREATE INDEX IF NOT EXISTS idx_bookmarks_saved_at ON bookmarks(saved_at);
CREATE INDEX IF NOT EXISTS idx_bookmarks_fetch_status ON bookmarks(fetch_status);
