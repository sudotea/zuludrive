pub const FOLDER: &str = "folder";

const DOCUMENT_EXTENSIONS: &[&str] = &["doc", "docx", "odt", "rtf", "pages"];
const SPREADSHEET_EXTENSIONS: &[&str] = &["xls", "xlsx", "ods", "csv", "tsv", "numbers"];
const PRESENTATION_EXTENSIONS: &[&str] = &["ppt", "pptx", "odp", "key"];
const ARCHIVE_EXTENSIONS: &[&str] = &["zip", "tar", "gz", "tgz", "bz2", "xz", "7z", "rar", "zst"];
const TEXT_EXTENSIONS: &[&str] = &["txt", "md", "markdown", "log", "ini", "cfg", "conf"];
const CODE_EXTENSIONS: &[&str] = &[
    "rs", "js", "mjs", "ts", "jsx", "tsx", "py", "go", "java", "kt", "swift", "c", "h", "cpp", "hpp",
    "cs", "rb", "php", "sh", "bash", "zsh", "ps1", "svelte", "vue", "html", "htm", "css", "scss",
    "json", "yaml", "yml", "toml", "xml", "sql", "lua", "dart", "zig",
];

pub fn categorize(name: &str, mime: &str) -> &'static str {
    let extension = file_extension(name);

    if extension == "pdf" {
        return "pdf";
    }
    if extension == "excalidraw" {
        return "drawing";
    }

    let extension_groups: [(&[&str], &'static str); 6] = [
        (DOCUMENT_EXTENSIONS, "document"),
        (SPREADSHEET_EXTENSIONS, "spreadsheet"),
        (PRESENTATION_EXTENSIONS, "presentation"),
        (ARCHIVE_EXTENSIONS, "archive"),
        (CODE_EXTENSIONS, "code"),
        (TEXT_EXTENSIONS, "text"),
    ];

    for (extensions, category) in extension_groups {
        if extensions.contains(&extension.as_str()) {
            return category;
        }
    }

    match mime.split('/').next().unwrap_or_default() {
        "image" => "image",
        "video" => "video",
        "audio" => "audio",
        "text" => "text",
        _ => "other",
    }
}

fn file_extension(name: &str) -> String {
    name.rsplit_once('.')
        .filter(|(stem, _)| !stem.is_empty())
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_come_from_extension_then_mime() {
        assert_eq!(categorize("report.PDF", "application/pdf"), "pdf");
        assert_eq!(categorize("sketch.excalidraw", "application/octet-stream"), "drawing");
        assert_eq!(categorize("budget.xlsx", "application/octet-stream"), "spreadsheet");
        assert_eq!(categorize("main.rs", "text/x-rust"), "code");
        assert_eq!(categorize("photo.jpg", "image/jpeg"), "image");
        assert_eq!(categorize("clip.mp4", "video/mp4"), "video");
        assert_eq!(categorize(".bashrc", "application/octet-stream"), "other");
        assert_eq!(categorize("unknown", "application/octet-stream"), "other");
    }
}
