use crate::device::{BookFormat, ConnectedDevice, SendResult};
use crate::error::DeviceError;
use bytes::Bytes;
use futures::stream;
use image::imageops::resize;
use image::ImageFormat;
use mtp_rs::NewObjectInfo;
use std::io::Cursor;
use std::path::Path;
use uuid::Uuid;

const THUMBNAIL_WIDTH: u32 = 300;
const THUMBNAIL_HEIGHT: u32 = 460;

pub fn validate_format(path: &Path, supported: &[BookFormat]) -> Result<BookFormat, DeviceError> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .ok_or_else(|| DeviceError::UnsupportedFormat("no extension".to_string()))?;

    let format = BookFormat::from_extension(ext)
        .ok_or_else(|| DeviceError::UnsupportedFormat(ext.to_string()))?;

    if !supported.contains(&format) {
        return Err(DeviceError::UnsupportedFormat(format!(
            "{:?}. Supported formats: {:?}",
            format,
            supported.iter().map(|f| f.extension()).collect::<Vec<_>>()
        )));
    }

    Ok(format)
}

pub fn check_space(device: &ConnectedDevice, required_bytes: u64) -> Result<(), DeviceError> {
    if device.available_space < required_bytes {
        return Err(DeviceError::InsufficientSpace {
            required: required_bytes,
            available: device.available_space,
        });
    }
    Ok(())
}

pub fn generate_thumbnail(cover_data: &[u8]) -> Result<Vec<u8>, DeviceError> {
    let img =
        image::load_from_memory(cover_data).map_err(|e| DeviceError::Image(e.to_string()))?;

    let resized = resize(
        &img.to_rgb8(),
        THUMBNAIL_WIDTH,
        THUMBNAIL_HEIGHT,
        image::imageops::FilterType::Lanczos3,
    );

    let mut buffer = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(resized)
        .write_to(&mut buffer, ImageFormat::Jpeg)
        .map_err(|e| DeviceError::Image(e.to_string()))?;

    Ok(buffer.into_inner())
}

/// Upload a file to the Kindle's `documents/` folder over MTP.
async fn upload_to_documents(
    device: &ConnectedDevice,
    filename: &str,
    data: Vec<u8>,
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

    // Find or create the documents folder.
    let root_objects = storage
        .list_objects(None)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let documents_handle = root_objects
        .iter()
        .find(|o| o.is_folder() && o.filename.to_lowercase() == "documents")
        .map(|o| o.handle);

    let documents_handle = match documents_handle {
        Some(h) => h,
        None => storage
            .create_folder(None, "documents")
            .await
            .map_err(|e| DeviceError::Usb(e.to_string()))?,
    };

    let size = data.len() as u64;
    let info = NewObjectInfo::file(filename, size);
    let chunk: Result<Bytes, std::io::Error> = Ok(Bytes::from(data));
    let data_stream = stream::iter(vec![chunk]);

    storage
        .upload(Some(documents_handle), info, data_stream)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    Ok(())
}

/// Upload a thumbnail to `system/thumbnails/` over MTP.
async fn upload_thumbnail(
    device: &ConnectedDevice,
    thumbnail_data: Vec<u8>,
) -> Result<String, DeviceError> {
    let storages = device
        .mtp
        .storages()
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let storage = storages
        .into_iter()
        .next()
        .ok_or_else(|| DeviceError::Usb("No storage found on device".to_string()))?;

    // Find or create system/thumbnails.
    let root_objects = storage
        .list_objects(None)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let system_handle = match root_objects
        .iter()
        .find(|o| o.is_folder() && o.filename.to_lowercase() == "system")
        .map(|o| o.handle)
    {
        Some(h) => h,
        None => storage
            .create_folder(None, "system")
            .await
            .map_err(|e| DeviceError::Usb(e.to_string()))?,
    };

    let system_children = storage
        .list_objects(Some(system_handle))
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let thumbnails_handle = match system_children
        .iter()
        .find(|o| o.is_folder() && o.filename.to_lowercase() == "thumbnails")
        .map(|o| o.handle)
    {
        Some(h) => h,
        None => storage
            .create_folder(Some(system_handle), "thumbnails")
            .await
            .map_err(|e| DeviceError::Usb(e.to_string()))?,
    };

    let uuid = Uuid::new_v4();
    let thumbnail_name = format!("thumbnail_{}_PDOC_portrait.jpg", uuid.simple());
    let size = thumbnail_data.len() as u64;
    let info = NewObjectInfo::file(&thumbnail_name, size);
    let chunk: Result<Bytes, std::io::Error> = Ok(Bytes::from(thumbnail_data));
    let data_stream = stream::iter(vec![chunk]);

    storage
        .upload(Some(thumbnails_handle), info, data_stream)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    Ok(thumbnail_name)
}

pub async fn send_book_to_kindle(
    device: &ConnectedDevice,
    book_path: &Path,
    cover: Option<&[u8]>,
) -> Result<SendResult, DeviceError> {
    let _format = validate_format(book_path, crate::kindle::KINDLE_SUPPORTED_FORMATS)?;

    let file_data = std::fs::read(book_path)?;
    let bytes_written = file_data.len() as u64;

    check_space(device, bytes_written)?;

    let filename = book_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| DeviceError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid book path",
        )))?
        .to_string();

    upload_to_documents(device, &filename, file_data).await?;

    let cover_transferred = if let Some(cover_data) = cover {
        match generate_thumbnail(cover_data) {
            Ok(thumbnail) => upload_thumbnail(device, thumbnail).await.is_ok(),
            Err(_) => false,
        }
    } else {
        false
    };

    // Return a synthetic destination path (MTP has no real fs path).
    let destination_path = std::path::PathBuf::from(format!("/documents/{}", filename));

    Ok(SendResult {
        destination_path,
        bytes_written,
        cover_transferred,
    })
}
