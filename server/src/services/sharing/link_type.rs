use serde::{Deserialize, Serialize};

use crate::services::sharing::link_role::LinkRole;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinkType {
    View,
    Download,
    UploadOnly,
    UploadAndView,
}

impl LinkType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Download => "download",
            Self::UploadOnly => "upload_only",
            Self::UploadAndView => "upload_and_view",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "view" => Some(Self::View),
            "download" => Some(Self::Download),
            "upload_only" => Some(Self::UploadOnly),
            "upload_and_view" => Some(Self::UploadAndView),
            _ => None,
        }
    }

    pub fn allows_browsing(self) -> bool {
        !matches!(self, Self::UploadOnly)
    }

    pub fn allows_download(self) -> bool {
        matches!(self, Self::Download)
    }

    pub fn allows_upload(self) -> bool {
        matches!(self, Self::UploadOnly | Self::UploadAndView)
    }

    pub fn needs_folder(self) -> bool {
        self.allows_upload()
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LinkPermissions {
    pub link_type: LinkType,
    pub link_role: LinkRole,
    pub can_browse: bool,
    pub can_download: bool,
    pub can_upload: bool,
    pub can_comment: bool,
    pub can_edit: bool,
}

impl LinkPermissions {
    pub fn new(link_type: LinkType, link_role: LinkRole) -> Self {
        Self {
            link_type,
            link_role,
            can_browse: link_type.allows_browsing(),
            can_download: link_type.allows_download(),
            can_upload: link_type.allows_upload(),
            can_comment: link_role.can_comment(),
            can_edit: link_role.can_edit(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_types_round_trip() {
        for link_type in [LinkType::View, LinkType::Download, LinkType::UploadOnly, LinkType::UploadAndView] {
            assert_eq!(LinkType::parse(link_type.as_str()), Some(link_type));
        }
        assert_eq!(LinkType::parse("admin"), None);
    }

    #[test]
    fn permissions_follow_link_type() {
        assert!(LinkType::Download.allows_download());
        assert!(!LinkType::View.allows_download());
        assert!(!LinkType::UploadOnly.allows_browsing());
        assert!(LinkType::UploadAndView.allows_upload());
        assert!(LinkType::UploadOnly.needs_folder());
        assert!(!LinkType::Download.needs_folder());
    }
}
