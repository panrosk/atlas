## ADDED Requirements

### Requirement: Detect connected Kindle device via USB

The system SHALL detect when a Kindle device is connected via USB by enumerating USB devices and matching the Amazon vendor ID (0x1949).

#### Scenario: Kindle connected and detected
- **WHEN** a Kindle device is connected via USB
- **THEN** the system SHALL detect the device via USB enumeration with vendor_id = 0x1949

#### Scenario: No Kindle connected
- **WHEN** no Kindle device is connected
- **THEN** the system SHALL return None without error

#### Scenario: Multiple Kindles connected
- **WHEN** multiple Kindle devices are connected
- **THEN** the system SHALL detect all connected Kindles

---

### Requirement: Discover Kindle mount point

The system SHALL discover the mount point of a connected Kindle by probing removable disks for expected Kindle directory structure.

#### Scenario: Kindle mounted and found
- **WHEN** a Kindle is mounted with expected directory structure (`/documents/` exists)
- **THEN** the system SHALL return the mount point path

#### Scenario: Kindle connected but not mounted
- **WHEN** a Kindle is connected via USB but not mounted
- **THEN** the system SHALL return an appropriate error indicating device not mounted

#### Scenario: Kindle mounted at non-standard location
- **WHEN** a Kindle is mounted at a non-standard mount point
- **THEN** the system SHALL still discover it by probing filesystem structure

---

### Requirement: Return connected device information

The system SHALL return structured information about a connected device including mount point, serial number, and available storage space.

#### Scenario: Successful detection returns device info
- **WHEN** a Kindle is successfully detected and mounted
- **THEN** the system SHALL return a ConnectedDevice with:
  - mount_point: PathBuf
  - serial: Option<String>
  - available_space: u64

#### Scenario: Available space reported accurately
- **WHEN** device is detected
- **THEN** the system SHALL report available storage space in bytes
