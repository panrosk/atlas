-- Initial database schema for devices domain
-- Version: 001
-- Description: Creates tables for devices and book-device relationships

-- Devices table: stores all device information
CREATE TABLE IF NOT EXISTS devices (
    -- Primary key
    id TEXT PRIMARY KEY NOT NULL,

    -- Core device information
    name TEXT NOT NULL,
    device_type TEXT NOT NULL,

    -- Device identifiers
    serial_number TEXT UNIQUE,
    vendor_id INTEGER,
    product_id INTEGER,

    -- Storage info
    storage_capacity INTEGER,

    -- Timestamps
    last_connected TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Book-Device junction table: many-to-many relationship
CREATE TABLE IF NOT EXISTS book_devices (
    -- Composite primary key
    book_id TEXT NOT NULL,
    device_id TEXT NOT NULL,

    -- Device-specific metadata
    file_path TEXT,
    format TEXT,

    -- Timestamps
    added_date TEXT NOT NULL,
    last_synced TEXT,

    -- Sync status
    sync_status TEXT NOT NULL DEFAULT 'synced',

    PRIMARY KEY (book_id, device_id),

    -- Foreign key constraints with cascade delete
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

-- Indexes for performance optimization

-- Devices indexes
CREATE INDEX IF NOT EXISTS idx_devices_serial_number ON devices(serial_number) WHERE serial_number IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_devices_last_connected ON devices(last_connected DESC);
CREATE INDEX IF NOT EXISTS idx_devices_type ON devices(device_type);
CREATE INDEX IF NOT EXISTS idx_devices_vendor_product ON devices(vendor_id, product_id);

-- Book-Devices junction table indexes
CREATE INDEX IF NOT EXISTS idx_book_devices_device_id ON book_devices(device_id);
CREATE INDEX IF NOT EXISTS idx_book_devices_book_id ON book_devices(book_id);
CREATE INDEX IF NOT EXISTS idx_book_devices_sync_status ON book_devices(sync_status);
