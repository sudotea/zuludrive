use serde::{Deserialize, Serialize};

use crate::db::nodes::PhotoFilter;
use crate::db::{Database, nodes};
use crate::error::{AppError, AppResult};
use crate::models::node::NodeView;
use crate::models::user::User;
use crate::services::files::collections::{keep_visible, to_views};

const PHOTOS_PAGE_SIZE: usize = 120;
const CURSOR_SEPARATOR: char = ':';

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PhotoKind {
    #[default]
    All,
    Photos,
    Videos,
}

impl PhotoKind {
    fn category(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Photos => Some("image"),
            Self::Videos => Some("video"),
        }
    }
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PhotoPage {
    pub items: Vec<NodeView>,
    pub next_cursor: Option<String>,
}

fn parse_cursor(cursor: &str) -> AppResult<(i64, &str)> {
    let invalid = || AppError::Validation("The page cursor is not valid".to_string());
    let (time, id) = cursor.split_once(CURSOR_SEPARATOR).ok_or_else(invalid)?;
    Ok((time.parse().map_err(|_| invalid())?, id))
}

pub async fn page(
    database: &Database,
    user: &User,
    kind: PhotoKind,
    starred_only: bool,
    cursor: Option<&str>,
) -> AppResult<PhotoPage> {
    let before = cursor.map(parse_cursor).transpose()?;
    let filter = PhotoFilter {
        category: kind.category(),
        starred_only,
    };
    let candidates = nodes::list_photos(&database.reader, &user.id, &filter, before, PHOTOS_PAGE_SIZE as i64).await?;
    let next_cursor = (candidates.len() == PHOTOS_PAGE_SIZE)
        .then(|| candidates.last().map(|node| format!("{}{CURSOR_SEPARATOR}{}", node.created_at, node.id)))
        .flatten();
    let visible = keep_visible(database, user, candidates, PHOTOS_PAGE_SIZE).await?;
    Ok(PhotoPage {
        items: to_views(database, user, &visible).await?,
        next_cursor,
    })
}
