-- Create highlights table for storing knowledge highlights from various sources
CREATE TABLE IF NOT EXISTS highlights (
    id TEXT PRIMARY KEY NOT NULL,
    content TEXT NOT NULL,
    data_source_type TEXT NOT NULL,
    data_source_id TEXT NOT NULL,
    data_source_json TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create index on data_source_type for efficient filtering by source type
CREATE INDEX IF NOT EXISTS idx_highlights_data_source_type ON highlights(data_source_type);

-- Create index on created_at for chronological queries
CREATE INDEX IF NOT EXISTS idx_highlights_created_at ON highlights(created_at);
