use std::path::Path;

use crate::config::Config;
use crate::search;
use crate::server::open_database;
use crate::storage;
use crate::services::maintenance::{backup as backup_service, fsck as fsck_service};
use crate::services::storage_settings;

const BYTES_PER_MEGABYTE: f64 = 1024.0 * 1024.0;
const MAX_LISTED_PROBLEMS: usize = 20;

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / BYTES_PER_MEGABYTE)
}

pub async fn fsck(mut config: Config, repair: bool) -> anyhow::Result<()> {
    let database = open_database(&config).await?;
    storage_settings::apply_saved(&mut config, &database).await?;
    let blob_store = storage::configured_store(&config)?;
    let report = fsck_service::run(&database, &blob_store, repair).await;
    database.close().await;
    let report = report?;

    println!("Stored files checked: {}", report.stored_blob_count);
    println!(
        "Unused stored files: {} ({})",
        report.orphaned_blob_ids.len(),
        megabytes(report.orphaned_bytes)
    );
    println!("Old unfinished uploads: {}", report.stale_temporary_count);

    let missing_count = report.missing_versions.len() + report.missing_other_blob_ids.len();
    println!("Missing stored files: {missing_count}");
    for version in report.missing_versions.iter().take(MAX_LISTED_PROBLEMS) {
        println!("  {} (file {}, version {})", version.node_name, version.node_id, version.version_id);
    }
    for blob_id in report.missing_other_blob_ids.iter().take(MAX_LISTED_PROBLEMS) {
        println!("  preview or profile photo {blob_id}");
    }

    if repair {
        println!(
            "Removed {} unused files and {} old unfinished uploads.",
            report.removed_orphan_count, report.removed_temporary_count
        );
    } else if !report.orphaned_blob_ids.is_empty() || report.stale_temporary_count > 0 {
        println!("Run again with --repair to remove unused files and old unfinished uploads.");
    }
    if missing_count > 0 {
        println!("Missing files cannot be repaired automatically. Restore them from a backup.");
    }
    Ok(())
}

pub async fn backup(mut config: Config, destination: &Path, include_files: bool) -> anyhow::Result<()> {
    let database = open_database(&config).await?;
    storage_settings::apply_saved(&mut config, &database).await?;
    let summary = backup_service::create(&config, &database, destination, include_files).await;
    database.close().await;
    let summary = summary?;

    let uses_postgres = config.database.postgres_url().is_some();
    let copied = if uses_postgres { "the secret key" } else { "the database" };
    println!("Backup written to {}", summary.directory.display());
    if include_files {
        println!(
            "Copied {copied} and {} stored files ({}).",
            summary.files.file_count,
            megabytes(summary.files.byte_count)
        );
    } else {
        println!("Copied {copied} only.");
    }
    if uses_postgres {
        println!("The PostgreSQL database is not part of this backup. Back it up with pg_dump.");
    }
    println!("Keep the backup private: it contains the server secret key.");
    Ok(())
}

pub async fn restore(config: Config, backup_directory: &Path, replace_existing: bool) -> anyhow::Result<()> {
    let summary = backup_service::restore(&config, backup_directory, replace_existing).await?;
    let restored = if config.database.postgres_url().is_some() { "the secret key" } else { "the database" };
    println!(
        "Restored {restored} and {} stored files ({}) into {}.",
        summary.file_count,
        megabytes(summary.byte_count),
        config.data_dir.display()
    );
    println!("Start the server to use the restored data.");
    Ok(())
}

pub async fn rebuild_search_index(config: Config) -> anyhow::Result<()> {
    let database = open_database(&config).await?;
    let result = search::index::rebuild(&database).await;
    database.close().await;
    result?;
    println!("Rebuilt the search index.");
    Ok(())
}
