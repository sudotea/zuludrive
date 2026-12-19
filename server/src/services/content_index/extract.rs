use anyhow::anyhow;

use crate::services::content_index::office;

pub const MAX_SOURCE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_PLAIN_TEXT_BYTES: u64 = 2 * 1024 * 1024;
const MAX_INDEXED_CHARACTERS: usize = 200_000;

const PLAIN_TEXT_EXTENSIONS: &[&str] = &[
    "txt", "md", "markdown", "csv", "tsv", "log", "json", "yaml", "yml", "toml", "xml", "html", "htm", "css", "js", "mjs",
    "ts", "jsx", "tsx", "svelte", "vue", "rs", "py", "go", "java", "kt", "swift", "c", "h", "cpp", "hpp", "cs", "rb",
    "php", "sh", "sql", "ini", "conf", "cfg", "tex", "rst", "srt", "vtt",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    PlainText,
    Pdf,
    WordDocument,
    Spreadsheet,
    Presentation,
    OpenDocument,
}

impl SourceKind {
    pub fn for_name(name: &str) -> Option<Self> {
        let extension = name.rsplit_once('.')?.1.to_lowercase();
        match extension.as_str() {
            "pdf" => Some(Self::Pdf),
            "docx" => Some(Self::WordDocument),
            "xlsx" => Some(Self::Spreadsheet),
            "pptx" => Some(Self::Presentation),
            "odt" | "ods" | "odp" => Some(Self::OpenDocument),
            other if PLAIN_TEXT_EXTENSIONS.contains(&other) => Some(Self::PlainText),
            _ => None,
        }
    }

    pub fn read_limit(self) -> u64 {
        match self {
            Self::PlainText => MAX_PLAIN_TEXT_BYTES,
            _ => MAX_SOURCE_BYTES,
        }
    }
}

fn limit_length(text: &str) -> String {
    let mut output = String::with_capacity(text.len().min(MAX_INDEXED_CHARACTERS * 2));
    let mut previous_was_space = false;
    for character in text.chars().filter(|character| !character.is_control() || character.is_whitespace()) {
        let is_space = character.is_whitespace();
        if is_space && previous_was_space {
            continue;
        }
        output.push(if is_space { ' ' } else { character });
        previous_was_space = is_space;
        if output.len() >= MAX_INDEXED_CHARACTERS {
            break;
        }
    }
    output.trim().to_string()
}

pub fn extract(kind: SourceKind, bytes: &[u8]) -> anyhow::Result<String> {
    let text = match kind {
        SourceKind::PlainText => String::from_utf8_lossy(bytes).into_owned(),
        SourceKind::Pdf => pdf_extract::extract_text_from_mem(bytes).map_err(|error| anyhow!("could not read the PDF: {error}"))?,
        SourceKind::WordDocument => office::word_text(bytes)?,
        SourceKind::Spreadsheet => office::spreadsheet_text(bytes)?,
        SourceKind::Presentation => office::presentation_text(bytes)?,
        SourceKind::OpenDocument => office::open_document_text(bytes)?,
    };
    Ok(limit_length(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_come_from_the_extension() {
        assert_eq!(SourceKind::for_name("Notes.MD"), Some(SourceKind::PlainText));
        assert_eq!(SourceKind::for_name("report.pdf"), Some(SourceKind::Pdf));
        assert_eq!(SourceKind::for_name("plan.docx"), Some(SourceKind::WordDocument));
        assert_eq!(SourceKind::for_name("photo.jpg"), None);
        assert_eq!(SourceKind::for_name("README"), None);
    }

    #[test]
    fn text_is_squeezed_and_capped() {
        assert_eq!(limit_length("  one \n\n two\u{0}  "), "one two");
        let long = "a".repeat(MAX_INDEXED_CHARACTERS * 2);
        assert_eq!(limit_length(&long).len(), MAX_INDEXED_CHARACTERS);
    }

    #[test]
    fn plain_text_is_read_lossily() {
        assert_eq!(extract(SourceKind::PlainText, b"caf\xc3\xa9 \xff ok").unwrap(), "caf\u{e9} \u{fffd} ok");
    }
}
