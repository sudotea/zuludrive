use anyhow::{Context, anyhow, bail};
use serde::Serialize;

const END_RECORD_SIGNATURE: u32 = 0x0605_4b50;
const ZIP64_LOCATOR_SIGNATURE: u32 = 0x0706_4b50;
const ZIP64_END_RECORD_SIGNATURE: u32 = 0x0606_4b50;
const DIRECTORY_ENTRY_SIGNATURE: u32 = 0x0201_4b50;
const END_RECORD_LENGTH: usize = 22;
const ZIP64_LOCATOR_LENGTH: usize = 20;
pub const ZIP64_END_RECORD_LENGTH: u64 = 56;
const DIRECTORY_ENTRY_HEADER_LENGTH: usize = 46;
const MAX_COMMENT_LENGTH: usize = 65_535;
const ZIP64_EXTRA_FIELD_ID: u16 = 0x0001;
const UTF8_NAME_FLAG: u16 = 1 << 11;
pub const TAIL_LENGTH: u64 = (END_RECORD_LENGTH + MAX_COMMENT_LENGTH + ZIP64_LOCATOR_LENGTH) as u64;
pub const MAX_DIRECTORY_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct ArchiveEntry {
    pub path: String,
    pub size_bytes: u64,
    pub is_folder: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectoryLocation {
    pub entry_count: u64,
    pub offset: u64,
    pub length: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndRecord {
    Classic(DirectoryLocation),
    Zip64 { record_offset: u64 },
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    bytes.get(offset..offset + 2).map(|slice| u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    bytes
        .get(offset..offset + 4)
        .map(|slice| u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    bytes
        .get(offset..offset + 8)
        .map(|slice| u64::from_le_bytes(slice.try_into().expect("slice has 8 bytes")))
}

pub fn parse_end_record(tail: &[u8]) -> anyhow::Result<EndRecord> {
    if tail.len() < END_RECORD_LENGTH {
        bail!("file is too small to be a zip archive");
    }
    let record_position = (0..=tail.len() - END_RECORD_LENGTH)
        .rev()
        .find(|position| read_u32(tail, *position) == Some(END_RECORD_SIGNATURE))
        .context("zip end record not found")?;
    let record = &tail[record_position..];

    let entry_count = read_u16(record, 10).context("truncated end record")?;
    let length = read_u32(record, 12).context("truncated end record")?;
    let offset = read_u32(record, 16).context("truncated end record")?;

    let needs_zip64 = entry_count == u16::MAX || length == u32::MAX || offset == u32::MAX;
    if needs_zip64 && record_position >= ZIP64_LOCATOR_LENGTH {
        let locator = &tail[record_position - ZIP64_LOCATOR_LENGTH..record_position];
        if read_u32(locator, 0) == Some(ZIP64_LOCATOR_SIGNATURE) {
            let record_offset = read_u64(locator, 8).context("truncated zip64 locator")?;
            return Ok(EndRecord::Zip64 { record_offset });
        }
    }

    Ok(EndRecord::Classic(DirectoryLocation {
        entry_count: entry_count as u64,
        offset: offset as u64,
        length: length as u64,
    }))
}

pub fn parse_zip64_end_record(record: &[u8]) -> anyhow::Result<DirectoryLocation> {
    if read_u32(record, 0) != Some(ZIP64_END_RECORD_SIGNATURE) {
        bail!("zip64 end record not found");
    }
    Ok(DirectoryLocation {
        entry_count: read_u64(record, 32).context("truncated zip64 end record")?,
        length: read_u64(record, 40).context("truncated zip64 end record")?,
        offset: read_u64(record, 48).context("truncated zip64 end record")?,
    })
}

fn zip64_uncompressed_size(extra: &[u8]) -> Option<u64> {
    let mut position = 0;
    while position + 4 <= extra.len() {
        let field_id = read_u16(extra, position)?;
        let field_length = read_u16(extra, position + 2)? as usize;
        if field_id == ZIP64_EXTRA_FIELD_ID {
            return read_u64(extra, position + 4);
        }
        position += 4 + field_length;
    }
    None
}

fn decode_name(raw_name: &[u8], is_utf8: bool) -> String {
    if is_utf8 {
        return String::from_utf8_lossy(raw_name).into_owned();
    }
    match std::str::from_utf8(raw_name) {
        Ok(name) => name.to_string(),
        Err(_) => raw_name.iter().map(|byte| *byte as char).collect(),
    }
}

pub fn parse_directory(directory: &[u8], max_entries: usize) -> anyhow::Result<Vec<ArchiveEntry>> {
    let mut entries = Vec::new();
    let mut position = 0;

    while entries.len() < max_entries && position + DIRECTORY_ENTRY_HEADER_LENGTH <= directory.len() {
        if read_u32(directory, position) != Some(DIRECTORY_ENTRY_SIGNATURE) {
            break;
        }
        let header = &directory[position..];
        let flags = read_u16(header, 8).ok_or_else(|| anyhow!("truncated entry"))?;
        let uncompressed_size = read_u32(header, 24).ok_or_else(|| anyhow!("truncated entry"))?;
        let name_length = read_u16(header, 28).ok_or_else(|| anyhow!("truncated entry"))? as usize;
        let extra_length = read_u16(header, 30).ok_or_else(|| anyhow!("truncated entry"))? as usize;
        let comment_length = read_u16(header, 32).ok_or_else(|| anyhow!("truncated entry"))? as usize;

        let name_start = DIRECTORY_ENTRY_HEADER_LENGTH;
        let extra_start = name_start + name_length;
        let raw_name = header.get(name_start..extra_start).context("truncated entry name")?;
        let extra = header.get(extra_start..extra_start + extra_length).unwrap_or_default();

        let size_bytes = if uncompressed_size == u32::MAX {
            zip64_uncompressed_size(extra).unwrap_or(uncompressed_size as u64)
        } else {
            uncompressed_size as u64
        };

        let path = decode_name(raw_name, flags & UTF8_NAME_FLAG != 0).replace('\\', "/");
        entries.push(ArchiveEntry {
            is_folder: path.ends_with('/'),
            path: path.trim_end_matches('/').to_string(),
            size_bytes,
        });
        position += DIRECTORY_ENTRY_HEADER_LENGTH + name_length + extra_length + comment_length;
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_zip::tokio::write::ZipFileWriter;
    use async_zip::{Compression, ZipEntryBuilder};

    async fn build_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut writer = ZipFileWriter::with_tokio(&mut bytes);
        for (name, contents) in files {
            let builder = ZipEntryBuilder::new((*name).to_string().into(), Compression::Stored);
            writer.write_entry_whole(builder, contents).await.unwrap();
        }
        writer.close().await.unwrap();
        bytes
    }

    #[tokio::test]
    async fn lists_files_and_folders() {
        let archive = build_zip(&[("docs/", b""), ("docs/readme.txt", b"hello"), ("photo.jpg", b"12345678")]).await;

        let EndRecord::Classic(location) = parse_end_record(&archive).unwrap() else {
            panic!("expected a classic end record");
        };
        assert_eq!(location.entry_count, 3);

        let start = location.offset as usize;
        let directory = &archive[start..start + location.length as usize];
        let entries = parse_directory(directory, 100).unwrap();

        assert_eq!(
            entries,
            vec![
                ArchiveEntry { path: "docs".to_string(), size_bytes: 0, is_folder: true },
                ArchiveEntry { path: "docs/readme.txt".to_string(), size_bytes: 5, is_folder: false },
                ArchiveEntry { path: "photo.jpg".to_string(), size_bytes: 8, is_folder: false },
            ]
        );
    }

    #[tokio::test]
    async fn stops_at_the_entry_limit() {
        let archive = build_zip(&[("a", b"1"), ("b", b"2"), ("c", b"3")]).await;
        let EndRecord::Classic(location) = parse_end_record(&archive).unwrap() else {
            panic!("expected a classic end record");
        };
        let start = location.offset as usize;
        let entries = parse_directory(&archive[start..start + location.length as usize], 2).unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn rejects_files_that_are_not_zips() {
        assert!(parse_end_record(b"definitely not a zip archive at all").is_err());
    }
}
