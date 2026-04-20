use crate::device::{BookFormat, Device};

pub const KINDLE_VENDOR_ID: u16 = 0x1949;
pub const KINDLE_PRODUCT_IDS: &[u16] = &[
    0x0001, // Kindle (basic)
    0x0002, // Kindle Paperwhite (gen 1)
    0x0003, // Kindle Fire
    0x0004, // Kindle Paperwhite (gen 2)
    0x0005, // Kindle Voyage
    0x0006, // Kindle Paperwhite (gen 3)
    0x0007, // Kindle Oasis (gen 1)
    0x0009, // Kindle Oasis (gen 2)
    0x000A, // Kindle Oasis (gen 3)
    0x0012, // Kindle Fire HD
    0x0324, // Kindle Paperwhite (gen 5)
    0x0401, // Kindle Scribe
    0x0402, // Kindle Scribe (gen 2)
];

/// Returns true if the MTP device info looks like a Kindle.
/// Checks USB VID/PID first, then falls back to manufacturer/model strings.
pub fn is_kindle_device(vendor_id: u16, product_id: u16, manufacturer: &str, model: &str) -> bool {
    if vendor_id == KINDLE_VENDOR_ID {
        return true;
    }
    if KINDLE_PRODUCT_IDS.contains(&product_id) {
        return true;
    }
    let mfr = manufacturer.to_lowercase();
    let mdl = model.to_lowercase();
    mfr.contains("amazon") || mdl.contains("kindle")
}

pub const KINDLE_SUPPORTED_FORMATS: &[BookFormat] = &[
    BookFormat::MOBI,
    BookFormat::AZW3,
    BookFormat::AZW,
    BookFormat::PDF,
    BookFormat::PRC,
    BookFormat::TXT,
];

pub struct Kindle;

impl Kindle {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Kindle {
    fn default() -> Self {
        Self::new()
    }
}

impl Device for Kindle {
    fn name(&self) -> &str {
        "Kindle"
    }

    fn vendor_id(&self) -> u16 {
        KINDLE_VENDOR_ID
    }

    fn product_ids(&self) -> &[u16] {
        KINDLE_PRODUCT_IDS
    }

    fn supported_formats(&self) -> &[BookFormat] {
        KINDLE_SUPPORTED_FORMATS
    }
}
