use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, Row, SqlitePool};
use uuid::Uuid;

use crate::domain::book_device::BookDevice;
use crate::domain::device::{Device, DeviceId, DeviceType, SyncStatus};
use crate::repository::{BookDeviceRepository, DeviceRepository};

#[derive(FromRow)]
struct DeviceRow {
    id: String,
    name: String,
    device_type: String,
    serial_number: Option<String>,
    vendor_id: Option<i32>,
    product_id: Option<i32>,
    storage_capacity: Option<i64>,
    last_connected: Option<String>,
    created_at: String,
    updated_at: String,
}

impl TryFrom<DeviceRow> for Device {
    type Error = anyhow::Error;

    fn try_from(row: DeviceRow) -> Result<Self> {
        Ok(Device {
            id: Uuid::parse_str(&row.id).context("Invalid UUID in devices.id")?,
            name: row.name,
            device_type: serde_json::from_str(&row.device_type).context("Failed to deserialize DeviceType")?,
            serial_number: row.serial_number,
            vendor_id: row.vendor_id.map(|v| v as u16),
            product_id: row.product_id.map(|v| v as u16),
            storage_capacity: row.storage_capacity.map(|v| v as u64),
            last_connected: row
                .last_connected
                .as_ref()
                .map(|s| DateTime::parse_from_rfc3339(s))
                .transpose()
                .context("Failed to parse last_connected")?
                .map(|dt| dt.with_timezone(&Utc)),
            created_at: DateTime::parse_from_rfc3339(&row.created_at)
                .context("Failed to parse created_at")?
                .with_timezone(&Utc),
            updated_at: DateTime::parse_from_rfc3339(&row.updated_at)
                .context("Failed to parse updated_at")?
                .with_timezone(&Utc),
        })
    }
}

fn device_to_db_values(device: &Device) -> Result<(
    String,
    String,
    String,
    Option<String>,
    Option<i32>,
    Option<i32>,
    Option<i64>,
    Option<String>,
    String,
    String,
)> {
    Ok((
        device.id.to_string(),
        device.name.clone(),
        serde_json::to_string(&device.device_type)?,
        device.serial_number.clone(),
        device.vendor_id.map(|v| v as i32),
        device.product_id.map(|v| v as i32),
        device.storage_capacity.map(|v| v as i64),
        device.last_connected.as_ref().map(|d| d.to_rfc3339()),
        device.created_at.to_rfc3339(),
        device.updated_at.to_rfc3339(),
    ))
}

#[derive(FromRow)]
struct BookDeviceRow {
    book_id: String,
    device_id: String,
    file_path: Option<String>,
    format: Option<String>,
    added_date: String,
    last_synced: Option<String>,
    sync_status: String,
}

impl TryFrom<BookDeviceRow> for BookDevice {
    type Error = anyhow::Error;

    fn try_from(row: BookDeviceRow) -> Result<Self> {
        Ok(BookDevice {
            book_id: Uuid::parse_str(&row.book_id).context("Invalid UUID in book_id")?,
            device_id: Uuid::parse_str(&row.device_id).context("Invalid UUID in device_id")?,
            file_path: row.file_path.map(|p| p.into()),
            format: row.format,
            added_date: DateTime::parse_from_rfc3339(&row.added_date)
                .context("Failed to parse added_date")?
                .with_timezone(&Utc),
            last_synced: row
                .last_synced
                .as_ref()
                .map(|s| DateTime::parse_from_rfc3339(s))
                .transpose()
                .context("Failed to parse last_synced")?
                .map(|dt| dt.with_timezone(&Utc)),
            sync_status: row.sync_status.parse().map_err(|e| anyhow::anyhow!("Failed to parse sync_status: {}", e))?,
        })
    }
}

pub struct DeviceSqlite {
    pool: SqlitePool,
}

impl DeviceSqlite {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub fn with_pool(pool: &SqlitePool) -> Self {
        Self { pool: pool.clone() }
    }
}

#[async_trait]
impl DeviceRepository for DeviceSqlite {
    async fn create(&self, device: Device) -> Result<()> {
        let (id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at) = device_to_db_values(&device)?;

        sqlx::query(
            "INSERT INTO devices (id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&name)
        .bind(&device_type)
        .bind(&serial_number)
        .bind(vendor_id)
        .bind(product_id)
        .bind(storage_capacity)
        .bind(&last_connected)
        .bind(&created_at)
        .bind(&updated_at)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get(&self, id: DeviceId) -> Result<Option<Device>> {
        let row: Option<DeviceRow> = sqlx::query_as(
            "SELECT id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at
             FROM devices WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn get_by_serial(&self, serial: &str) -> Result<Option<Device>> {
        let row: Option<DeviceRow> = sqlx::query_as(
            "SELECT id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at
             FROM devices WHERE serial_number = ?",
        )
        .bind(serial)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn get_by_usb_ids(&self, vendor_id: u16, product_id: u16, name: &str) -> Result<Option<Device>> {
        let row: Option<DeviceRow> = sqlx::query_as(
            "SELECT id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at
             FROM devices WHERE vendor_id = ? AND product_id = ? AND name = ?",
        )
        .bind(vendor_id as i32)
        .bind(product_id as i32)
        .bind(name)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn list_all(&self) -> Result<Vec<Device>> {
        let rows: Vec<DeviceRow> = sqlx::query_as(
            "SELECT id, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, created_at, updated_at
             FROM devices ORDER BY last_connected DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn update(&self, id: DeviceId, device: Device) -> Result<()> {
        let (_, name, device_type, serial_number, vendor_id, product_id, storage_capacity, last_connected, _created_at, updated_at) = device_to_db_values(&device)?;

        sqlx::query(
            "UPDATE devices SET name = ?, device_type = ?, serial_number = ?, vendor_id = ?, product_id = ?, storage_capacity = ?, last_connected = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(&name)
        .bind(&device_type)
        .bind(&serial_number)
        .bind(vendor_id)
        .bind(product_id)
        .bind(storage_capacity)
        .bind(&last_connected)
        .bind(&updated_at)
        .bind(id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn delete(&self, id: DeviceId) -> Result<()> {
        sqlx::query("DELETE FROM book_devices WHERE device_id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        sqlx::query("DELETE FROM devices WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn count_total(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) as count FROM devices")
            .fetch_one(&self.pool)
            .await?;

        let count: i64 = row.get("count");
        Ok(count)
    }
}

#[async_trait]
impl BookDeviceRepository for DeviceSqlite {
    async fn add_book(&self, device_id: DeviceId, book_id: Uuid, book_device: BookDevice) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT OR REPLACE INTO book_devices (book_id, device_id, file_path, format, added_date, last_synced, sync_status)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(book_id.to_string())
        .bind(device_id.to_string())
        .bind(book_device.file_path.map(|p| p.to_string_lossy().to_string()))
        .bind(&book_device.format)
        .bind(&now)
        .bind(book_device.last_synced.map(|d| d.to_rfc3339()))
        .bind(book_device.sync_status.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn remove_book(&self, device_id: DeviceId, book_id: Uuid) -> Result<()> {
        sqlx::query("DELETE FROM book_devices WHERE device_id = ? AND book_id = ?")
            .bind(device_id.to_string())
            .bind(book_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    async fn list_books(&self, device_id: DeviceId) -> Result<Vec<BookDevice>> {
        let rows: Vec<BookDeviceRow> = sqlx::query_as(
            "SELECT book_id, device_id, file_path, format, added_date, last_synced, sync_status
             FROM book_devices WHERE device_id = ?",
        )
        .bind(device_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn list_devices_for_book(&self, book_id: Uuid) -> Result<Vec<BookDevice>> {
        let rows: Vec<BookDeviceRow> = sqlx::query_as(
            "SELECT book_id, device_id, file_path, format, added_date, last_synced, sync_status
             FROM book_devices WHERE book_id = ?",
        )
        .bind(book_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(|r| r.try_into()).collect()
    }

    async fn has_book(&self, device_id: DeviceId, book_id: Uuid) -> Result<bool> {
        let row = sqlx::query(
            "SELECT COUNT(*) as count FROM book_devices WHERE device_id = ? AND book_id = ?",
        )
        .bind(device_id.to_string())
        .bind(book_id.to_string())
        .fetch_one(&self.pool)
        .await?;

        let count: i64 = row.get("count");
        Ok(count > 0)
    }

    async fn get_book_device(&self, device_id: DeviceId, book_id: Uuid) -> Result<Option<BookDevice>> {
        let row: Option<BookDeviceRow> = sqlx::query_as(
            "SELECT book_id, device_id, file_path, format, added_date, last_synced, sync_status
             FROM book_devices WHERE device_id = ? AND book_id = ?",
        )
        .bind(device_id.to_string())
        .bind(book_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| r.try_into()).transpose()?)
    }

    async fn update_sync_status(&self, device_id: DeviceId, book_id: Uuid, status: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "UPDATE book_devices SET sync_status = ?, last_synced = ? WHERE device_id = ? AND book_id = ?",
        )
        .bind(status)
        .bind(&now)
        .bind(device_id.to_string())
        .bind(book_id.to_string())
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::init::create_in_memory_database;

    async fn setup_repo() -> DeviceSqlite {
        let pool = create_in_memory_database().await.expect("Failed to create database");
        DeviceSqlite::new(pool)
    }

    #[tokio::test]
    async fn test_create_device() {
        let repo = setup_repo().await;
        let device = Device::new("Test Kindle".to_string(), DeviceType::KindlePaperwhite)
            .with_serial("B0123456789".to_string());

        repo.create(device.clone()).await.expect("Failed to create device");

        let retrieved = repo.get(device.id).await.expect("Failed to get device");
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.name, "Test Kindle");
        assert_eq!(retrieved.serial_number, Some("B0123456789".to_string()));
    }

    #[tokio::test]
    async fn test_get_by_serial() {
        let repo = setup_repo().await;
        let device = Device::new("Test Kindle".to_string(), DeviceType::Kindle)
            .with_serial("ABC123".to_string());

        repo.create(device).await.expect("Failed to create device");

        let found = repo.get_by_serial("ABC123").await.expect("Failed to get by serial");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Test Kindle");
    }

    #[tokio::test]
    async fn test_get_by_usb_ids() {
        let repo = setup_repo().await;
        let device = Device::new("My Device".to_string(), DeviceType::Kindle)
            .with_usb_ids(0x1949, 0x0002);

        repo.create(device.clone()).await.expect("Failed to create device");

        let found = repo.get_by_usb_ids(0x1949, 0x0002, "My Device").await.expect("Failed to get by USB IDs");
        assert!(found.is_some());
    }

    #[tokio::test]
    async fn test_list_all() {
        let repo = setup_repo().await;

        let device1 = Device::new("Kindle 1".to_string(), DeviceType::Kindle);
        let device2 = Device::new("Kindle 2".to_string(), DeviceType::KindlePaperwhite);

        repo.create(device1).await.expect("Failed to create device1");
        repo.create(device2).await.expect("Failed to create device2");

        let devices = repo.list_all().await.expect("Failed to list devices");
        assert_eq!(devices.len(), 2);
    }

    #[tokio::test]
    async fn test_update_device() {
        let repo = setup_repo().await;
        let mut device = Device::new("Old Name".to_string(), DeviceType::Kindle);

        repo.create(device.clone()).await.expect("Failed to create device");

        device.name = "New Name".to_string();
        repo.update(device.id, device.clone()).await.expect("Failed to update device");

        let updated = repo.get(device.id).await.expect("Failed to get device").unwrap();
        assert_eq!(updated.name, "New Name");
    }

    #[tokio::test]
    async fn test_delete_device() {
        let repo = setup_repo().await;
        let device = Device::new("To Delete".to_string(), DeviceType::Kindle);

        repo.create(device.clone()).await.expect("Failed to create device");
        repo.delete(device.id).await.expect("Failed to delete device");

        let deleted = repo.get(device.id).await.expect("Failed to get device");
        assert!(deleted.is_none());
    }

    #[tokio::test]
    async fn test_add_book_to_device() {
        let repo = setup_repo().await;
        let device = Device::new("Kindle".to_string(), DeviceType::Kindle);
        let book_id = Uuid::new_v4();

        repo.create(device.clone()).await.expect("Failed to create device");

        let book_device = BookDevice::new(book_id, device.id)
            .with_format("mobi".to_string());

        repo.add_book(device.id, book_id, book_device).await.expect("Failed to add book");

        let has_book = repo.has_book(device.id, book_id).await.expect("Failed to check book");
        assert!(has_book);
    }

    #[tokio::test]
    async fn test_remove_book_from_device() {
        let repo = setup_repo().await;
        let device = Device::new("Kindle".to_string(), DeviceType::Kindle);
        let book_id = Uuid::new_v4();

        repo.create(device.clone()).await.expect("Failed to create device");

        let book_device = BookDevice::new(book_id, device.id);
        repo.add_book(device.id, book_id, book_device).await.expect("Failed to add book");

        repo.remove_book(device.id, book_id).await.expect("Failed to remove book");

        let has_book = repo.has_book(device.id, book_id).await.expect("Failed to check book");
        assert!(!has_book);
    }

    #[tokio::test]
    async fn test_list_books_on_device() {
        let repo = setup_repo().await;
        let device = Device::new("Kindle".to_string(), DeviceType::Kindle);
        let book_id1 = Uuid::new_v4();
        let book_id2 = Uuid::new_v4();

        repo.create(device.clone()).await.expect("Failed to create device");

        repo.add_book(device.id, book_id1, BookDevice::new(book_id1, device.id)).await.expect("Failed to add book1");
        repo.add_book(device.id, book_id2, BookDevice::new(book_id2, device.id)).await.expect("Failed to add book2");

        let books = repo.list_books(device.id).await.expect("Failed to list books");
        assert_eq!(books.len(), 2);
    }

    #[tokio::test]
    async fn test_list_devices_for_book() {
        let repo = setup_repo().await;
        let device1 = Device::new("Kindle 1".to_string(), DeviceType::Kindle);
        let device2 = Device::new("Kindle 2".to_string(), DeviceType::KindlePaperwhite);
        let book_id = Uuid::new_v4();

        repo.create(device1.clone()).await.expect("Failed to create device1");
        repo.create(device2.clone()).await.expect("Failed to create device2");

        repo.add_book(device1.id, book_id, BookDevice::new(book_id, device1.id)).await.expect("Failed to add book to device1");
        repo.add_book(device2.id, book_id, BookDevice::new(book_id, device2.id)).await.expect("Failed to add book to device2");

        let devices = repo.list_devices_for_book(book_id).await.expect("Failed to list devices");
        assert_eq!(devices.len(), 2);
    }

    #[tokio::test]
    async fn test_update_sync_status() {
        let repo = setup_repo().await;
        let device = Device::new("Kindle".to_string(), DeviceType::Kindle);
        let book_id = Uuid::new_v4();

        repo.create(device.clone()).await.expect("Failed to create device");

        let book_device = BookDevice::new(book_id, device.id);
        repo.add_book(device.id, book_id, book_device).await.expect("Failed to add book");

        repo.update_sync_status(device.id, book_id, "pending").await.expect("Failed to update sync status");

        let bd = repo.get_book_device(device.id, book_id).await.expect("Failed to get book device").unwrap();
        assert_eq!(bd.sync_status, SyncStatus::Pending);
    }

    #[tokio::test]
    async fn test_cascade_delete_book_devices() {
        let repo = setup_repo().await;
        let device = Device::new("Kindle".to_string(), DeviceType::Kindle);
        let book_id = Uuid::new_v4();

        repo.create(device.clone()).await.expect("Failed to create device");

        let book_device = BookDevice::new(book_id, device.id);
        repo.add_book(device.id, book_id, book_device).await.expect("Failed to add book");

        repo.delete(device.id).await.expect("Failed to delete device");

        let devices_for_book = repo.list_devices_for_book(book_id).await.expect("Failed to list devices");
        assert!(devices_for_book.is_empty());
    }
}
