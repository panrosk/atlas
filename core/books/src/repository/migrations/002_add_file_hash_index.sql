-- Migration 002: Add file_hash index for performance
-- Description: Creates an index on the file_hash field extracted from metadata_json
-- This enables fast lookups when checking for duplicate files during import

-- Create an index on the file_hash extracted from JSON metadata
-- This uses SQLite's JSON functions to extract the file_hash value
CREATE INDEX IF NOT EXISTS idx_books_file_hash ON books(json_extract(metadata_json, '$.file_hash'))
WHERE json_extract(metadata_json, '$.file_hash') IS NOT NULL;
