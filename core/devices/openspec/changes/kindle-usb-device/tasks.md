## 1. Setup and Dependencies

- [x] 1.1 Fix Cargo.toml edition to "2021" and add dependencies (nusb, sysinfo, thiserror, anyhow, uuid, image)
- [x] 1.2 Clear placeholder code from src/lib.rs
- [x] 1.3 Create module structure: device.rs, detection.rs, kindle.rs, transfer.rs, error.rs

## 2. Core Types and Traits

- [x] 2.1 Define DeviceError enum with thiserror (NotFound, NotMounted, InsufficientSpace, UnsupportedFormat, Io)
- [x] 2.2 Define BookFormat enum (MOBI, AZW3, AZW, PDF, PRC, TXT)
- [x] 2.3 Define ConnectedDevice struct (mount_point, serial, available_space)
- [x] 2.4 Define SendResult struct (destination_path, bytes_written, cover_transferred)
- [x] 2.5 Define Device trait with required methods (name, vendor_id, product_ids, detect, send_book, supported_formats)

## 3. Device Detection

- [x] 3.1 Implement detect_usb_devices() using nusb to list USB devices with VID 0x1949
- [x] 3.2 Implement find_removable_disks() using sysinfo to list removable disks with mount points
- [x] 3.3 Implement probe_kindle_structure() to check for /documents/ and /system/ directories
- [x] 3.4 Implement detect_kindle() combining USB detection, disk enumeration, and filesystem probing
- [x] 3.5 Add unit tests for detection logic (mock where needed)

## 4. Kindle Device Implementation

- [x] 4.1 Implement Kindle struct with Kindle-specific constants (VID, PIDs, supported formats)
- [x] 4.2 Implement Device trait for Kindle (name, vendor_id, product_ids, supported_formats)
- [x] 4.3 Implement Kindle::detect() using detection module
- [x] 4.4 Add supported_formats() returning [MOBI, AZW3, AZW, PDF, PRC, TXT]

## 5. File Transfer

- [x] 5.1 Implement validate_format() to check ebook format against supported formats
- [x] 5.2 Implement check_space() to verify available storage before transfer
- [x] 5.3 Implement copy_ebook() to transfer file to /documents/ directory
- [x] 5.4 Implement generate_thumbnail() to resize cover to 300x460 JPEG
- [x] 5.5 Implement copy_thumbnail() to transfer cover to /system/thumbnails/
- [x] 5.6 Implement Kindle::send_book() orchestrating validation, copy, and thumbnail

## 6. Public API

- [x] 6.1 Export public types from lib.rs (Device, Kindle, ConnectedDevice, SendResult, DeviceError, BookFormat)
- [x] 6.2 Add detection helper functions (list_connected_devices, detect_kindle)
- [x] 6.3 Add documentation comments to public API

## 7. Testing

- [x] 7.1 Add integration tests with mock filesystem for detection
- [x] 7.2 Add unit tests for thumbnail generation
- [x] 7.3 Add unit tests for format validation
- [x] 7.4 Verify cargo test passes
- [x] 7.5 Add tests for list_kindle_files functionality
