use std::io;
use thiserror::Error;

#[derive(Debug, Error)]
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
    Io(#[from] io::Error),

    #[error("USB error: {0}")]
    Usb(String),

    #[error("Image processing error: {0}")]
    Image(String),

    #[error("Database error: {0}")]
    Database(String),
}
