## Context

Atlas is a local-first book management application. Users have libraries of ebooks that they want to transfer to e-reader devices. Currently, the `core/devices` crate exists but is empty (placeholder).

This design covers Kindle USB transfer - the first device integration. The approach establishes patterns for future device support (Kobo, etc.).

**Current state:**
- `core/devices/Cargo.toml` exists with `edition = "2024"` (likely typo, should be "2021")
- `core/devices/src/lib.rs` has placeholder `add()` function
- No device detection or transfer functionality

**Constraints:**
- Cross-platform: macOS, Linux, Windows
- No external native dependencies beyond Rust crates
- Must work without elevated privileges (user-space USB access)

## Goals / Non-Goals

**Goals:**
- Detect when a Kindle device is connected via USB
- Find the mount point of the connected Kindle
- Transfer ebooks (MOBI, AZW3, PDF) to the device
- Generate and transfer cover thumbnails in Kindle format
- Provide a clean `Device` trait for future device types

**Non-Goals:**
- Email-based transfer to @kindle.com (out of scope)
- WiFi transfer (out of scope)
- Pulling highlights FROM device (future work)
- Device sync tracking/management (future work)
- Format conversion (EPUB → MOBI) - assume compatible formats

## Decisions

### D1: USB Detection Strategy - Hybrid nusb + sysinfo

**Decision:** Use `nusb` for USB enumeration + `sysinfo` for mount discovery + filesystem probing for correlation.

**Rationale:** 
- Pure `sysinfo` by volume name proved unreliable in practice
- Pure `nusb` cannot provide mount points (only USB device info)
- USB → disk correlation is platform-specific and complex

**Approach:**
1. `nusb::list_devices()` - confirm Kindle USB device connected (VID 0x1949)
2. `sysinfo::Disks` - enumerate removable disks with mount points
3. Probe each candidate: check for `/documents/` and `/system/` directories
4. Return first matching mount point

**Alternatives considered:**
- Calibre's approach: Platform-specific USB→disk correlation via IOKit/udev/SetupAPI
  - Rejected: Too complex, high maintenance burden
- Volume name matching only
  - Rejected: Already tried and failed per user

### D2: Device Abstraction via Trait

**Decision:** Define a `Device` trait that each device type implements.

```rust
pub trait Device: Send + Sync {
    fn name(&self) -> &str;
    fn vendor_id(&self) -> u16;
    fn product_ids(&self) -> &[u16];
    fn detect(&self) -> Result<Option<ConnectedDevice>>;
    fn send_book(&self, device: &ConnectedDevice, book_path: &Path, cover: Option<&[u8]>) -> Result<SendResult>;
    fn supported_formats(&self) -> &[BookFormat];
}
```

**Rationale:** Enables future device types (Kobo, etc.) with shared detection infrastructure.

### D3: Cover Thumbnail Format

**Decision:** Generate thumbnails as JPEG, 300x460px (Kindle standard aspect ratio), named per Kindle convention.

**Kindle thumbnail convention:**
- Location: `/system/thumbnails/thumbnail_{uuid}_{cdetype}_portrait.jpg`
- Size: ~300x460px (varies by Kindle model, this is safe default)
- Format: JPEG

**Implementation:**
- Use `image` crate (already in workspace)
- Resize to 300x460 maintaining aspect ratio
- Generate UUID for filename

### D4: Error Handling

**Decision:** Use `thiserror` for custom error types, `anyhow` for application layer.

```rust
#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error("Device not found")]
    NotFound,
    
    #[error("Device not mounted")]
    NotMounted,
    
    #[error("Insufficient space: required {required} bytes, available {available}")]
    InsufficientSpace { required: u64, available: u64 },
    
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

## Risks / Trade-offs

| Risk | Mitigation |
|------|------------|
| USB permission issues on Linux | Document udev rules requirement in AGENTS.md |
| Kindle model variations (directory structure) | Probe for `/documents/` existence, handle gracefully if missing |
| macOS requires no permission | No mitigation needed - works by default |
| Windows may need WinUSB driver | Kindle appears as mass storage, should work without WinUSB |
| Cover thumbnail naming may vary by Kindle generation | Use standard naming, document if issues arise |

## Open Questions

None - design is complete for MVP scope.
