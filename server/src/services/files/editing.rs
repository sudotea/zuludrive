use axum::body::Bytes;
use futures_util::Stream;

use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::files::access::{self, Access, FolderLocation};
use crate::services::files::naming::{OnConflict, WriteOutcome};
use crate::services::files::upload::{self, UploadTarget};
use crate::state::AppState;

pub const MAX_EDITABLE_BYTES: u64 = 5 * 1024 * 1024;

pub struct TextWrite<'a> {
    pub node: &'a Node,
    pub created_by: &'a str,
    pub expected_version_id: Option<&'a str>,
    pub from_public_link: bool,
}

pub async fn save_text<S, E>(
    state: &AppState,
    user: &User,
    file_id: &str,
    expected_version_id: Option<&str>,
    body: S,
) -> AppResult<Node>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let node = access::load_node(&state.database, user, file_id, Access::Edit).await?;
    let write = TextWrite {
        node: &node,
        created_by: &user.id,
        expected_version_id,
        from_public_link: false,
    };
    write_text(state, write, body).await
}

pub async fn write_text<S, E>(state: &AppState, write: TextWrite<'_>, body: S) -> AppResult<Node>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    let node = write.node;
    if !node.is_file() {
        return Err(AppError::Validation("Only files can be edited".to_string()));
    }
    if let Some(expected) = write.expected_version_id {
        if node.current_version_id.as_deref() != Some(expected) {
            return Err(AppError::Conflict(
                "Someone saved a newer version of this file while you were editing".to_string(),
            ));
        }
    }

    let location = FolderLocation::parent_of(node);
    let target = UploadTarget {
        location: &location,
        created_by: write.created_by,
        name: &node.name,
        on_conflict: OnConflict::Replace,
        declared_length: None,
        max_file_bytes: None,
        from_public_link: write.from_public_link,
    };
    let limited = futures_util::StreamExt::scan(body, 0u64, |received, chunk| {
        let result = chunk.map_err(|error| error.to_string()).and_then(|bytes| {
            *received += bytes.len() as u64;
            if *received > MAX_EDITABLE_BYTES {
                Err("The file is too big to save from the editor".to_string())
            } else {
                Ok(bytes)
            }
        });
        std::future::ready(Some(result))
    });
    let (saved, outcome) = upload::upload_into(state, target, limited).await?;
    if outcome == WriteOutcome::Skipped {
        return Err(AppError::Conflict("The file could not be saved".to_string()));
    }
    Ok(saved)
}
