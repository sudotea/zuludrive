#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortField {
    #[default]
    Relevance,
    Name,
    Modified,
    Created,
    Size,
    Type,
}

impl SortField {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "relevance" => Some(Self::Relevance),
            "name" => Some(Self::Name),
            "modified" => Some(Self::Modified),
            "created" => Some(Self::Created),
            "size" => Some(Self::Size),
            "type" => Some(Self::Type),
            _ => None,
        }
    }

    pub fn descending_by_default(self) -> bool {
        matches!(self, Self::Modified | Self::Created | Self::Size)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OwnerScope {
    #[default]
    Me,
    Anyone,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Range {
    pub min: Option<i64>,
    pub max: Option<i64>,
}

impl Range {
    pub fn is_set(&self) -> bool {
        self.min.is_some() || self.max.is_some()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchQuery {
    pub words: Vec<String>,
    pub content_words: Vec<String>,
    pub excluded_words: Vec<String>,
    pub categories: Vec<String>,
    pub folders_only: bool,
    pub files_only: bool,
    pub extensions: Vec<String>,
    pub size: Range,
    pub modified: Range,
    pub created: Range,
    pub opened: Range,
    pub starred: bool,
    pub shared: bool,
    pub trashed: bool,
    pub has_versions: bool,
    pub tags: Vec<String>,
    pub folder: Option<String>,
    pub owner: OwnerScope,
    pub sort: SortField,
    pub descending: Option<bool>,
}

impl SearchQuery {
    pub fn is_empty(&self) -> bool {
        *self == Self { sort: self.sort, descending: self.descending, owner: self.owner, ..Self::default() }
    }

    pub fn is_descending(&self) -> bool {
        self.descending.unwrap_or_else(|| self.sort.descending_by_default())
    }
}
