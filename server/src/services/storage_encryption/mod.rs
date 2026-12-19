pub mod job;

use std::path::Path;

use serde::Serialize;

use crate::clock::now_unix;
use crate::db::maintenance;
use crate::error::{AppError, AppResult};
use crate::services::storage_encryption::job::{EncryptionProgress, update_blob};
use crate::state::AppState;
use crate::storage::encryption::keys::{KeyRing, KeySource};

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct EncryptionStatus {
    pub is_enabled: bool,
    pub key_id: Option<String>,
    pub key_location: Option<String>,
    pub key_in_data_folder: bool,
    pub previous_key_count: usize,
    pub progress: EncryptionProgress,
}

pub fn is_inside_folder(path: &Path, folder: &Path) -> bool {
    match (std::path::absolute(path), std::path::absolute(folder)) {
        (Ok(path), Ok(folder)) => path.starts_with(folder),
        _ => false,
    }
}

pub fn log_startup(keys: &KeyRing, data_dir: &Path) {
    let Some(current) = keys.current() else {
        if keys.previous_count() > 0 {
            tracing::info!("new files are stored without encryption, older keys are kept to read encrypted files");
        }
        return;
    };
    tracing::info!(key_id = %current.id_text(), "new files are stored encrypted");
    if let Some(KeySource::File(path)) = keys.source() {
        if is_inside_folder(path, data_dir) {
            tracing::warn!(
                path = %path.display(),
                "the encryption key file is inside the data folder, so anyone who copies the data folder can read the files"
            );
        }
    }
}

pub fn status(state: &AppState) -> EncryptionStatus {
    let keys = state.blob_store.keys();
    let (key_location, key_in_data_folder) = match keys.source() {
        Some(KeySource::Setting) => (Some("encryption.key setting".to_string()), false),
        Some(KeySource::File(path)) => (
            Some(path.display().to_string()),
            is_inside_folder(path, &state.config.data_dir),
        ),
        None => (None, false),
    };
    EncryptionStatus {
        is_enabled: keys.current().is_some(),
        key_id: keys.current().map(|key| key.id_text()),
        key_location,
        key_in_data_folder,
        previous_key_count: keys.previous_count(),
        progress: state.encryption_job.snapshot(),
    }
}

pub fn start(state: &AppState) -> AppResult<()> {
    if !state.encryption_job.try_start(now_unix()) {
        return Err(AppError::Conflict("Existing files are already being updated".to_string()));
    }
    let state = state.clone();
    tokio::spawn(async move {
        let job = &state.encryption_job;
        match maintenance::referenced_blob_ids(&state.database.reader).await {
            Ok(blob_ids) => {
                let mut blob_ids: Vec<String> = blob_ids.into_iter().collect();
                blob_ids.sort();
                job.update(|progress| progress.total_count = blob_ids.len() as u64);
                for blob_id in blob_ids {
                    let result = update_blob(&state.blob_store, &blob_id).await;
                    if let Err(error) = &result {
                        tracing::warn!(%blob_id, error = ?error, "failed to update the encryption of a stored file");
                    }
                    job.update(|progress| progress.record(&blob_id, result));
                }
            }
            Err(error) => job.update(|progress| progress.last_error = Some(error.to_string())),
        }
        job.update(|progress| progress.finish(now_unix()));
        tracing::info!("finished updating the encryption of stored files");
    });
    Ok(())
}
