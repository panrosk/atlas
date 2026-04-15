use mtp_rs::mtp::MtpDevice;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookFormat {
    MOBI,
    AZW3,
    AZW,
    PDF,
    PRC,
    TXT,
}

impl BookFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "mobi" => Some(Self::MOBI),
            "azw3" => Some(Self::AZW3),
            "azw" => Some(Self::AZW),
            "pdf" => Some(Self::PDF),
            "prc" => Some(Self::PRC),
            "txt" => Some(Self::TXT),
            _ => None,
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::MOBI => "mobi",
            Self::AZW3 => "azw3",
            Self::AZW => "azw",
            Self::PDF => "pdf",
            Self::PRC => "prc",
            Self::TXT => "txt",
        }
    }
}

/// A Kindle connected over MTP.
pub struct ConnectedDevice {
    pub mtp: MtpDevice,
    pub name: String,
    pub serial: Option<String>,
    pub available_space: u64,
}

#[derive(Debug, Clone)]
pub struct SendResult {
    pub destination_path: PathBuf,
    pub bytes_written: u64,
    pub cover_transferred: bool,
}

pub trait Device: Send + Sync {
    fn name(&self) -> &str;
    fn vendor_id(&self) -> u16;
    fn product_ids(&self) -> &[u16];
    fn supported_formats(&self) -> &[BookFormat];
}
