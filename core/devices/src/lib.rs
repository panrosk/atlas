pub mod detection;
pub mod device;
pub mod domain;
pub mod error;
pub mod file_ops;
pub mod kindle;
pub mod repository;
pub mod transfer;

pub use device::{BookFormat, ConnectedDevice, Device, SendResult};
pub use domain::book_device::BookDevice;
pub use domain::device::{Device as DeviceEntity, DeviceId, DeviceType, SyncStatus};
pub use error::DeviceError;
pub use file_ops::{
    delete_kindle_file, list_kindle_books, move_kindle_file, pull_kindle_file, KindleFile,
};
pub use kindle::Kindle;
pub use repository::{BookDeviceRepository, DeviceRepository, DeviceSqlite};

pub use detection::{detect_kindle, list_connected_devices};

/// List book filenames on a Kindle's documents folder over MTP.
///
/// For richer info (handle, size) use [`list_kindle_books`] instead.
pub async fn list_kindle_files(device: &ConnectedDevice) -> Result<Vec<String>, DeviceError> {
    let books = list_kindle_books(device).await?;
    Ok(books.into_iter().map(|b| b.filename).collect())
}
