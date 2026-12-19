use crate::http::percent_encode;

const SAFE_INLINE_PREFIXES: &[&str] = &["image/", "video/", "audio/"];
const SAFE_INLINE_TYPES: &[&str] = &["application/pdf", "text/plain"];
const SVG_TYPE: &str = "image/svg+xml";
pub const SANDBOXED_SVG_POLICY: &str =
    "default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:; sandbox";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispositionKind {
    Inline,
    Attachment,
}

impl DispositionKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Attachment => "attachment",
        }
    }
}

fn essence(mime: &str) -> String {
    mime.split(';').next().unwrap_or_default().trim().to_ascii_lowercase()
}

pub fn is_svg(mime: &str) -> bool {
    essence(mime) == SVG_TYPE
}

pub fn is_safe_inline(mime: &str) -> bool {
    let essence = essence(mime);
    SAFE_INLINE_TYPES.contains(&essence.as_str())
        || SAFE_INLINE_PREFIXES.iter().any(|prefix| essence.starts_with(prefix))
}

pub fn content_disposition(kind: DispositionKind, filename: &str) -> String {
    format!(
        "{}; filename=\"{}\"; filename*=UTF-8''{}",
        kind.as_str(),
        ascii_fallback(filename),
        percent_encode(filename)
    )
}

fn ascii_fallback(filename: &str) -> String {
    filename
        .chars()
        .map(|character| {
            let is_plain = (character.is_ascii_graphic() || character == ' ')
                && character != '"'
                && character != '\\';
            if is_plain { character } else { '_' }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_names_are_kept() {
        assert_eq!(
            content_disposition(DispositionKind::Attachment, "report.pdf"),
            "attachment; filename=\"report.pdf\"; filename*=UTF-8''report.pdf"
        );
    }

    #[test]
    fn unicode_and_quotes_are_encoded() {
        let header = content_disposition(DispositionKind::Inline, "caf\u{e9} \"q\".txt");
        assert_eq!(
            header,
            "inline; filename=\"caf_ _q_.txt\"; filename*=UTF-8''caf%C3%A9%20%22q%22.txt"
        );
    }

    #[test]
    fn scriptable_types_are_never_inline() {
        assert!(is_safe_inline("image/png"));
        assert!(is_safe_inline("application/pdf"));
        assert!(is_svg("image/svg+xml; charset=utf-8"));
        assert!(!is_safe_inline("text/html"));
        assert!(!is_safe_inline("application/javascript"));
    }
}
