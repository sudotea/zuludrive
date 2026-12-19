use axum::body::Bytes;
use futures_util::Stream;

use crate::db::users;
use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::version::FileVersion;
use crate::services::files::access::{self, Access};
use crate::services::files::editing::{self, MAX_EDITABLE_BYTES, TextWrite};
use crate::services::sharing::public::{self, SharedAccess};
use crate::state::AppState;

pub async fn text_version(state: &AppState, access: &SharedAccess) -> AppResult<(Node, FileVersion)> {
    let (file, version) = public::file_version(&state.database, access, &access.root.id).await?;
    if u64::try_from(version.size_bytes).unwrap_or(u64::MAX) > MAX_EDITABLE_BYTES {
        return Err(AppError::Validation("This file is too big to open in the editor".to_string()));
    }
    Ok((file, version))
}

pub async fn save_text<S, E>(
    state: &AppState,
    access: &SharedAccess,
    expected_version_id: Option<&str>,
    body: S,
) -> AppResult<Node>
where
    S: Stream<Item = Result<Bytes, E>>,
    E: std::fmt::Display,
{
    if !access.root.is_file() || !access.link_role.can_edit() {
        return Err(AppError::Forbidden("This link cannot edit the file".to_string()));
    }

    let creator = users::find_by_id(&state.database.reader, &access.share.created_by)
        .await?
        .ok_or(AppError::NotFound)?;
    let creator_can_edit = access::has_access(&state.database, &creator, &access.root, Access::Edit).await?;
    if creator.is_disabled() || !creator_can_edit {
        return Err(AppError::Forbidden(
            "The person who shared this link can no longer edit the file".to_string(),
        ));
    }

    let write = TextWrite {
        node: &access.root,
        created_by: &creator.id,
        expected_version_id,
        from_public_link: true,
    };
    editing::write_text(state, write, body).await
}
