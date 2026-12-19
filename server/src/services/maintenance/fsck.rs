use crate::clock::now_unix;
use crate::db::maintenance::{self, MissingBlobVersion};
use crate::db::Database;
use crate::storage::BlobStore;

const ORPHAN_GRACE_SECONDS: i64 = 60 * 60;
const STALE_TEMPORARY_SECONDS: i64 = 24 * 60 * 60;

#[derive(Debug, Default)]
pub struct FsckReport {
    pub stored_blob_count: usize,
    pub orphaned_blob_ids: Vec<String>,
    pub orphaned_bytes: u64,
    pub missing_versions: Vec<MissingBlobVersion>,
    pub missing_other_blob_ids: Vec<String>,
    pub stale_temporary_count: usize,
    pub removed_orphan_count: usize,
    pub removed_temporary_count: usize,
}

pub async fn run(database: &Database, blob_store: &BlobStore, repair: bool) -> anyhow::Result<FsckReport> {
    let referenced = maintenance::referenced_blob_ids(&database.reader).await?;
    let stored = blob_store.list_stored().await?;
    let now = now_unix();
    let mut report = FsckReport {
        stored_blob_count: stored.len(),
        ..FsckReport::default()
    };

    for blob in &stored {
        let is_old_enough = now - blob.modified_at > ORPHAN_GRACE_SECONDS;
        if !referenced.contains(&blob.blob_id) && is_old_enough {
            report.orphaned_bytes += blob.size_bytes;
            report.orphaned_blob_ids.push(blob.blob_id.clone());
        }
    }

    let stored_ids: std::collections::HashSet<&str> = stored.iter().map(|blob| blob.blob_id.as_str()).collect();
    for blob_id in referenced.iter().filter(|blob_id| !stored_ids.contains(blob_id.as_str())) {
        let versions = maintenance::versions_with_blob(&database.reader, blob_id).await?;
        if versions.is_empty() {
            report.missing_other_blob_ids.push(blob_id.clone());
        } else {
            report.missing_versions.extend(versions);
        }
    }

    let stale_temporary: Vec<_> = blob_store
        .list_temporary()
        .await?
        .into_iter()
        .filter(|file| now - file.modified_at > STALE_TEMPORARY_SECONDS)
        .collect();
    report.stale_temporary_count = stale_temporary.len();

    if repair {
        let still_referenced = maintenance::referenced_blob_ids(&database.reader).await?;
        for blob_id in &report.orphaned_blob_ids {
            if !still_referenced.contains(blob_id) {
                blob_store.delete(blob_id).await?;
                report.removed_orphan_count += 1;
            }
        }
        for file in stale_temporary {
            if tokio::fs::remove_file(&file.path).await.is_ok() {
                report.removed_temporary_count += 1;
            }
        }
    }

    Ok(report)
}
