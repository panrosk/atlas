# Kindle Device Integration

This document describes how Calibre handles sending ebooks to Kindle devices via USB.

## Overview

Calibre supports two methods for sending content to Kindle:

1. **Email (wireless)** - Sends ebooks as email attachments to `@kindle.com` addresses
2. **USB (wired)** - Direct file transfer via USB mass storage

This document focuses on the USB method.

---

## USB Detection

### Device Identification

Kindle devices are identified by USB identifiers defined in `src/calibre/devices/kindle/driver.py`:

```python
class KINDLE(USBMS):
    VENDOR_ID   = [0x1949]              # Amazon's USB vendor ID
    PRODUCT_ID  = [0x0001]              # Original Kindle
    BCD         = [0x399]

class KINDLE2(KINDLE):
    PRODUCT_ID = [0x0002, 0x0004, 0x0324]  # Kindle 2/3/4/Touch/PaperWhite/Voyage
    BCD        = [0x0100, 0x0310, 0x401, 0x409]

class KINDLE_DX(KINDLE2):
    PRODUCT_ID = [0x0003]               # Kindle DX

class KINDLE_FIRE(KINDLE2):
    PRODUCT_ID = [0x0006]               # Kindle Fire
```

### Platform-Specific Detection

The detection logic is in `src/calibre/devices/usbms/device.py`. The `open()` method (line 819) dispatches to platform-specific implementations:

#### Linux (`open_linux()` at line 592)

1. **Find device nodes** - Walks `/sys/devices` to find USB devices matching vendor/product IDs:
   ```python
   def find_device_nodes(self, detected_device=None):
       # Scans /sys/devices for files ending in 'idVendor'
       # Reads idVendor, idProduct, bcdDevice to match device
       # Returns device nodes like ['/dev/sdb', '/dev/sdb1', ...]
   ```

2. **Mount devices** - Uses udisks to mount device nodes:
   ```python
   def mount(node, type):
       mp = self.node_mountpoint(node)  # Check if already mounted
       if mp is None:
           from calibre.devices.udisks import mount
           mount(node)  # Mount via udisks
       return mp
   ```

3. **Set prefix paths**:
   ```python
   self._main_prefix = mp           # e.g., '/media/username/Kindle/'
   self._card_a_prefix = card_mp    # SD card if present
   ```

#### macOS (`open_osx()` at line 431)

1. **Get BSD device names** - Uses IOKit to find device nodes:
   ```python
   def osx_bsd_names(self):
       drives = self.osx_get_usb_drives()  # Calls usbobserver extension
       # Matches by serial number, then vendor/product strings
       # Returns paths like ['/dev/disk2', '/dev/disk3']
   ```

2. **Map to mount points**:
   ```python
   mount_map = get_mounted_filesystems()  # From usbobserver extension
   drives = {k: mount_map.get(v) for k, v in drives.items()}
   ```

3. **Set prefix paths**:
   ```python
   self._main_prefix = drives['main'] + os.sep  # e.g., '/Volumes/Kindle/'
   ```

#### Windows (`open_windows()` at line 276)

1. **Get drive letters** - Uses Windows USB APIs:
   ```python
   dlmap = get_drive_letters_for_device(usbdev)  # From winusb extension
   # Returns mapping of drive letters to device
   ```

2. **Filter and sort drives**:
   ```python
   # Filter out read-only drives, apply PnP filters
   # Sort to distinguish main memory from SD cards
   drives = self.windows_sort_drives(drives)
   ```

3. **Set prefix paths**:
   ```python
   self._main_prefix = drives.get('main')     # e.g., 'E:\\'
   self._card_a_prefix = drives.get('carda')  # SD card
   ```

---

## File Transfer

### Directory Structure

Kindle stores ebooks in the `documents` directory:

```python
EBOOK_DIR_MAIN = 'documents'       # Main memory
EBOOK_DIR_CARD_A = 'documents'     # SD card
```

### Upload Process

The upload flow is in `src/calibre/devices/usbms/driver.py`:

#### 1. `upload_books()` (line 312)

Main entry point for copying files:

```python
def upload_books(self, files, names, on_card=None, end_session=True, metadata=None):
    # 1. Sanity check - verify device has space
    path = self._sanity_check(on_card, files)
    
    paths = []
    for i, infile in enumerate(files):
        mdata, fname = next(metadata), next(names)
        
        # 2. Create destination path
        filepath = self.create_upload_path(path, mdata, fname)
        
        # 3. Copy the file
        filepath = self.put_file(infile, filepath, replace_file=True)
        paths.append(filepath)
        
        # 4. Upload cover/sidecar files
        self.upload_cover(os.path.dirname(filepath),
                          os.path.splitext(os.path.basename(filepath))[0],
                          mdata, filepath)
    
    return list(zip(paths, cycle([on_card])))
```

#### 2. `_sanity_check()` (line 962)

Determines destination directory:

```python
def _sanity_check(self, on_card, files):
    # Check available space
    sanity_check(on_card, files, self.card_prefix(), self.free_space())
    
    # Get destination directory based on storage location
    if on_card == 'carda':
        candidates = self.get_carda_ebook_dir(for_upload=True)
        path = get_dest_dir(self._card_a_prefix, candidates)
    elif on_card == 'cardb':
        candidates = self.get_cardb_ebook_dir(for_upload=True)
        path = get_dest_dir(self._card_b_prefix, candidates)
    else:
        candidates = self.get_main_ebook_dir(for_upload=True)
        path = get_dest_dir(self._main_prefix, candidates)  # e.g., /Volumes/Kindle/documents
    
    return path
```

#### 3. `create_upload_path()` (line 1024)

Builds the full file path using metadata:

```python
def create_upload_path(self, path, mdata, fname, create_dirs=True):
    filepath = create_upload_path(
        mdata, fname, 
        self.save_template(),           # Path template from settings
        self.sanitize_callback,         # Sanitize filename
        prefix_path=os.path.abspath(path),
        maxlen=self.MAX_PATH_LEN,
        use_subdirs=self.SUPPORTS_SUB_DIRS,
        news_in_folder=self.NEWS_IN_FOLDER
    )
    
    filedir = os.path.dirname(filepath)
    if create_dirs and not os.path.exists(filedir):
        os.makedirs(filedir)
    
    return filepath
```

### Kindle-Specific Handling

The `KINDLE2` class overrides `upload_cover()` (line 521 in `kindle/driver.py`) to handle Kindle-specific files:

#### Cover Thumbnails

Kindle expects cover thumbnails in `/system/thumbnails/`:

```python
def upload_kindle_thumbnail(self, metadata, filepath):
    coverdata = getattr(metadata, 'thumbnail', None)
    if not coverdata or not coverdata[2]:
        return
    
    # Get thumbnail filename based on book UUID
    tp = self.thumbpath_from_filepath(filepath)
    # tp = /Volumes/Kindle/system/thumbnails/thumbnail_{uuid}_{cdetype}_portrait.jpg
    
    if tp:
        with open(tp, 'wb') as f:
            f.write(coverdata[2])
            fsync(f)
        
        # Also cache for Amazon cover bug workaround
        cache_dir = self.amazon_cover_bug_cache_dir()
        os.mkdir(cache_dir, exist_ok=True)
        with open(os.path.join(cache_dir, os.path.basename(tp)), 'wb') as f:
            f.write(coverdata[2])
```

#### APNX Files (Page Numbers)

Kindle uses `.apnx` files for page number information:

```python
def upload_apnx(self, path, filename, metadata, filepath):
    if not opts.extra_customization[self.OPT_APNX]:
        return
    
    if os.path.splitext(filepath.lower())[1] not in ('.azw', '.mobi', '.prc', '.azw3'):
        return
    
    # Create sidecar folder for newer Kindles
    if self.sidecar_apnx:
        path = os.path.join(os.path.dirname(filepath), filename + '.sdr')
        os.makedirs(path, exist_ok=True)
    
    apnx_path = f'{os.path.join(path, filename)}.apnx'
    apnx_builder = APNXBuilder()
    apnx_builder.write_apnx(filepath, apnx_path, method=method, page_count=custom_page_count)
```

---

## Supported Formats

```python
FORMATS = ['azw', 'mobi', 'azw3', 'prc', 'azw1', 'tpz', 'azw4', 'kfx', 'pobi', 'pdf', 'txt']
```

## Key Files in Calibre

| File | Purpose |
|------|---------|
| `src/calibre/devices/kindle/driver.py` | Kindle-specific device driver |
| `src/calibre/devices/usbms/driver.py` | Generic USB mass storage operations |
| `src/calibre/devices/usbms/device.py` | Device detection and mounting |
| `src/calibre/devices/kindle/apnx.py` | APNX (page number) file generation |
| `src/calibre/devices/kindle/bookmark.py` | Bookmark/annotation handling |

---

## Summary Flow

```
1. User connects Kindle via USB
2. Scanner detects USB device with vendor=0x1949
3. open() called → platform-specific detection
4. _main_prefix set to mount point (e.g., /Volumes/Kindle/)
5. User sends book to device
6. upload_books() called
7. _sanity_check() determines destination: /Volumes/Kindle/documents/
8. create_upload_path() builds full path with metadata
9. put_file() copies the ebook file
10. upload_cover() writes thumbnail to /system/thumbnails/
11. upload_apnx() writes page info for MOBI files
```
