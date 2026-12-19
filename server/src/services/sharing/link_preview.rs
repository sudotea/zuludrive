use crate::auth::tokens::hash_token;
use crate::clock::now_unix;
use crate::db::{nodes, shares, users};
use crate::state::AppState;

const BYTE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
const BYTES_PER_UNIT: f64 = 1024.0;

pub struct LinkPreview {
    pub title: String,
    pub description: String,
}

fn readable_size(bytes: i64) -> String {
    let mut value = bytes.max(0) as f64;
    let mut unit_index = 0;
    while value >= BYTES_PER_UNIT && unit_index < BYTE_UNITS.len() - 1 {
        value /= BYTES_PER_UNIT;
        unit_index += 1;
    }
    if unit_index == 0 {
        format!("{value} B")
    } else {
        format!("{value:.1} {}", BYTE_UNITS[unit_index])
    }
}

fn generic(site_name: &str) -> LinkPreview {
    LinkPreview {
        title: format!("Shared link - {site_name}"),
        description: format!("Files shared with you on {site_name}."),
    }
}

fn protected(site_name: &str) -> LinkPreview {
    LinkPreview {
        title: format!("Protected link - {site_name}"),
        description: "This shared link needs a password to open.".to_string(),
    }
}

pub async fn for_token(state: &AppState, token: &str) -> LinkPreview {
    let site_name = state.settings().site_name;
    let Ok(Some(share)) = shares::find_active_by_token_hash(&state.database.reader, &hash_token(token)).await else {
        return generic(&site_name);
    };
    if share.expires_at.is_some_and(|expires_at| expires_at <= now_unix()) {
        return generic(&site_name);
    }
    if share.password_hash.is_some() {
        return protected(&site_name);
    }
    let Ok(Some(node)) = nodes::find_by_id(&state.database.reader, &share.node_id).await else {
        return generic(&site_name);
    };
    if node.is_trashed() {
        return generic(&site_name);
    }

    let sharer = users::find_by_id(&state.database.reader, &share.created_by)
        .await
        .ok()
        .flatten()
        .map(|user| user.display_name)
        .unwrap_or_else(|| "someone".to_string());
    let description = if node.is_file() {
        format!("{}, shared by {sharer} on {site_name}.", readable_size(node.size_bytes))
    } else {
        format!("Folder shared by {sharer} on {site_name}.")
    };

    LinkPreview {
        title: format!("{} - {site_name}", node.name),
        description,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_readable() {
        assert_eq!(readable_size(512), "512 B");
        assert_eq!(readable_size(1536), "1.5 KB");
        assert_eq!(readable_size(5 * 1024 * 1024), "5.0 MB");
    }
}
