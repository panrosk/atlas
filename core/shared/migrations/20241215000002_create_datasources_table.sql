-- Create datasources table to normalize data sources and prevent duplicates
CREATE TABLE IF NOT EXISTS datasources (
    id TEXT PRIMARY KEY NOT NULL,
    type TEXT NOT NULL,
    title TEXT,
    author TEXT,
    url TEXT,
    platform TEXT,
    metadata_json TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Unique constraint: prevent duplicate books (same title + author)
CREATE UNIQUE INDEX IF NOT EXISTS idx_datasources_unique_book
ON datasources(type, title, author)
WHERE type = 'Book' AND title IS NOT NULL AND author IS NOT NULL;

-- Unique constraint: prevent duplicate websites (same URL)
CREATE UNIQUE INDEX IF NOT EXISTS idx_datasources_unique_website
ON datasources(type, url)
WHERE type = 'Website' AND url IS NOT NULL;

-- Unique constraint: prevent duplicate podcasts (same show + episode)
CREATE UNIQUE INDEX IF NOT EXISTS idx_datasources_unique_podcast
ON datasources(type, title, author)
WHERE type = 'Podcast' AND title IS NOT NULL AND author IS NOT NULL;

-- Add unique constraint on highlights to prevent duplicate content from same source
CREATE UNIQUE INDEX IF NOT EXISTS idx_highlights_unique_content_source
ON highlights(content, data_source_id);

-- Create index on datasource type for efficient filtering
CREATE INDEX IF NOT EXISTS idx_datasources_type ON datasources(type);
