use anyhow::Result;
use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::book_device::BookDevice;
use crate::domain::device::{Device, DeviceId};

pub mod init;
pub mod local_db;

pub use init::{create_file_database, create_in_memory_database, init_database};
pub use local_db::DeviceSqlite;

#[async_trait]
pub trait DeviceRepository: Send + Sync {
    async fn create(&self, device: Device) -> Result<()>;
    async fn get(&self, id: DeviceId) -> Result<Option<Device>>;
    async fn get_by_serial(&self, serial: &str) -> Result<Option<Device>>;
    async fn get_by_usb_ids(&self, vendor_id: u16, product_id: u16, name: &str) -> Result<Option<Device>>;
    async fn list_all(&self) -> Result<Vec<Device>>;
    async fn update(&self, id: DeviceId, device: Device) -> Result<()>;
    async fn delete(&self, id: DeviceId) -> Result<()>;
    async fn count_total(&self) -> Result<i64>;
}

#[async_trait]
pub trait BookDeviceRepository: Send + Sync {
    async fn add_book(&self, device_id: DeviceId, book_id: Uuid, book_device: BookDevice) -> Result<()>;
    async fn remove_book(&self, device_id: DeviceId, book_id: Uuid) -> Result<()>;
    async fn list_books(&self, device_id: DeviceId) -> Result<Vec<BookDevice>>;
    async fn list_devices_for_book(&self, book_id: Uuid) -> Result<Vec<BookDevice>>;
    async fn has_book(&self, device_id: DeviceId, book_id: Uuid) -> Result<bool>;
    async fn get_book_device(&self, device_id: DeviceId, book_id: Uuid) -> Result<Option<BookDevice>>;
    async fn update_sync_status(&self, device_id: DeviceId, book_id: Uuid, status: &str) -> Result<()>;
}
