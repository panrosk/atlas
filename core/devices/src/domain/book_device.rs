use super::device::{DeviceId, SyncStatus};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookDevice {
    pub book_id: Uuid,
    pub device_id: DeviceId,
    pub file_path: Option<PathBuf>,
    pub format: Option<String>,
    pub added_date: DateTime<Utc>,
    pub last_synced: Option<DateTime<Utc>>,
    pub sync_status: SyncStatus,
}

impl BookDevice {
    pub fn new(book_id: Uuid, device_id: DeviceId) -> Self {
        Self {
            book_id,
            device_id,
            file_path: None,
            format: None,
            added_date: Utc::now(),
            last_synced: None,
            sync_status: SyncStatus::Synced,
        }
    }

    pub fn with_file_path(mut self, path: PathBuf) -> Self {
        self.file_path = Some(path);
        self
    }

    pub fn with_format(mut self, format: String) -> Self {
        self.format = Some(format);
        self
    }

    pub fn mark_synced(&mut self) {
        self.last_synced = Some(Utc::now());
        self.sync_status = SyncStatus::Synced;
    }

    pub fn mark_pending(&mut self) {
        self.sync_status = SyncStatus::Pending;
    }

    pub fn mark_conflict(&mut self) {
        self.sync_status = SyncStatus::Conflict;
    }
}

impl std::fmt::Display for BookDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "BookDevice(book={}, device={}, status={})",
            self.book_id, self.device_id, self.sync_status
        )?;
        if let Some(path) = &self.file_path {
            write!(f, " path={}", path.display())?;
        }
        Ok(())
    }
}
