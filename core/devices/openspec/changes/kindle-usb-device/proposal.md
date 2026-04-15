## Why

Users cannot send ebooks from their Atlas library to Kindle devices. Currently, transferring books requires manual file copying via file manager. This change enables direct USB transfer from Atlas to Kindle, matching the core workflow of Calibre and providing a seamless local-first experience.

## What Changes

- **New crate**: `core/devices` - Device detection and file transfer library
- **USB device detection**: Enumerate USB devices using `nusb` to detect connected Kindles (VID 0x1949)
- **Mount point discovery**: Use `sysinfo` to find mounted removable disks, correlate with Kindle filesystem structure
- **File transfer**: Copy ebooks (EPUB/MOBI/AZW3/PDF) to `/documents/` on device
- **Cover thumbnails**: Generate and copy cover images to `/system/thumbnails/` in Kindle format

## Capabilities

### New Capabilities

- `device-detection`: Detect connected devices via USB enumeration and filesystem probing
- `kindle-transfer`: Transfer ebooks and cover thumbnails to Kindle devices via USB

### Modified Capabilities

None - this is a new feature with no existing capability changes.

## Impact

- **New crate**: `core/devices` in workspace
- **New dependencies**: `nusb` (USB enumeration), `sysinfo` (disk/mount info), `image` (thumbnail resizing - already in workspace)
- **Affected modules**: None initially - CLI integration comes later
- **Platform support**: macOS, Linux, Windows (via nusb and sysinfo cross-platform support)
