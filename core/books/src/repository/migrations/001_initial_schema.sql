-- Initial database schema for books domain
-- Version: 001
-- Description: Creates tables for books, collections, and their relationships

-- Books table: stores all book information
CREATE TABLE IF NOT EXISTS books (
    -- Primary key
    id TEXT PRIMARY KEY NOT NULL,

    -- Core book information
    title TEXT NOT NULL,
    author TEXT,
    isbn TEXT,

    -- Book type and format (stored as JSON)
    source_type TEXT NOT NULL,  -- JSON: SourceType enum
    format TEXT NOT NULL,        -- JSON: BookFormat enum
    read_status TEXT NOT NULL,   -- JSON: ReadStatus enum

    -- Complex metadata (stored as JSON)
    metadata_json TEXT NOT NULL, -- JSON: BookMetadata struct
    tags_json TEXT NOT NULL,     -- JSON: Vec<String>
    progress_json TEXT,          -- JSON: Option<ReadingProgress>

    -- Timestamps
    added_date TEXT NOT NULL,    -- RFC3339 format
    modified_date TEXT NOT NULL, -- RFC3339 format
    started_date TEXT,           -- RFC3339 format, nullable
    finished_date TEXT           -- RFC3339 format, nullable
);

-- Collections table: stores bookshelves/collections
CREATE TABLE IF NOT EXISTS collections (
    -- Primary key
    id TEXT PRIMARY KEY NOT NULL,

    -- Collection information
    name TEXT NOT NULL,
    description TEXT,

    -- Hierarchy support
    parent_id TEXT,              -- References collections.id
    sort_order INTEGER NOT NULL DEFAULT 0,

    -- UI customization
    color TEXT,                  -- Hex color code
    icon TEXT,                   -- Icon identifier

    -- Timestamps
    created_date TEXT NOT NULL,  -- RFC3339 format
    modified_date TEXT NOT NULL, -- RFC3339 format

    -- Foreign key constraint
    FOREIGN KEY (parent_id) REFERENCES collections(id) ON DELETE CASCADE
);

-- Book-Collection junction table: many-to-many relationship
CREATE TABLE IF NOT EXISTS book_collections (
    -- Composite primary key
    book_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,

    -- Relationship metadata
    added_date TEXT NOT NULL,    -- RFC3339 format
    sort_order INTEGER,          -- Custom ordering within collection

    PRIMARY KEY (book_id, collection_id),

    -- Foreign key constraints with cascade delete
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE,
    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE
);

-- Indexes for performance optimization

-- Books indexes
CREATE INDEX IF NOT EXISTS idx_books_isbn ON books(isbn) WHERE isbn IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_books_read_status ON books(read_status);
CREATE INDEX IF NOT EXISTS idx_books_added_date ON books(added_date DESC);
CREATE INDEX IF NOT EXISTS idx_books_finished_date ON books(finished_date DESC) WHERE finished_date IS NOT NULL;

-- Collections indexes
CREATE INDEX IF NOT EXISTS idx_collections_parent_id ON collections(parent_id) WHERE parent_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_collections_name ON collections(name);
CREATE INDEX IF NOT EXISTS idx_collections_sort_order ON collections(sort_order);

-- Book-Collections junction table indexes
CREATE INDEX IF NOT EXISTS idx_book_collections_collection_id ON book_collections(collection_id);
CREATE INDEX IF NOT EXISTS idx_book_collections_book_id ON book_collections(book_id);
CREATE INDEX IF NOT EXISTS idx_book_collections_sort_order ON book_collections(collection_id, sort_order) WHERE sort_order IS NOT NULL;
