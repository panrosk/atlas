use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type DeviceId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    Kindle,
    KindlePaperwhite,
    KindleVoyage,
    KindleOasis,
    KindleScribe,
    KindleFire,
    Kobo,
    KoboClara,
    KoboLibra,
    KoboElipsa,
    PocketBook,
    SonyReader,
    Nook,
    Other,
}

impl DeviceType {
    pub fn from_vendor_product(vendor_id: u16, product_id: u16) -> Self {
        match (vendor_id, product_id) {
            // Basic Kindle
            (0x1949, 0x0001) => DeviceType::Kindle,
            // Kindle Paperwhite generations
            (0x1949, 0x0002 | 0x0004 | 0x0006 | 0x0324) => DeviceType::KindlePaperwhite,
            // Kindle Fire / Fire tablets
            (0x1949, 0x0003 | 0x0012) => DeviceType::KindleFire,
            // Kindle Voyage
            (0x1949, 0x0005) => DeviceType::KindleVoyage,
            // Kindle Oasis generations
            (0x1949, 0x0007 | 0x0009 | 0x000A) => DeviceType::KindleOasis,
            // Kindle Scribe
            (0x1949, 0x0401 | 0x0402) => DeviceType::KindleScribe,
            // Other Amazon vendor devices — assume basic Kindle
            (0x1949, _) => DeviceType::Kindle,
            // Kobo devices (vendor 0x2237)
            (0x2237, 0x4161) => DeviceType::KoboClara,
            (0x2237, 0x4163) => DeviceType::KoboLibra,
            (0x2237, 0x4177) => DeviceType::KoboElipsa,
            (0x2237, _) => DeviceType::Kobo,
            // Barnes & Noble Nook (vendor 0x2080)
            (0x2080, _) => DeviceType::Nook,
            // PocketBook (vendor 0x0525)
            (0x0525, _) => DeviceType::PocketBook,
            _ => DeviceType::Other,
        }
    }
}

impl std::fmt::Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeviceType::Kindle => write!(f, "Kindle"),
            DeviceType::KindlePaperwhite => write!(f, "Kindle Paperwhite"),
            DeviceType::KindleVoyage => write!(f, "Kindle Voyage"),
            DeviceType::KindleOasis => write!(f, "Kindle Oasis"),
            DeviceType::KindleScribe => write!(f, "Kindle Scribe"),
            DeviceType::KindleFire => write!(f, "Kindle Fire"),
            DeviceType::Kobo => write!(f, "Kobo"),
            DeviceType::KoboClara => write!(f, "Kobo Clara"),
            DeviceType::KoboLibra => write!(f, "Kobo Libra"),
            DeviceType::KoboElipsa => write!(f, "Kobo Elipsa"),
            DeviceType::PocketBook => write!(f, "PocketBook"),
            DeviceType::SonyReader => write!(f, "Sony Reader"),
            DeviceType::Nook => write!(f, "Nook"),
            DeviceType::Other => write!(f, "Unknown Device"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncStatus {
    Synced,
    Pending,
    Conflict,
}

impl std::fmt::Display for SyncStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncStatus::Synced => write!(f, "synced"),
            SyncStatus::Pending => write!(f, "pending"),
            SyncStatus::Conflict => write!(f, "conflict"),
        }
    }
}

impl std::str::FromStr for SyncStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "synced" => Ok(SyncStatus::Synced),
            "pending" => Ok(SyncStatus::Pending),
            "conflict" => Ok(SyncStatus::Conflict),
            _ => Err(format!("Invalid sync status: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub device_type: DeviceType,
    pub serial_number: Option<String>,
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub storage_capacity: Option<u64>,
    pub last_connected: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Device {
    pub fn new(name: String, device_type: DeviceType) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            device_type,
            serial_number: None,
            vendor_id: None,
            product_id: None,
            storage_capacity: None,
            last_connected: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn with_serial(mut self, serial: String) -> Self {
        self.serial_number = Some(serial);
        self
    }

    pub fn with_usb_ids(mut self, vendor_id: u16, product_id: u16) -> Self {
        self.vendor_id = Some(vendor_id);
        self.product_id = Some(product_id);
        self
    }

    pub fn with_storage(mut self, capacity: u64) -> Self {
        self.storage_capacity = Some(capacity);
        self
    }

    pub fn touch_connected(&mut self) {
        self.last_connected = Some(Utc::now());
        self.updated_at = Utc::now();
    }

    pub fn unique_key(&self) -> String {
        if let Some(serial) = &self.serial_number {
            format!("serial:{}", serial)
        } else {
            format!(
                "usb:{:04x}:{:04x}:{}",
                self.vendor_id.unwrap_or(0),
                self.product_id.unwrap_or(0),
                self.name
            )
        }
    }
}

impl std::fmt::Display for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Device: {}", self.name)?;
        writeln!(f, "  Type: {}", self.device_type)?;
        if let Some(serial) = &self.serial_number {
            writeln!(f, "  Serial: {}", serial)?;
        }
        if let Some(capacity) = self.storage_capacity {
            writeln!(f, "  Storage: {} GB", capacity / 1_000_000_000)?;
        }
        if let Some(last) = self.last_connected {
            writeln!(f, "  Last Connected: {}", last.format("%Y-%m-%d %H:%M"))?;
        }
        write!(f, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_device_new() {
        let device = Device::new("My Kindle".to_string(), DeviceType::KindlePaperwhite);
        assert_eq!(device.name, "My Kindle");
        assert_eq!(device.device_type, DeviceType::KindlePaperwhite);
        assert!(device.serial_number.is_none());
        assert!(device.vendor_id.is_none());
        assert!(device.product_id.is_none());
    }

    #[test]
    fn test_device_with_serial() {
        let device = Device::new("My Kindle".to_string(), DeviceType::Kindle)
            .with_serial("B0123456789".to_string());
        assert_eq!(device.serial_number, Some("B0123456789".to_string()));
    }

    #[test]
    fn test_device_with_usb_ids() {
        let device =
            Device::new("My Kindle".to_string(), DeviceType::Kindle).with_usb_ids(0x1949, 0x0002);
        assert_eq!(device.vendor_id, Some(0x1949));
        assert_eq!(device.product_id, Some(0x0002));
    }

    #[test]
    fn test_device_with_storage() {
        let device =
            Device::new("My Kindle".to_string(), DeviceType::Kindle).with_storage(8_000_000_000);
        assert_eq!(device.storage_capacity, Some(8_000_000_000));
    }

    #[test]
    fn test_device_touch_connected() {
        let mut device = Device::new("My Kindle".to_string(), DeviceType::Kindle);
        assert!(device.last_connected.is_none());
        device.touch_connected();
        assert!(device.last_connected.is_some());
    }

    #[test]
    fn test_device_unique_key_with_serial() {
        let device = Device::new("My Kindle".to_string(), DeviceType::Kindle)
            .with_serial("B0123456789".to_string());
        assert_eq!(device.unique_key(), "serial:B0123456789");
    }

    #[test]
    fn test_device_unique_key_without_serial() {
        let device =
            Device::new("My Kindle".to_string(), DeviceType::Kindle).with_usb_ids(0x1949, 0x0002);
        assert_eq!(device.unique_key(), "usb:1949:0002:My Kindle");
    }

    #[test]
    fn test_device_type_from_vendor_product() {
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0001),
            DeviceType::Kindle
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0002),
            DeviceType::KindlePaperwhite
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0004),
            DeviceType::KindlePaperwhite
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0003),
            DeviceType::KindleFire
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0005),
            DeviceType::KindleVoyage
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0007),
            DeviceType::KindleOasis
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0x0401),
            DeviceType::KindleScribe
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1949, 0xFFFF),
            DeviceType::Kindle
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x2237, 0x4161),
            DeviceType::KoboClara
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x2237, 0x0001),
            DeviceType::Kobo
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x2080, 0x0001),
            DeviceType::Nook
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x0525, 0x0001),
            DeviceType::PocketBook
        );
        assert_eq!(
            DeviceType::from_vendor_product(0x1234, 0x5678),
            DeviceType::Other
        );
    }

    #[test]
    fn test_sync_status_from_str() {
        assert_eq!("synced".parse::<SyncStatus>().unwrap(), SyncStatus::Synced);
        assert_eq!(
            "pending".parse::<SyncStatus>().unwrap(),
            SyncStatus::Pending
        );
        assert_eq!(
            "conflict".parse::<SyncStatus>().unwrap(),
            SyncStatus::Conflict
        );
        assert!("invalid".parse::<SyncStatus>().is_err());
    }

    #[test]
    fn test_sync_status_display() {
        assert_eq!(format!("{}", SyncStatus::Synced), "synced");
        assert_eq!(format!("{}", SyncStatus::Pending), "pending");
        assert_eq!(format!("{}", SyncStatus::Conflict), "conflict");
    }
}
