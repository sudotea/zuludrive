use std::fmt::Display;
use std::path::PathBuf;

use axum::body::Bytes;
use futures_util::Stream;

use serde_json::json;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::db::nodes::{self, ChildPosition};
use crate::error::AppError;
use crate::ids::new_id;
use crate::models::node::{Node, Owner};
use crate::models::user::User;
use crate::services::activity::{self, actions as activity_actions};
use crate::services::files::access::{FolderLocation, NodeRef};
use crate::services::files::changes::{self, NodeChanges};
use crate::services::files::copy::{self, CopyRequest};
use crate::services::files::folders;
use crate::services::files::locks;
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::trash;
use crate::services::files::upload::{self, UploadTarget};
use crate::remote_access::paths;
use crate::state::AppState;
use crate::storage::ByteRange;

const LIST_PAGE_SIZE: i64 = 1000;

#[derive(Debug)]
pub enum FsError {
    NotFound,
    PermissionDenied,
    AlreadyExists,
    Failure(String),
}

impl From<AppError> for FsError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::NotFound => Self::NotFound,
            AppError::Forbidden(_) | AppError::Unauthorized | AppError::Locked => Self::PermissionDenied,
            AppError::NameTaken(_) | AppError::Conflict(_) => Self::AlreadyExists,
            other => Self::Failure(other.to_string()),
        }
    }
}

impl From<sqlx::Error> for FsError {
    fn from(error: sqlx::Error) -> Self {
        Self::Failure(error.to_string())
    }
}

impl From<std::io::Error> for FsError {
    fn from(error: std::io::Error) -> Self {
        Self::Failure(error.to_string())
    }
}

impl From<anyhow::Error> for FsError {
    fn from(error: anyhow::Error) -> Self {
        Self::Failure(error.to_string())
    }
}

pub type FsResult<T> = Result<T, FsError>;

pub enum Entry {
    Root,
    Item(Node),
}

pub struct PendingWrite {
    pub temp_path: PathBuf,
    pub file: File,
    pub location: FolderLocation,
    pub name: String,
}

pub struct Drive {
    pub state: AppState,
    pub user: User,
    pub via: &'static str,
}

impl Drive {
    fn owner(&self) -> Owner {
        Owner::User(self.user.id.clone())
    }

    pub async fn lookup(&self, segments: &[String]) -> FsResult<Entry> {
        let mut current: Option<Node> = None;
        for name in segments {
            let parent_id = current.as_ref().map(|node| node.id.clone());
            if current.as_ref().is_some_and(|node| !node.is_folder()) {
                return Err(FsError::NotFound);
            }
            let child = nodes::find_live_child(&self.state.database.reader, &self.owner(), parent_id.as_deref(), name)
                .await?
                .filter(|child| !child.is_encrypted_folder)
                .ok_or(FsError::NotFound)?;
            current = Some(child);
        }
        Ok(current.map_or(Entry::Root, Entry::Item))
    }

    pub async fn folder_location(&self, segments: &[String]) -> FsResult<FolderLocation> {
        match self.lookup(segments).await? {
            Entry::Root => Ok(FolderLocation::user_root(&self.user)),
            Entry::Item(node) if node.is_folder() => Ok(FolderLocation {
                owner: node.owner(),
                parent_id: Some(node.id),
            }),
            Entry::Item(_) => Err(FsError::NotFound),
        }
    }

    pub async fn list(&self, segments: &[String]) -> FsResult<Vec<Node>> {
        let location = self.folder_location(segments).await?;
        if let Some(folder_id) = location.parent_id.as_deref() {
            locks::ensure_unlocked(&self.state.database, &self.user, folder_id).await?;
        }
        let mut items = Vec::new();
        let mut after: Option<ChildPosition> = None;
        loop {
            let page = nodes::list_children(
                &self.state.database.reader,
                &location.owner,
                location.parent_id.as_deref(),
                after.as_ref(),
                LIST_PAGE_SIZE,
            )
            .await?;
            let is_last_page = (page.len() as i64) < LIST_PAGE_SIZE;
            after = page.last().map(|node| ChildPosition {
                kind: node.kind.clone(),
                name: node.name.clone(),
                id: node.id.clone(),
            });
            items.extend(page.into_iter().filter(|node| !node.is_encrypted_folder));
            if is_last_page {
                return Ok(items);
            }
        }
    }

    fn parent_reference(location: &FolderLocation) -> NodeRef {
        match (&location.parent_id, &location.owner) {
            (Some(parent_id), _) => NodeRef::Node(parent_id.clone()),
            (None, Owner::Group(group_id)) => NodeRef::GroupRoot(group_id.clone()),
            (None, Owner::User(_)) => NodeRef::Root,
        }
    }

    pub async fn make_folder(&self, segments: &[String]) -> FsResult<()> {
        let (parent, name) = paths::split_last(segments).ok_or(FsError::AlreadyExists)?;
        let location = self.folder_location(parent).await?;
        let (folder, _) = folders::create_folder(
            &self.state.database,
            &self.user,
            &Self::parent_reference(&location),
            name,
            OnConflict::Fail,
        )
        .await?;
        activity::record(&self.state, &folder, Some(&self.user.id), activity_actions::CREATED_FOLDER, json!({ "via": self.via })).await;
        Ok(())
    }

    pub async fn trash(&self, segments: &[String], expect_folder: bool) -> FsResult<()> {
        let Entry::Item(node) = self.lookup(segments).await? else {
            return Err(FsError::PermissionDenied);
        };
        if node.is_folder() != expect_folder {
            return Err(FsError::Failure("wrong kind of item".to_string()));
        }
        let trashed = trash::move_to_trash(&self.state.database, &self.user, &node.id).await?;
        activity::record(&self.state, &trashed, Some(&self.user.id), activity_actions::TRASHED, json!({ "via": self.via })).await;
        Ok(())
    }

    pub async fn rename(&self, from: &[String], to: &[String]) -> FsResult<()> {
        let Entry::Item(node) = self.lookup(from).await? else {
            return Err(FsError::PermissionDenied);
        };
        let (target_parent, target_name) = paths::split_last(to).ok_or(FsError::PermissionDenied)?;
        let location = self.folder_location(target_parent).await?;
        let changes = NodeChanges {
            name: Some(target_name.to_string()),
            parent: Some(Self::parent_reference(&location)),
            on_conflict: OnConflict::Fail,
        };
        let moved = changes::update_node(&self.state.database, &self.user, &node.id, changes, &self.state.settings().blocked_file_extensions).await?;
        if node.parent_id != moved.parent_id {
            activity::folder_changed(&self.state, node.parent_id.as_deref(), node.owner_user_id.as_deref());
        }
        let action = if node.parent_id != moved.parent_id { activity_actions::MOVED } else { activity_actions::RENAMED };
        activity::record(&self.state, &moved, Some(&self.user.id), action, json!({ "from": node.name, "via": self.via })).await;
        Ok(())
    }

    pub async fn copy(&self, from: &[String], to: &[String]) -> FsResult<Node> {
        let Entry::Item(node) = self.lookup(from).await? else {
            return Err(FsError::PermissionDenied);
        };
        let (target_parent, target_name) = paths::split_last(to).ok_or(FsError::PermissionDenied)?;
        let location = self.folder_location(target_parent).await?;
        let request = CopyRequest {
            target: Self::parent_reference(&location),
            name: Some(target_name.to_string()),
            on_conflict: OnConflict::Fail,
        };
        let (copied, _) = copy::copy_node(&self.state.database, &self.user, &node.id, request, &self.state.settings().blocked_file_extensions).await?;
        activity::record(&self.state, &copied, Some(&self.user.id), activity_actions::COPIED, json!({ "from": node.name, "via": self.via })).await;
        Ok(copied)
    }

    pub async fn write_stream<S, E>(&self, segments: &[String], body: S, declared_length: Option<u64>) -> FsResult<(Node, WriteOutcome)>
    where
        S: Stream<Item = Result<Bytes, E>>,
        E: Display,
    {
        let (parent, name) = paths::split_last(segments).ok_or(FsError::PermissionDenied)?;
        let location = self.folder_location(parent).await?;
        let target = UploadTarget {
            location: &location,
            created_by: &self.user.id,
            name,
            on_conflict: OnConflict::Replace,
            declared_length,
            max_file_bytes: None,
            from_public_link: false,
        };
        let (node, outcome) = upload::upload_into(&self.state, target, body).await?;
        let action = match outcome {
            WriteOutcome::Created => activity_actions::UPLOADED,
            _ => activity_actions::UPLOADED_NEW_VERSION,
        };
        activity::record(&self.state, &node, Some(&self.user.id), action, json!({ "via": self.via })).await;
        Ok((node, outcome))
    }

    pub async fn read(&self, node: &Node, offset: u64, length: u32) -> FsResult<Vec<u8>> {
        let size = node.size_bytes.max(0) as u64;
        if offset >= size || length == 0 {
            return Ok(Vec::new());
        }
        locks::ensure_unlocked(&self.state.database, &self.user, &node.id).await?;
        let version_id = node.current_version_id.as_deref().ok_or(FsError::NotFound)?;
        let version = crate::db::versions::find_for_node(&self.state.database.reader, &node.id, version_id)
            .await?
            .ok_or(FsError::NotFound)?;
        let end_inclusive = (offset + length as u64).min(size) - 1;
        let mut reader = self
            .state
            .blob_store
            .open(&version.blob_id, Some(ByteRange { start: offset, end_inclusive }))
            .await?;
        let mut bytes = Vec::with_capacity((end_inclusive - offset + 1) as usize);
        reader.read_to_end(&mut bytes).await?;
        Ok(bytes)
    }

    pub async fn start_write(&self, segments: &[String], keep_existing: bool) -> FsResult<PendingWrite> {
        let (parent, name) = paths::split_last(segments).ok_or(FsError::PermissionDenied)?;
        let location = self.folder_location(parent).await?;
        let temp_path = self.state.config.temp_dir().join(format!("{}-{}.part", self.via, new_id()));
        let mut file = File::create(&temp_path).await?;

        if keep_existing {
            if let Ok(Entry::Item(existing)) = self.lookup(segments).await {
                if existing.is_file() && existing.size_bytes > 0 {
                    let contents = self.read(&existing, 0, existing.size_bytes as u32).await?;
                    file.write_all(&contents).await?;
                }
            }
        }

        Ok(PendingWrite {
            temp_path,
            file,
            location,
            name: name.to_string(),
        })
    }

    pub async fn finish_write(&self, pending: PendingWrite) -> FsResult<()> {
        let PendingWrite { temp_path, mut file, location, name } = pending;
        file.flush().await?;
        drop(file);

        let result = async {
            let reader = File::open(&temp_path).await?;
            let target = UploadTarget {
                location: &location,
                created_by: &self.user.id,
                name: &name,
                on_conflict: OnConflict::Replace,
                declared_length: None,
                max_file_bytes: None,
                from_public_link: false,
            };
            let (node, outcome) = upload::upload_into(&self.state, target, ReaderStream::new(reader)).await?;
            let action = match outcome {
                WriteOutcome::Created => activity_actions::UPLOADED,
                _ => activity_actions::UPLOADED_NEW_VERSION,
            };
            activity::record(&self.state, &node, Some(&self.user.id), action, json!({ "via": self.via })).await;
            Ok::<(), FsError>(())
        }
        .await;

        if let Err(error) = tokio::fs::remove_file(&temp_path).await {
            tracing::warn!(%error, via = self.via, "failed to remove an upload temp file");
        }
        result
    }
}
