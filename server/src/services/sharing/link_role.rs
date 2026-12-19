use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LinkRole {
    #[default]
    Viewer,
    Commenter,
    Editor,
}

impl LinkRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Viewer => "viewer",
            Self::Commenter => "commenter",
            Self::Editor => "editor",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "commenter" => Self::Commenter,
            "editor" => Self::Editor,
            _ => Self::Viewer,
        }
    }

    pub fn can_comment(self) -> bool {
        matches!(self, Self::Commenter | Self::Editor)
    }

    pub fn can_edit(self) -> bool {
        matches!(self, Self::Editor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_round_trip() {
        for role in [LinkRole::Viewer, LinkRole::Commenter, LinkRole::Editor] {
            assert_eq!(LinkRole::parse(role.as_str()), role);
        }
        assert_eq!(LinkRole::parse("owner"), LinkRole::Viewer);
    }

    #[test]
    fn editors_can_also_comment() {
        assert!(LinkRole::Editor.can_comment());
        assert!(LinkRole::Commenter.can_comment());
        assert!(!LinkRole::Commenter.can_edit());
        assert!(!LinkRole::Viewer.can_comment());
    }
}
