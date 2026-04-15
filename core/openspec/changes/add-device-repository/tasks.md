## 1. Domain Models

- [x] 1.1 Create `core/devices/src/domain/mod.rs` with `pub mod device;`
- [x] 1.2 Create `core/devices/src/domain/device.rs` with `Device`, `DeviceId`, `DeviceType`, `SyncStatus` structs
- [x] 1.3 Create `core/devices/src/domain/book_device.rs` with `BookDevice` junction struct

## 2. Database Schema

- [x] 2.1 Create `core/devices/src/repository/migrations/001_initial_schema.sql` with `devices` table
- [x] 2.2 Add `book_devices` junction table to migration
- [x] 2.3 Add indexes for `devices.serial_number`, `devices.last_connected`, `book_devices.book_id`, `book_devices.device_id`
- [x] 2.4 Create `core/devices/src/repository/init.rs` with `init_database()`, `create_in_memory_database()`, `create_file_database()`

## 3. Repository Layer

- [x] 3.1 Create `core/devices/src/repository/mod.rs` with `DeviceRepository` trait definition
- [x] 3.2 Add `BookDeviceRepository` trait or methods to `DeviceRepository` for book-device relationships
- [x] 3.3 Create `core/devices/src/repository/local_db.rs` with `DeviceSqlite` implementation
- [x] 3.4 Implement `DeviceRow` struct with `TryFrom<BookRow>` pattern from books crate
- [x] 3.5 Implement all CRUD methods: `create`, `get`, `get_by_serial`, `list_all`, `update`, `delete`
- [x] 3.6 Implement book-device methods: `add_book`, `remove_book`, `list_books`, `has_book`

## 4. Integration

- [x] 4.1 Update `core/devices/src/lib.rs` to export domain and repository modules
- [x] 4.2 Update `core/devices/src/detection.rs` to register/update devices in database on connect
- [x] 4.3 Add `devices` field to `Book` struct in `core/books/src/domain/book.rs` (lazy-loaded via repo)
- [x] 4.4 Add `list_devices(book_id)` method to `BookRepository` trait

## 5. Testing

- [x] 5.1 Add unit tests for `Device` domain struct
- [x] 5.2 Add unit tests for `DeviceSqlite` repository (CRUD operations)
- [x] 5.3 Add integration tests for book-device relationships
- [x] 5.4 Test cascade delete: book deletion removes book_devices records

## 6. Documentation

- [x] 6.1 Add rustdoc comments to all public types
- [x] 6.2 Update `core/devices/Cargo.toml` with required dependencies (sqlx, uuid, chrono, serde, async-trait)
