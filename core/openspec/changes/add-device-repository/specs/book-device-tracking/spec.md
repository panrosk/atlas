## ADDED Requirements

### Requirement: Book-device relationship tracking

The system SHALL maintain a many-to-many relationship between books and devices, storing which books are present on which devices.

#### Scenario: Track book on device
- **WHEN** a book is transferred to a device
- **THEN** a book_devices record is created linking book to device

#### Scenario: Remove book from device tracking
- **WHEN** a book is removed from device or device is disconnected
- **THEN** book_devices record can be deleted

### Requirement: Book-device metadata

The system SHALL store device-specific metadata for each book-device relationship including file path on device, format on device, and sync status.

#### Scenario: Store device-specific file path
- **WHEN** book is tracked on device
- **THEN** file_path stores the path on device (e.g., `/documents/book.mobi`)

#### Scenario: Store device-specific format
- **WHEN** book exists in different format on device than in library
- **THEN** format field stores the device format (e.g., MOBI vs EPUB)

#### Scenario: Track sync status
- **WHEN** book is tracked on device
- **THEN** sync_status is one of: "synced", "pending", "conflict"

### Requirement: Book-device repository interface

The system SHALL provide repository methods for querying book-device relationships in both directions.

#### Scenario: List books on device
- **WHEN** `device_repo.list_books(device_id)` is called
- **THEN** all books on that device are returned

#### Scenario: List devices for book
- **WHEN** `book_repo.list_devices(book_id)` is called
- **THEN** all devices containing that book are returned

#### Scenario: Check if book is on device
- **WHEN** `device_repo.has_book(device_id, book_id)` is called
- **THEN** boolean indicating presence is returned

#### Scenario: Add book to device
- **WHEN** `device_repo.add_book(device_id, book_id, metadata)` is called
- **THEN** book_devices record is created

#### Scenario: Remove book from device
- **WHEN** `device_repo.remove_book(device_id, book_id)` is called
- **THEN** book_devices record is deleted

### Requirement: Cascade delete on book removal

The system SHALL remove book_devices records when a book is deleted from the library.

#### Scenario: Book deleted removes device associations
- **WHEN** a book is deleted from books table
- **THEN** all book_devices records for that book are automatically removed
