use crate::cli::StorageTarget;
use crate::config::{Config, StorageKind};
use crate::db::maintenance;
use crate::server::open_database;
use crate::services::storage_settings;
use crate::storage::{self, copy::copy_blob};

const PROGRESS_EVERY: usize = 100;

#[derive(Default)]
struct MigrationSummary {
    copied: usize,
    already_there: usize,
    missing_at_source: usize,
}

pub async fn migrate(mut config: Config, to: StorageTarget) -> anyhow::Result<()> {
    let (source_kind, target_kind) = match to {
        StorageTarget::Local => (StorageKind::S3, StorageKind::Local),
        StorageTarget::S3 => (StorageKind::Local, StorageKind::S3),
    };
    let database = open_database(&config).await?;
    storage_settings::apply_saved(&mut config, &database).await?;
    let source = storage::store_of_kind(&config, source_kind)?;
    let target = storage::store_of_kind(&config, target_kind)?;
    target.check_writable().await?;

    let referenced = maintenance::referenced_blob_ids(&database.reader).await;
    database.close().await;
    let referenced = referenced?;

    println!(
        "Copying {} stored files from {} to {}...",
        referenced.len(),
        source.label(),
        target.label()
    );
    let mut summary = MigrationSummary::default();
    for (index, blob_id) in referenced.iter().enumerate() {
        if target.exists(blob_id).await? {
            summary.already_there += 1;
        } else if !source.exists(blob_id).await? {
            summary.missing_at_source += 1;
        } else {
            copy_blob(&source, &target, blob_id).await?;
            summary.copied += 1;
        }
        if (index + 1) % PROGRESS_EVERY == 0 {
            println!("  {} of {} done", index + 1, referenced.len());
        }
    }

    println!(
        "Copied {}, already there {}, missing at the source {}.",
        summary.copied, summary.already_there, summary.missing_at_source
    );
    println!(
        "Set storage.kind = \"{}\" in the config (or ZULUDRIVE_STORAGE__KIND) and restart the server. \
         The old copies are kept until you delete them yourself.",
        match target_kind {
            StorageKind::Local => "local",
            StorageKind::S3 => "s3",
        }
    );
    Ok(())
}
