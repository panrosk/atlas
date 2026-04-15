pub mod detection;
pub mod device;
pub mod domain;
pub mod error;
pub mod kindle;
pub mod repository;
pub mod transfer;

pub use device::{BookFormat, ConnectedDevice, Device, SendResult};
pub use domain::book_device::BookDevice;
pub use domain::device::{Device as DeviceEntity, DeviceId, DeviceType, SyncStatus};
pub use error::DeviceError;
pub use kindle::Kindle;
pub use repository::{BookDeviceRepository, DeviceRepository, DeviceSqlite};

pub use detection::{detect_kindle, list_connected_devices};

/// List book files on a Kindle's documents folder over MTP.
pub async fn list_kindle_files(device: &ConnectedDevice) -> Result<Vec<String>, DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = match storages.into_iter().next() {
        Some(s) => s,
        None => return Ok(Vec::new()),
    };

    let root_objects = storage
        .list_objects(None)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let documents_handle = match root_objects
        .iter()
        .find(|o| o.is_folder() && o.filename.to_lowercase() == "documents")
        .map(|o| o.handle)
    {
        Some(h) => h,
        None => return Ok(Vec::new()),
    };

    let entries = storage
        .list_objects(Some(documents_handle))
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let supported = ["mobi", "azw", "azw3", "pdf", "prc", "txt"];

    let files = entries
        .into_iter()
        .filter(|o| o.is_file())
        .filter(|o| {
            let ext = o.filename.rsplit('.').next().unwrap_or("").to_lowercase();
            supported.contains(&ext.as_str())
        })
        .map(|o| o.filename)
        .collect();

    Ok(files)
}
