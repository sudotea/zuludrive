use std::io::{Cursor, Write};

use axum::body::Bytes;
use serde::Deserialize;
use serde_json::json;
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::error::{AppError, AppResult};
use crate::models::node::Node;
use crate::models::user::User;
use crate::services::activity::{self, actions as activity_actions};
use crate::services::files::access::{self, Access, NodeRef};
use crate::services::files::naming::OnConflict;
use crate::services::files::upload::{self, UploadTarget};
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BlankKind {
    Document,
    Spreadsheet,
    Presentation,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct NewBlankDocument {
    pub parent: String,
    pub kind: BlankKind,
    #[serde(default)]
    pub name: Option<String>,
}

struct Part {
    path: &'static str,
    contents: &'static str,
}

const DOCUMENT_PARTS: &[Part] = &[
    Part { path: "[Content_Types].xml", contents: include_str!("../../../templates/office/docx/content_types.xml") },
    Part { path: "_rels/.rels", contents: include_str!("../../../templates/office/docx/package.rels") },
    Part { path: "word/document.xml", contents: include_str!("../../../templates/office/docx/document.xml") },
];

const SPREADSHEET_PARTS: &[Part] = &[
    Part { path: "[Content_Types].xml", contents: include_str!("../../../templates/office/xlsx/content_types.xml") },
    Part { path: "_rels/.rels", contents: include_str!("../../../templates/office/xlsx/package.rels") },
    Part { path: "xl/workbook.xml", contents: include_str!("../../../templates/office/xlsx/workbook.xml") },
    Part { path: "xl/_rels/workbook.xml.rels", contents: include_str!("../../../templates/office/xlsx/workbook.xml.rels") },
    Part { path: "xl/worksheets/sheet1.xml", contents: include_str!("../../../templates/office/xlsx/sheet1.xml") },
    Part { path: "xl/styles.xml", contents: include_str!("../../../templates/office/xlsx/styles.xml") },
];

const PRESENTATION_PARTS: &[Part] = &[
    Part { path: "[Content_Types].xml", contents: include_str!("../../../templates/office/pptx/content_types.xml") },
    Part { path: "_rels/.rels", contents: include_str!("../../../templates/office/pptx/package.rels") },
    Part { path: "ppt/presentation.xml", contents: include_str!("../../../templates/office/pptx/presentation.xml") },
    Part { path: "ppt/_rels/presentation.xml.rels", contents: include_str!("../../../templates/office/pptx/presentation.xml.rels") },
    Part { path: "ppt/slideMasters/slideMaster1.xml", contents: include_str!("../../../templates/office/pptx/slideMaster1.xml") },
    Part { path: "ppt/slideMasters/_rels/slideMaster1.xml.rels", contents: include_str!("../../../templates/office/pptx/slideMaster1.xml.rels") },
    Part { path: "ppt/slideLayouts/slideLayout1.xml", contents: include_str!("../../../templates/office/pptx/slideLayout1.xml") },
    Part { path: "ppt/slideLayouts/_rels/slideLayout1.xml.rels", contents: include_str!("../../../templates/office/pptx/slideLayout1.xml.rels") },
    Part { path: "ppt/slides/slide1.xml", contents: include_str!("../../../templates/office/pptx/slide1.xml") },
    Part { path: "ppt/slides/_rels/slide1.xml.rels", contents: include_str!("../../../templates/office/pptx/slide1.xml.rels") },
    Part { path: "ppt/theme/theme1.xml", contents: include_str!("../../../templates/office/pptx/theme1.xml") },
];

impl BlankKind {
    fn extension(self) -> &'static str {
        match self {
            Self::Document => "docx",
            Self::Spreadsheet => "xlsx",
            Self::Presentation => "pptx",
        }
    }

    fn default_name(self) -> &'static str {
        match self {
            Self::Document => "Untitled document",
            Self::Spreadsheet => "Untitled spreadsheet",
            Self::Presentation => "Untitled presentation",
        }
    }

    fn parts(self) -> &'static [Part] {
        match self {
            Self::Document => DOCUMENT_PARTS,
            Self::Spreadsheet => SPREADSHEET_PARTS,
            Self::Presentation => PRESENTATION_PARTS,
        }
    }
}

pub fn build(kind: BlankKind) -> anyhow::Result<Vec<u8>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for part in kind.parts() {
        archive.start_file(part.path, options)?;
        archive.write_all(part.contents.as_bytes())?;
    }
    Ok(archive.finish()?.into_inner())
}

fn file_name(kind: BlankKind, requested: Option<&str>) -> String {
    let base = requested.map(str::trim).filter(|name| !name.is_empty()).unwrap_or(kind.default_name());
    let suffix = format!(".{}", kind.extension());
    if base.to_lowercase().ends_with(&suffix) {
        base.to_string()
    } else {
        format!("{base}{suffix}")
    }
}

pub async fn create(state: &AppState, user: &User, request: NewBlankDocument) -> AppResult<Node> {
    let parent = NodeRef::parse(&request.parent)?;
    let location = access::resolve_folder(&state.database, user, &parent, Access::Edit).await?;
    let name = file_name(request.kind, request.name.as_deref());
    let contents = build(request.kind).map_err(AppError::Internal)?;
    let target = UploadTarget {
        location: &location,
        created_by: &user.id,
        name: &name,
        on_conflict: OnConflict::KeepBoth,
        declared_length: Some(contents.len() as u64),
        max_file_bytes: None,
        from_public_link: false,
    };
    let body = futures_util::stream::once(async move { Ok::<Bytes, std::io::Error>(Bytes::from(contents)) });
    let (node, _) = upload::upload_into(state, target, body).await?;
    activity::record(state, &node, Some(&user.id), activity_actions::UPLOADED, json!({ "blank": request.kind.extension() })).await;
    Ok(node)
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    #[test]
    fn blank_files_hold_their_main_part() {
        for (kind, main_part) in [
            (BlankKind::Document, "word/document.xml"),
            (BlankKind::Spreadsheet, "xl/workbook.xml"),
            (BlankKind::Presentation, "ppt/presentation.xml"),
        ] {
            let bytes = build(kind).unwrap();
            let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
            assert_eq!(archive.file_names().next(), Some("[Content_Types].xml"));
            let mut contents = String::new();
            archive.by_name(main_part).unwrap().read_to_string(&mut contents).unwrap();
            assert!(contents.contains("<?xml"));
        }
    }

    #[test]
    fn names_get_the_right_extension() {
        assert_eq!(file_name(BlankKind::Document, None), "Untitled document.docx");
        assert_eq!(file_name(BlankKind::Spreadsheet, Some("Budget")), "Budget.xlsx");
        assert_eq!(file_name(BlankKind::Presentation, Some("Deck.PPTX")), "Deck.PPTX");
    }
}
