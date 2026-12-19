use serde::Serialize;
use tokio::io::AsyncReadExt;

use crate::error::{AppError, AppResult};
use crate::models::version::FileVersion;
use crate::services::previews::blob_reader::RangedBlobReader;
use crate::services::previews::packed_listing::{self, PackedFormat};
use crate::services::previews::zip_listing::{
    self, ArchiveEntry, EndRecord, MAX_DIRECTORY_BYTES, TAIL_LENGTH, ZIP64_END_RECORD_LENGTH,
};
use crate::storage::{BlobStore, ByteRange};

const MAX_LISTED_ENTRIES: usize = 5_000;
const MAX_STREAMED_BYTES: u64 = 1024 * 1024 * 1024;
const ZIP_EXTENSIONS: &[&str] = &["zip", "jar", "apk", "epub", "cbz"];

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ArchiveContents {
    pub entries: Vec<ArchiveEntry>,
    pub total_entries: u64,
    pub is_truncated: bool,
}

fn unreadable() -> AppError {
    AppError::Validation("This archive could not be read".to_string())
}

fn is_zip(file_name: &str) -> bool {
    let extension = file_name.rsplit('.').next().unwrap_or_default().to_lowercase();
    file_name.contains('.') && ZIP_EXTENSIONS.contains(&extension.as_str())
}

async fn list_packed(blob_store: &BlobStore, format: PackedFormat, version: &FileVersion) -> AppResult<ArchiveContents> {
    let reader = RangedBlobReader::new(
        blob_store.clone(),
        version.blob_id.clone(),
        version.size_bytes.max(0) as u64,
        tokio::runtime::Handle::current(),
    );
    let listing = tokio::task::spawn_blocking(move || {
        packed_listing::list(format, reader, MAX_LISTED_ENTRIES, MAX_STREAMED_BYTES)
    })
    .await
    .map_err(|_| unreadable())?
    .map_err(|error| {
        tracing::debug!(error = format!("{error:#}"), "could not list an archive");
        unreadable()
    })?;
    Ok(ArchiveContents {
        is_truncated: (listing.entries.len() as u64) < listing.total_entries,
        total_entries: listing.total_entries,
        entries: listing.entries,
    })
}

async fn read_range(blob_store: &BlobStore, blob_id: &str, start: u64, length: u64) -> AppResult<Vec<u8>> {
    if length == 0 {
        return Ok(Vec::new());
    }
    let range = ByteRange {
        start,
        end_inclusive: start + length - 1,
    };
    let mut reader = blob_store.open(blob_id, Some(range)).await?;
    let mut bytes = Vec::with_capacity(length as usize);
    reader.read_to_end(&mut bytes).await?;
    Ok(bytes)
}

pub async fn list(blob_store: &BlobStore, file_name: &str, version: &FileVersion) -> AppResult<ArchiveContents> {
    if let Some(format) = PackedFormat::for_name(file_name) {
        return list_packed(blob_store, format, version).await;
    }
    if !is_zip(file_name) {
        return Err(AppError::Validation("Only zip, tar and 7z archives can be listed".to_string()));
    }
    let file_size = version.size_bytes.max(0) as u64;
    let tail_length = TAIL_LENGTH.min(file_size);
    let tail = read_range(blob_store, &version.blob_id, file_size - tail_length, tail_length).await?;

    let location = match zip_listing::parse_end_record(&tail).map_err(|_| unreadable())? {
        EndRecord::Classic(location) => location,
        EndRecord::Zip64 { record_offset } => {
            if record_offset + ZIP64_END_RECORD_LENGTH > file_size {
                return Err(unreadable());
            }
            let record = read_range(blob_store, &version.blob_id, record_offset, ZIP64_END_RECORD_LENGTH).await?;
            zip_listing::parse_zip64_end_record(&record).map_err(|_| unreadable())?
        }
    };

    if location.offset + location.length > file_size {
        return Err(unreadable());
    }
    let directory_length = location.length.min(MAX_DIRECTORY_BYTES);
    let directory = read_range(blob_store, &version.blob_id, location.offset, directory_length).await?;
    let entries = zip_listing::parse_directory(&directory, MAX_LISTED_ENTRIES).map_err(|_| unreadable())?;

    Ok(ArchiveContents {
        is_truncated: (entries.len() as u64) < location.entry_count,
        total_entries: location.entry_count,
        entries,
    })
}
