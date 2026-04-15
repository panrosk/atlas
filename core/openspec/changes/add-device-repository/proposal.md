## Why

Atlas currently lacks persistent tracking of which books exist on which devices (Kindle, Kobo, etc.). Users have no way to know if a book in their library is already on a connected device, leading to duplicate transfers and confusion. The `core/devices/` crate has device detection working but no persistence layer.

## What Changes

- Add `Device` domain entity with persistence in `core/devices/`
- Add `book_devices` junction table to track which books are on which devices
- Add `DeviceRepository` trait and `DeviceSqlite` implementation
- Extend `Book` domain to expose `devices: Vec<DeviceId>` relationship
- Add migration for `devices` and `book_devices` tables
- Update device detection to register/update devices in database

## Capabilities

### New Capabilities

- `device-persistence`: Store and retrieve device information (name, type, serial, USB IDs, storage capacity, last connected)
- `book-device-tracking`: Many-to-many relationship tracking which books are on which devices, with sync status and file paths

### Modified Capabilities

None - this is a new feature.

## Impact

- **core/devices/**: New domain models, repository, migrations
- **core/books/**: `Book` struct gains `devices: Vec<DeviceId>` field
- **Database**: Two new tables (`devices`, `book_devices`)
- **CLI**: New commands `atlas devices list`, `atlas devices sync`
- **Dependencies**: `core/devices/` will reference `BookId` from `core/books/` or shared types
