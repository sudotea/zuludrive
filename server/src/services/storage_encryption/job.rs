use std::sync::Mutex;

use serde::Serialize;

use crate::storage::BlobStore;
use crate::storage::copy::copy_blob;

pub enum BlobOutcome {
    AlreadyCurrent,
    Updated,
    Missing,
}

#[derive(Debug, Clone, Default, Serialize, utoipa::ToSchema)]
pub struct EncryptionProgress {
    pub is_running: bool,
    pub total_count: u64,
    pub checked_count: u64,
    pub updated_count: u64,
    pub missing_count: u64,
    pub failed_count: u64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub last_error: Option<String>,
}

impl EncryptionProgress {
    pub fn started(total_count: u64, started_at: i64) -> Self {
        Self {
            is_running: true,
            total_count,
            started_at: Some(started_at),
            ..Self::default()
        }
    }

    pub fn record(&mut self, blob_id: &str, result: anyhow::Result<BlobOutcome>) {
        self.checked_count += 1;
        match result {
            Ok(BlobOutcome::AlreadyCurrent) => {}
            Ok(BlobOutcome::Updated) => self.updated_count += 1,
            Ok(BlobOutcome::Missing) => self.missing_count += 1,
            Err(error) => {
                self.failed_count += 1;
                self.last_error = Some(format!("{blob_id}: {error:#}"));
            }
        }
    }

    pub fn finish(&mut self, finished_at: i64) {
        self.is_running = false;
        self.finished_at = Some(finished_at);
    }
}

#[derive(Default)]
pub struct EncryptionJob {
    progress: Mutex<EncryptionProgress>,
}

impl EncryptionJob {
    pub fn snapshot(&self) -> EncryptionProgress {
        self.progress.lock().expect("encryption progress lock poisoned").clone()
    }

    pub fn try_start(&self, started_at: i64) -> bool {
        let mut progress = self.progress.lock().expect("encryption progress lock poisoned");
        if progress.is_running {
            return false;
        }
        *progress = EncryptionProgress::started(0, started_at);
        true
    }

    pub fn update(&self, change: impl FnOnce(&mut EncryptionProgress)) {
        change(&mut self.progress.lock().expect("encryption progress lock poisoned"));
    }
}

pub async fn update_blob(store: &BlobStore, blob_id: &str) -> anyhow::Result<BlobOutcome> {
    if !store.exists(blob_id).await? {
        return Ok(BlobOutcome::Missing);
    }
    let protection = store.protection(blob_id).await?;
    if store.is_up_to_date(protection) {
        return Ok(BlobOutcome::AlreadyCurrent);
    }
    copy_blob(store, store, blob_id).await?;
    Ok(BlobOutcome::Updated)
}
