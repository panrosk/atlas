use crate::device::ConnectedDevice;
use crate::domain::device::{Device, DeviceType};
use crate::error::DeviceError;
use crate::repository::DeviceRepository;
use mtp_rs::mtp::MtpDevice;

/// Open the first connected MTP device that looks like a Kindle.
pub async fn detect_kindle() -> Result<Option<ConnectedDevice>, DeviceError> {
    // List all MTP devices and find a Kindle by VID/PID or name.
    let all = MtpDevice::list_devices().map_err(|e| DeviceError::Usb(e.to_string()))?;

    let kindle_info = all.into_iter().find(|d| {
        crate::kindle::is_kindle_device(
            d.vendor_id,
            d.product_id,
            d.manufacturer.as_deref().unwrap_or(""),
            d.product.as_deref().unwrap_or(""),
        )
    });

    let info = match kindle_info {
        Some(i) => i,
        None => return Ok(None),
    };

    let mtp = MtpDevice::open_by_location(info.location_id)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let device_info = mtp.device_info();
    let serial = Some(device_info.serial_number.clone()).filter(|s| !s.is_empty());
    let available_space = get_available_space(&mtp).await;
    let name = format!("{} {}", device_info.manufacturer, device_info.model).trim().to_string();

    Ok(Some(ConnectedDevice { mtp, name, serial, available_space }))
}

/// Open all connected MTP devices.
pub async fn list_connected_devices() -> Result<Vec<ConnectedDevice>, DeviceError> {
    match detect_kindle().await? {
        Some(d) => Ok(vec![d]),
        None => Ok(vec![]),
    }
}

async fn get_available_space(mtp: &MtpDevice) -> u64 {
    mtp.storages()
        .await
        .ok()
        .and_then(|storages| storages.into_iter().next())
        .map(|s| s.info().free_space_bytes)
        .unwrap_or(0)
}

pub async fn register_device<R: DeviceRepository>(
    repo: &R,
    connected: &ConnectedDevice,
    vendor_id: u16,
    product_id: u16,
) -> Result<Device, DeviceError> {
    let device_type = DeviceType::from_vendor_product(vendor_id, product_id);

    if let Some(serial) = &connected.serial {
        if let Some(mut existing) = repo.get_by_serial(serial).await.map_err(|e| DeviceError::Database(e.to_string()))? {
            existing.touch_connected();
            repo.update(existing.id, existing.clone()).await.map_err(|e| DeviceError::Database(e.to_string()))?;
            return Ok(existing);
        }
    }

    let name = if connected.name.is_empty() {
        format!("{}", device_type)
    } else {
        connected.name.clone()
    };

    if let Some(existing) = repo
        .get_by_usb_ids(vendor_id, product_id, &name)
        .await
        .map_err(|e| DeviceError::Database(e.to_string()))?
    {
        let mut existing = existing;
        existing.touch_connected();
        repo.update(existing.id, existing.clone()).await.map_err(|e| DeviceError::Database(e.to_string()))?;
        return Ok(existing);
    }

    let mut device = Device::new(name, device_type)
        .with_usb_ids(vendor_id, product_id)
        .with_storage(connected.available_space);

    if let Some(serial) = &connected.serial {
        device = device.with_serial(serial.clone());
    }

    device.touch_connected();

    repo.create(device.clone()).await.map_err(|e| DeviceError::Database(e.to_string()))?;

    Ok(device)
}

pub async fn sync_connected_devices<R: DeviceRepository>(
    repo: &R,
) -> Result<Vec<Device>, DeviceError> {
    let all = MtpDevice::list_devices().map_err(|e| DeviceError::Usb(e.to_string()))?;

    let kindle_info = all.into_iter().find(|d| {
        crate::kindle::is_kindle_device(
            d.vendor_id,
            d.product_id,
            d.manufacturer.as_deref().unwrap_or(""),
            d.product.as_deref().unwrap_or(""),
        )
    });

    let info = match kindle_info {
        Some(i) => i,
        None => return Ok(vec![]),
    };

    let mtp = MtpDevice::open_by_location(info.location_id)
        .await
        .map_err(|e| DeviceError::Usb(e.to_string()))?;

    let device_info = mtp.device_info();
    let serial = Some(device_info.serial_number.clone()).filter(|s| !s.is_empty());
    let available_space = get_available_space(&mtp).await;
    let name = format!("{} {}", device_info.manufacturer, device_info.model).trim().to_string();

    let connected = ConnectedDevice { mtp, name, serial, available_space };
    let device = register_device(repo, &connected, info.vendor_id, info.product_id).await?;
    Ok(vec![device])
}
