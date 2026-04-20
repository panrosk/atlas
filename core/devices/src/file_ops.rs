use crate::device::ConnectedDevice;
use crate::error::DeviceError;
use mtp_rs::mtp::Storage;
use mtp_rs::ptp::ObjectHandle;
use std::path::Path;

const SUPPORTED_EXTENSIONS: &[&str] = &["mobi", "azw", "azw3", "pdf", "prc", "txt"];

/// A book file found on the Kindle.
#[derive(Debug, Clone)]
pub struct KindleFile {
    /// MTP object handle — needed for delete/move operations.
    pub handle: ObjectHandle,
    pub filename: String,
    /// File size in bytes.
    pub size: u64,
}

/// Get the first storage and the `documents` folder handle.
///
/// Returns `(storage, documents_handle)`. If the documents folder doesn't
/// exist, returns `Ok(None)` — callers that only read can treat this as empty.
async fn documents_folder(
    device: &ConnectedDevice,
) -> Result<Option<(Storage, ObjectHandle)>, DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = match storages.into_iter().next() {
        Some(s) => s,
        None => return Ok(None),
    };

    let root_objects = storage
        .list_objects(None)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let handle = root_objects
        .iter()
        .find(|o| o.is_folder() && o.filename.to_lowercase() == "documents")
        .map(|o| o.handle);

    match handle {
        Some(h) => Ok(Some((storage, h))),
        None => Ok(None),
    }
}

/// List book files on the Kindle with their handles and sizes.
pub async fn list_kindle_books(
    device: &ConnectedDevice,
) -> Result<Vec<KindleFile>, DeviceError> {
    let (storage, docs_handle) = match documents_folder(device).await? {
        Some(pair) => pair,
        None => return Ok(Vec::new()),
    };

    let entries = storage
        .list_objects(Some(docs_handle))
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let files = entries
        .into_iter()
        .filter(|o| o.is_file())
        .filter(|o| {
            let ext = o.filename.rsplit('.').next().unwrap_or("").to_lowercase();
            SUPPORTED_EXTENSIONS.contains(&ext.as_str())
        })
        .map(|o| KindleFile {
            handle: o.handle,
            filename: o.filename,
            size: o.size,
        })
        .collect();

    Ok(files)
}

/// Delete a book file from the Kindle by its MTP handle.
pub async fn delete_kindle_file(
    device: &ConnectedDevice,
    handle: ObjectHandle,
) -> Result<(), DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = storages
        .into_iter()
        .next()
        .ok_or_else(|| DeviceError::Usb("No storage found on device".to_string()))?;

    storage
        .delete(handle)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    Ok(())
}

/// Download a file from the Kindle by its MTP handle and write it to `dest_dir/<filename>`.
///
/// Returns the path of the written file.
pub async fn pull_kindle_file(
    device: &ConnectedDevice,
    file: &KindleFile,
    dest_dir: &Path,
) -> Result<std::path::PathBuf, DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = storages
        .into_iter()
        .next()
        .ok_or_else(|| DeviceError::Usb("No storage found on device".to_string()))?;

    let data = storage
        .download(file.handle)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let dest = dest_dir.join(&file.filename);
    std::fs::write(&dest, &data)?;

    Ok(dest)
}

/// Move a file to a different folder on the Kindle.
///
/// `target_parent` is the MTP handle of the destination folder.
/// To move a file to the root of the storage, use `ObjectHandle::ROOT`.
pub async fn move_kindle_file(
    device: &ConnectedDevice,
    handle: ObjectHandle,
    target_parent: ObjectHandle,
) -> Result<(), DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = storages
        .into_iter()
        .next()
        .ok_or_else(|| DeviceError::Usb("No storage found on device".to_string()))?;

    storage
        .move_object(handle, target_parent, None)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    Ok(())
}
