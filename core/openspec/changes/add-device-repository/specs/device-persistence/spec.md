## ADDED Requirements

### Requirement: Device persistence

The system SHALL store device information in a SQLite database, including device name, type, serial number, USB identifiers, storage capacity, and last connected timestamp.

#### Scenario: Create device on first connection
- **WHEN** a new device is detected via USB
- **THEN** system creates a new device record with all available metadata

#### Scenario: Update device on subsequent connection
- **WHEN** a previously seen device is connected
- **THEN** system updates `last_connected` timestamp

### Requirement: Device identification

The system SHALL uniquely identify devices using serial number when available, otherwise using vendor_id + product_id combination.

#### Scenario: Identify device by serial number
- **WHEN** device has a serial number
- **THEN** system uses serial number as unique identifier

#### Scenario: Identify device without serial number
- **WHEN** device lacks serial number
- **THEN** system uses (vendor_id, product_id, name) combination as unique identifier

### Requirement: Device repository interface

The system SHALL provide a `DeviceRepository` trait with CRUD operations following the existing repository pattern.

#### Scenario: Create device
- **WHEN** `device_repo.create(device)` is called
- **THEN** device is persisted to database

#### Scenario: Get device by ID
- **WHEN** `device_repo.get(device_id)` is called
- **THEN** device is retrieved or None returned

#### Scenario: Get device by serial
- **WHEN** `device_repo.get_by_serial(serial)` is called
- **THEN** matching device is retrieved or None returned

#### Scenario: List all devices
- **WHEN** `device_repo.list_all()` is called
- **THEN** all devices are returned ordered by last_connected DESC

#### Scenario: Update device
- **WHEN** `device_repo.update(device_id, device)` is called
- **THEN** device record is updated

#### Scenario: Delete device
- **WHEN** `device_repo.delete(device_id)` is called
- **THEN** device and all book_devices relationships are removed
