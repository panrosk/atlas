## Context

Atlas is a local-first book management app with:
- `core/books/`: Book domain with repository pattern, SQLite persistence, migrations
- `core/devices/`: Device detection (Kindle via USB), but no persistence layer
- `core/highlights/`: Highlights domain with similar patterns

The devices crate currently has:
- `Device` trait and `ConnectedDevice` struct for runtime device info
- `detect_kindle()` for USB detection
- `list_kindle_files()` for enumerating books on device

Missing: Database persistence and book-device relationship tracking.

## Goals / Non-Goals

**Goals:**
- Persist device information between connections
- Track which books are on which devices
- Support sync status (synced, pending, conflict)
- Follow existing repository pattern from `core/books/`

**Non-Goals:**
- Automatic sync/side-loading (future work)
- Wireless device connections (USB only for now)
- Device-specific file format conversion

## Decisions

### 1. Database Schema Location

**Decision:** Add `devices` and `book_devices` tables in `core/devices/` with its own migrations.

**Rationale:** Each domain crate manages its own schema (like `core/books/` does). The `book_devices` junction is conceptually about device ownership, not book metadata.

**Alternatives considered:**
- Add tables to `core/books/` - violates domain separation
- Shared migrations in `core/shared/` - loses domain cohesion

### 2. Junction Table Design

**Decision:** Use `book_devices` table with composite PK `(book_id, device_id)`.

**Rationale:**
- Follows `book_collections` pattern exactly
- Allows device-specific metadata (file_path, format, sync_status)
- Supports queries in both directions (books on device, devices for book)

```sql
CREATE TABLE book_devices (
    book_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    file_path TEXT,
    format TEXT,
    added_date TEXT NOT NULL,
    last_synced TEXT,
    sync_status TEXT DEFAULT 'synced',
    PRIMARY KEY (book_id, device_id)
);
```

### 3. Cross-Crate Dependency

**Decision:** Define `DeviceId = Uuid` in `core/devices/` and import in `core/books/` when needed.

**Rationale:** Avoids circular dependency. `Book.devices: Vec<DeviceId>` is loaded lazily via repository methods, not stored in books table.

### 4. Device Identification

**Decision:** Use serial number as primary identifier, fallback to vendor_id + product_id.

**Rationale:** Serial numbers are unique per device. USB IDs identify device type but not individual units.

## Risks / Trade-offs

| Risk | Mitigation |
|------|------------|
| Device serial not always available | Use `vendor_id + product_id + name` as fallback unique key |
| Book deleted but still on device | Cascade delete from `book_devices` when book deleted |
| Sync conflicts (modified on device and local) | `sync_status` field supports 'conflict' state; resolution is future work |
| Format mismatch (epub in library, mobi on Kindle) | `book_devices.format` stores device-specific format separately |
