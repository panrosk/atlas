## ADDED Requirements

### Requirement: Transfer ebook to Kindle documents directory

The system SHALL copy ebook files to the `/documents/` directory on the Kindle device.

#### Scenario: Successful file transfer
- **WHEN** a valid ebook file is sent to a connected Kindle
- **THEN** the system SHALL copy the file to `/documents/{filename}` on the device

#### Scenario: Filename collision handling
- **WHEN** a file with the same name already exists on the device
- **THEN** the system SHALL overwrite the existing file

#### Scenario: Insufficient space error
- **WHEN** the device has insufficient storage space
- **THEN** the system SHALL return an InsufficientSpace error before attempting transfer

#### Scenario: Unsupported format error
- **WHEN** the ebook format is not supported by Kindle (e.g., EPUB without conversion)
- **THEN** the system SHALL return an UnsupportedFormat error

---

### Requirement: Transfer cover thumbnail to Kindle

The system SHALL generate and transfer cover thumbnails to the Kindle thumbnail directory in the correct format.

#### Scenario: Cover thumbnail generated and transferred
- **WHEN** a book with cover data is sent to Kindle
- **THEN** the system SHALL:
  - Resize cover to 300x460 pixels maintaining aspect ratio
  - Save as JPEG to `/system/thumbnails/thumbnail_{uuid}_PDOC_portrait.jpg`

#### Scenario: No cover available
- **WHEN** a book without cover data is sent to Kindle
- **THEN** the system SHALL skip thumbnail transfer without error

#### Scenario: Thumbnail directory does not exist
- **WHEN** the `/system/thumbnails/` directory does not exist
- **THEN** the system SHALL create it before transferring thumbnail

---

### Requirement: Validate supported formats

The system SHALL validate that the ebook format is supported by the target device before transfer.

#### Scenario: Supported format accepted
- **WHEN** a MOBI, AZW3, AZW, PDF, PRC, or TXT file is sent
- **THEN** the system SHALL accept and transfer the file

#### Scenario: Unsupported format rejected
- **WHEN** an unsupported format (e.g., EPUB) is sent
- **THEN** the system SHALL return UnsupportedFormat error listing supported formats

---

### Requirement: Report transfer progress and result

The system SHALL return a result indicating the outcome of the transfer operation.

#### Scenario: Successful transfer result
- **WHEN** transfer completes successfully
- **THEN** the system SHALL return SendResult with:
  - destination_path: PathBuf
  - bytes_written: u64
  - cover_transferred: bool

#### Scenario: Partial failure result
- **WHEN** ebook transfers but cover fails
- **THEN** the system SHALL return success with cover_transferred: false and include warning
