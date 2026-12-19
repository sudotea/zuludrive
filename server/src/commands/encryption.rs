use crate::clock::now_unix;
use crate::config::Config;
use crate::db::maintenance;
use crate::server::open_database;
use crate::services::storage_encryption::job::{EncryptionProgress, update_blob};
use crate::services::storage_settings;
use crate::storage::{self, encryption::keys::generate_key_text};

const PROGRESS_EVERY: u64 = 100;

pub fn generate_key() {
    println!("{}", generate_key_text());
    eprintln!(
        "Keep this key somewhere safe outside the data folder. Without it the encrypted files cannot be read. \
         Set it as ZULUDRIVE_ENCRYPTION__KEY or put it in a file named by encryption.key_file."
    );
}

pub async fn encrypt_existing(mut config: Config) -> anyhow::Result<()> {
    let database = open_database(&config).await?;
    storage_settings::apply_saved(&mut config, &database).await?;
    let store = storage::configured_store(&config)?;
    let referenced = maintenance::referenced_blob_ids(&database.reader).await;
    database.close().await;
    let mut blob_ids: Vec<String> = referenced?.into_iter().collect();
    blob_ids.sort();

    match store.keys().current() {
        Some(key) => println!("Encrypting {} stored files with key {}...", blob_ids.len(), key.id_text()),
        None => println!("No encryption key is set, so {} stored files are being decrypted...", blob_ids.len()),
    }
    let mut progress = EncryptionProgress::started(blob_ids.len() as u64, now_unix());
    for blob_id in &blob_ids {
        let result = update_blob(&store, blob_id).await;
        if let Err(error) = &result {
            eprintln!("  {blob_id}: {error:#}");
        }
        progress.record(blob_id, result);
        if progress.checked_count % PROGRESS_EVERY == 0 {
            println!("  {} of {} done", progress.checked_count, progress.total_count);
        }
    }

    let unchanged = progress.checked_count - progress.updated_count - progress.missing_count - progress.failed_count;
    println!(
        "Updated {}, already done {}, missing {}, failed {}.",
        progress.updated_count, unchanged, progress.missing_count, progress.failed_count
    );
    if progress.failed_count > 0 {
        anyhow::bail!("some files could not be updated, run the command again to retry them");
    }
    Ok(())
}
