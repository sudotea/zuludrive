use std::collections::{HashMap, HashSet};

use async_zip::tokio::write::ZipFileWriter;
use async_zip::{Compression, ZipEntryBuilder};
use axum::body::Body;
use tokio::io::DuplexStream;
use tokio_util::compat::TokioAsyncReadCompatExt;
use tokio_util::io::ReaderStream;

use crate::db::nodes::ChildPosition;
use crate::db::{Database, nodes, versions};
use crate::error::{AppError, AppResult};
use crate::models::node::{Node, Owner};
use crate::models::user::User;
use crate::services::files::{encryption, locks};
use crate::services::files::access::{self, Access};
use crate::storage::BlobStore;

const MULTI_ITEM_ARCHIVE_NAME: &str = "ZuluDrive.zip";
const WHOLE_DRIVE_ARCHIVE_NAME: &str = "My Drive.zip";
const ROOT_PAGE_SIZE: i64 = 1000;
const MAX_SELECTED_ITEMS: usize = 1000;
const ARCHIVE_BUFFER_BYTES: usize = 256 * 1024;

pub struct ArchiveEntry {
    pub path: String,
    pub blob_id: Option<String>,
}

pub struct ArchivePlan {
    pub file_name: String,
    pub entries: Vec<ArchiveEntry>,
}

pub async fn plan_archive(database: &Database, user: &User, node_ids: &[String]) -> AppResult<ArchivePlan> {
    check_selection_size(node_ids)?;

    let mut selected_nodes = Vec::with_capacity(node_ids.len());
    for node_id in node_ids {
        let node = access::load_node(database, user, node_id, Access::View).await?;
        if locks::has_locked_content(database, user, &node.id).await? {
            return Err(AppError::Locked);
        }
        encryption::ensure_not_encrypted(database, &node.id).await?;
        selected_nodes.push(node);
    }

    plan_for_nodes(database, &selected_nodes).await
}

pub async fn plan_whole_drive(database: &Database, user: &User) -> AppResult<ArchivePlan> {
    let owner = Owner::User(user.id.clone());
    let mut top_level = Vec::new();
    let mut after: Option<ChildPosition> = None;
    loop {
        let page = nodes::list_children(&database.reader, &owner, None, after.as_ref(), ROOT_PAGE_SIZE).await?;
        let is_last_page = (page.len() as i64) < ROOT_PAGE_SIZE;
        after = page.last().map(|node| ChildPosition {
            kind: node.kind.clone(),
            name: node.name.clone(),
            id: node.id.clone(),
        });
        top_level.extend(page);
        if is_last_page {
            break;
        }
    }
    let mut unlocked_top_level = Vec::with_capacity(top_level.len());
    for node in top_level {
        let is_readable = !locks::has_locked_content(database, user, &node.id).await?
            && encryption::ensure_not_encrypted(database, &node.id).await.is_ok();
        if is_readable {
            unlocked_top_level.push(node);
        }
    }
    let top_level = unlocked_top_level;
    if top_level.is_empty() {
        return Err(AppError::Validation("Your drive is empty".to_string()));
    }
    let mut plan = plan_for_nodes(database, &top_level).await?;
    plan.file_name = WHOLE_DRIVE_ARCHIVE_NAME.to_string();
    Ok(plan)
}

pub fn check_selection_size(node_ids: &[String]) -> AppResult<()> {
    if node_ids.is_empty() {
        return Err(AppError::Validation("Select at least one item".to_string()));
    }
    if node_ids.len() > MAX_SELECTED_ITEMS {
        return Err(AppError::Validation(format!(
            "Select at most {MAX_SELECTED_ITEMS} items"
        )));
    }
    Ok(())
}

pub async fn plan_for_nodes(database: &Database, selected_nodes: &[Node]) -> AppResult<ArchivePlan> {
    let file_name = match selected_nodes {
        [single] => format!("{}.zip", single.name),
        _ => MULTI_ITEM_ARCHIVE_NAME.to_string(),
    };

    let mut entries = Vec::new();
    let mut used_top_names = HashSet::new();

    for node in selected_nodes {
        let top_name = unique_top_name(&node.name, &mut used_top_names);
        if node.is_folder() {
            append_folder(database, node, top_name, &mut entries).await?;
        } else if let Some(entry) = file_entry(database, node, top_name).await? {
            entries.push(entry);
        }
    }

    Ok(ArchivePlan { file_name, entries })
}

async fn append_folder(
    database: &Database,
    folder: &Node,
    folder_path: String,
    entries: &mut Vec<ArchiveEntry>,
) -> AppResult<()> {
    let subtree = nodes::subtree(&database.reader, &folder.id).await?;
    let mut folder_paths: HashMap<String, String> = HashMap::new();

    entries.push(ArchiveEntry {
        path: format!("{folder_path}/"),
        blob_id: None,
    });
    folder_paths.insert(folder.id.clone(), folder_path);

    for node in subtree.iter().filter(|node| node.id != folder.id && !node.is_trashed()) {
        let Some(parent_path) = node
            .parent_id
            .as_ref()
            .and_then(|parent_id| folder_paths.get(parent_id))
            .cloned()
        else {
            continue;
        };

        let path = format!("{parent_path}/{}", node.name);
        if node.is_folder() {
            entries.push(ArchiveEntry {
                path: format!("{path}/"),
                blob_id: None,
            });
            folder_paths.insert(node.id.clone(), path);
        } else if let Some(entry) = file_entry(database, node, path).await? {
            entries.push(entry);
        }
    }

    Ok(())
}

async fn file_entry(database: &Database, file: &Node, path: String) -> AppResult<Option<ArchiveEntry>> {
    let Some(version_id) = &file.current_version_id else {
        return Ok(None);
    };

    let version = versions::find_for_node(&database.reader, &file.id, version_id).await?;
    Ok(version.map(|version| ArchiveEntry {
        path,
        blob_id: Some(version.blob_id),
    }))
}

fn unique_top_name(name: &str, used_names: &mut HashSet<String>) -> String {
    let mut candidate = name.to_string();
    let mut number = 1;
    while !used_names.insert(candidate.clone()) {
        candidate = format!("{name} ({number})");
        number += 1;
    }
    candidate
}

pub fn stream_archive(blob_store: BlobStore, entries: Vec<ArchiveEntry>) -> Body {
    let (writer, reader) = tokio::io::duplex(ARCHIVE_BUFFER_BYTES);

    tokio::spawn(async move {
        if let Err(error) = write_archive(&blob_store, entries, writer).await {
            tracing::warn!(error = ?error, "archive download stopped");
        }
    });

    Body::from_stream(ReaderStream::new(reader))
}

async fn write_archive(
    blob_store: &BlobStore,
    entries: Vec<ArchiveEntry>,
    output: DuplexStream,
) -> anyhow::Result<()> {
    let mut zip_writer = ZipFileWriter::with_tokio(output);

    for entry in entries {
        let builder = ZipEntryBuilder::new(entry.path.into(), Compression::Stored);

        match entry.blob_id {
            None => {
                zip_writer.write_entry_whole(builder, &[]).await?;
            }
            Some(blob_id) => {
                let blob_reader = blob_store.open(&blob_id, None).await?;
                let mut entry_writer = zip_writer.write_entry_stream(builder).await?;
                futures_util::io::copy(blob_reader.compat(), &mut entry_writer).await?;
                entry_writer.close().await?;
            }
        }
    }

    zip_writer.close().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_top_names_get_numbers() {
        let mut used_names = HashSet::new();
        assert_eq!(unique_top_name("photos", &mut used_names), "photos");
        assert_eq!(unique_top_name("photos", &mut used_names), "photos (1)");
        assert_eq!(unique_top_name("photos", &mut used_names), "photos (2)");
    }
}
