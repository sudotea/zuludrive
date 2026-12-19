use std::io::Cursor;

use anyhow::Context;
use lofty::file::TaggedFileExt;
use lofty::probe::Probe;

pub fn supports(mime: &str) -> bool {
    mime.starts_with("audio/")
}

pub fn extract(source: &[u8]) -> anyhow::Result<Vec<u8>> {
    let tagged_file = Probe::new(Cursor::new(source)).guess_file_type()?.read()?;
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())
        .context("the file has no tags")?;
    let picture = tag.pictures().first().context("the file has no cover art")?;
    Ok(picture.data().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_audio_types() {
        assert!(supports("audio/mpeg"));
        assert!(!supports("video/mp4"));
    }

    #[test]
    fn files_without_tags_have_no_cover() {
        assert!(extract(b"not really audio").is_err());
    }
}
