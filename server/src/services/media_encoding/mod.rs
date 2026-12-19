pub mod ffmpeg;

use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::Duration;

use anyhow::Context;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use tokio::sync::Semaphore;

use crate::db::media_compression::{self, CompressedVersion};
use crate::db::versions;
use crate::hex::to_hex;
use crate::services::previews::libreoffice;
use crate::state::AppState;
use ffmpeg::FfmpegInfo;

const MEDIA_TEMP_FOLDER: &str = "media";
const MIN_SAVING_PERCENT: u64 = 10;
const BYTES_PER_MEGABYTE: u64 = 1024 * 1024;
const ENCODE_TIMEOUT: Duration = Duration::from_secs(6 * 60 * 60);
const COPY_CHUNK_BYTES: usize = 1024 * 1024;
const PARALLEL_ENCODES: usize = 1;

pub struct MediaTools {
    ffmpeg: RwLock<Option<FfmpegInfo>>,
    libreoffice: RwLock<Option<String>>,
    encode_slots: Semaphore,
}

impl Default for MediaTools {
    fn default() -> Self {
        Self {
            ffmpeg: RwLock::new(None),
            libreoffice: RwLock::new(None),
            encode_slots: Semaphore::new(PARALLEL_ENCODES),
        }
    }
}

impl MediaTools {
    pub fn ffmpeg(&self) -> Option<FfmpegInfo> {
        self.ffmpeg.read().expect("media tools lock poisoned").clone()
    }

    fn set_ffmpeg(&self, info: Option<FfmpegInfo>) {
        *self.ffmpeg.write().expect("media tools lock poisoned") = info;
    }

    pub fn libreoffice(&self) -> Option<String> {
        self.libreoffice.read().expect("media tools lock poisoned").clone()
    }

    fn set_libreoffice(&self, version: Option<String>) {
        *self.libreoffice.write().expect("media tools lock poisoned") = version;
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MediaToolsStatus {
    pub ffmpeg: Option<FfmpegInfo>,
    pub libreoffice: Option<String>,
}

pub fn status(state: &AppState) -> MediaToolsStatus {
    MediaToolsStatus {
        ffmpeg: state.media_tools.ffmpeg(),
        libreoffice: state.media_tools.libreoffice(),
    }
}

fn media_temp_dir(state: &AppState) -> PathBuf {
    state.config.temp_dir().join(MEDIA_TEMP_FOLDER)
}

pub async fn detect(state: &AppState) {
    let temp_dir = media_temp_dir(state);
    let _ = tokio::fs::remove_dir_all(&temp_dir).await;
    if let Err(error) = tokio::fs::create_dir_all(&temp_dir).await {
        tracing::warn!(%error, "failed to prepare the folder for video and audio compression");
    }

    let info = ffmpeg::detect(&state.config.ffmpeg_path).await;
    match &info {
        Some(found) => tracing::info!(version = %found.version, "ffmpeg found, video and audio can be compressed"),
        None => tracing::info!("ffmpeg not found, video and audio will not be compressed"),
    }
    state.media_tools.set_ffmpeg(info);

    let libreoffice = libreoffice::detect(&state.config.libreoffice_path).await;
    match &libreoffice {
        Some(version) => tracing::info!(%version, "LibreOffice found, office files get thumbnails"),
        None => tracing::info!("LibreOffice not found, office files will not get thumbnails"),
    }
    state.media_tools.set_libreoffice(libreoffice);
}

pub fn enqueue(state: &AppState, version_id: &str, file_name: &str) {
    let settings = state.settings();
    let Some(info) = state.media_tools.ffmpeg() else {
        return;
    };
    if !settings.compress_uploaded_media || ffmpeg::plan_for(file_name, settings.media_quality, &info).is_none() {
        return;
    }
    let state = state.clone();
    let version_id = version_id.to_string();
    let file_name = file_name.to_string();
    tokio::spawn(async move {
        let Ok(_slot) = state.media_tools.encode_slots.acquire().await else {
            return;
        };
        if let Err(error) = compress_version(&state, &version_id, &file_name).await {
            tracing::warn!(file_name, error = format!("{error:#}"), "could not compress a video or audio file");
        }
    });
}

struct TempFiles {
    input: PathBuf,
    output: PathBuf,
}

impl Drop for TempFiles {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.input);
        let _ = std::fs::remove_file(&self.output);
    }
}

async fn copy_blob_to_file(state: &AppState, blob_id: &str, destination: &Path) -> anyhow::Result<()> {
    let mut reader = state.blob_store.open(blob_id, None).await?;
    let mut file = tokio::fs::File::create(destination).await?;
    tokio::io::copy(&mut reader, &mut file).await?;
    Ok(())
}

async fn store_file(state: &AppState, source: &Path) -> anyhow::Result<(String, String)> {
    let mut file = tokio::fs::File::open(source).await?;
    let mut pending = state.blob_store.begin().await?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; COPY_CHUNK_BYTES];
    loop {
        let read = match file.read(&mut buffer).await {
            Ok(read) => read,
            Err(error) => {
                state.blob_store.abort(pending).await;
                return Err(error.into());
            }
        };
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        if let Err(error) = pending.write(&buffer[..read]).await {
            state.blob_store.abort(pending).await;
            return Err(error);
        }
    }
    let blob_id = state.blob_store.commit(pending).await?;
    Ok((blob_id, to_hex(&hasher.finalize())))
}

fn is_worth_keeping(original_bytes: u64, compressed_bytes: u64) -> bool {
    compressed_bytes > 0 && compressed_bytes * 100 <= original_bytes * (100 - MIN_SAVING_PERCENT)
}

async fn compress_version(state: &AppState, version_id: &str, file_name: &str) -> anyhow::Result<()> {
    let settings = state.settings();
    let info = state.media_tools.ffmpeg().context("ffmpeg is no longer available")?;
    let Some(plan) = ffmpeg::plan_for(file_name, settings.media_quality, &info) else {
        return Ok(());
    };
    let Some(version) = media_compression::find_version_blob(&state.database.reader, version_id).await? else {
        return Ok(());
    };
    let original_bytes = version.size_bytes.max(0) as u64;
    let size_limit = settings.max_media_compress_megabytes.max(0) as u64 * BYTES_PER_MEGABYTE;
    if original_bytes == 0 || original_bytes > size_limit {
        return Ok(());
    }

    let temp_dir = media_temp_dir(state);
    tokio::fs::create_dir_all(&temp_dir).await?;
    let temp_files = TempFiles {
        input: temp_dir.join(format!("{version_id}.input")),
        output: temp_dir.join(format!("{version_id}.output")),
    };
    copy_blob_to_file(state, &version.blob_id, &temp_files.input).await?;
    ffmpeg::encode(&state.config.ffmpeg_path, &plan, &temp_files.input, &temp_files.output, ENCODE_TIMEOUT).await?;

    let compressed_bytes = tokio::fs::metadata(&temp_files.output).await?.len();
    if !is_worth_keeping(original_bytes, compressed_bytes) {
        tracing::info!(file_name, original_bytes, compressed_bytes, "kept the original, compressing did not save enough");
        return Ok(());
    }

    let (new_blob_id, sha256) = store_file(state, &temp_files.output).await?;
    let compressed = CompressedVersion {
        version_id,
        old_blob_id: &version.blob_id,
        new_blob_id: &new_blob_id,
        size_bytes: compressed_bytes as i64,
        sha256: &sha256,
    };
    let mut transaction = state.database.writer.begin().await?;
    let swapped = media_compression::swap_version_blob(&mut transaction, &compressed).await?;
    transaction.commit().await?;

    if !swapped {
        state.blob_store.delete(&new_blob_id).await?;
        return Ok(());
    }
    if !versions::blob_is_referenced(&state.database.reader, &version.blob_id).await? {
        state.blob_store.delete(&version.blob_id).await?;
    }
    tracing::info!(
        file_name,
        node_id = %version.node_id,
        original_bytes,
        compressed_bytes,
        kind = ?plan.kind,
        "compressed a video or audio file"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_savings_are_not_worth_it() {
        assert!(is_worth_keeping(1000, 900));
        assert!(!is_worth_keeping(1000, 950));
        assert!(!is_worth_keeping(1000, 1200));
        assert!(!is_worth_keeping(1000, 0));
    }
}
