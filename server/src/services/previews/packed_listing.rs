use std::io::{BufReader, Read, Seek};

use anyhow::{Context, anyhow};
use flate2::read::GzDecoder;
use sevenz_rust2::{Archive, Password};

use crate::services::previews::zip_listing::ArchiveEntry;

pub struct Listing {
    pub entries: Vec<ArchiveEntry>,
    pub total_entries: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackedFormat {
    Tar,
    GzippedTar,
    SevenZip,
}

impl PackedFormat {
    pub fn for_name(file_name: &str) -> Option<Self> {
        let lowered = file_name.to_lowercase();
        if lowered.ends_with(".tar.gz") || lowered.ends_with(".tgz") {
            Some(Self::GzippedTar)
        } else if lowered.ends_with(".tar") {
            Some(Self::Tar)
        } else if lowered.ends_with(".7z") {
            Some(Self::SevenZip)
        } else {
            None
        }
    }
}

fn push_entry(listing: &mut Listing, entry: ArchiveEntry, max_entries: usize) {
    listing.total_entries += 1;
    if listing.entries.len() < max_entries {
        listing.entries.push(entry);
    }
}

fn tar_entries<R: Read>(entries: tar::Entries<'_, R>, max_entries: usize) -> anyhow::Result<Listing> {
    let mut listing = Listing {
        entries: Vec::new(),
        total_entries: 0,
    };
    for entry in entries {
        let entry = entry.context("the tar archive is damaged")?;
        let path = entry.path().context("an entry has an unreadable name")?.to_string_lossy().into_owned();
        let entry_type = entry.header().entry_type();
        if !(entry_type.is_file() || entry_type.is_dir()) {
            continue;
        }
        let is_folder = entry_type.is_dir();
        push_entry(
            &mut listing,
            ArchiveEntry {
                path: path.trim_end_matches('/').to_string(),
                size_bytes: if is_folder { 0 } else { entry.size() },
                is_folder,
            },
            max_entries,
        );
    }
    Ok(listing)
}

pub fn list<R: Read + Seek>(format: PackedFormat, mut reader: R, max_entries: usize, max_streamed_bytes: u64) -> anyhow::Result<Listing> {
    match format {
        PackedFormat::Tar => {
            let mut archive = tar::Archive::new(reader);
            tar_entries(archive.entries_with_seek()?, max_entries)
        }
        PackedFormat::GzippedTar => {
            let decoder = GzDecoder::new(BufReader::new(reader).take(max_streamed_bytes));
            let mut archive = tar::Archive::new(decoder);
            tar_entries(archive.entries()?, max_entries)
        }
        PackedFormat::SevenZip => {
            let archive = Archive::read(&mut reader, &Password::empty()).map_err(|error| anyhow!("could not read the 7z archive: {error}"))?;
            let mut listing = Listing {
                entries: Vec::new(),
                total_entries: 0,
            };
            for file in &archive.files {
                push_entry(
                    &mut listing,
                    ArchiveEntry {
                        path: file.name().to_string(),
                        size_bytes: file.size(),
                        is_folder: file.is_directory(),
                    },
                    max_entries,
                );
            }
            Ok(listing)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn sample_tar() -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let mut folder = tar::Header::new_gnu();
        folder.set_entry_type(tar::EntryType::Directory);
        folder.set_size(0);
        folder.set_mode(0o755);
        builder.append_data(&mut folder, "docs/", std::io::empty()).unwrap();
        let mut file = tar::Header::new_gnu();
        file.set_size(5);
        file.set_mode(0o644);
        builder.append_data(&mut file, "docs/readme.txt", &b"hello"[..]).unwrap();
        builder.into_inner().unwrap()
    }

    #[test]
    fn formats_come_from_the_name() {
        assert_eq!(PackedFormat::for_name("backup.TAR.GZ"), Some(PackedFormat::GzippedTar));
        assert_eq!(PackedFormat::for_name("src.tgz"), Some(PackedFormat::GzippedTar));
        assert_eq!(PackedFormat::for_name("photos.tar"), Some(PackedFormat::Tar));
        assert_eq!(PackedFormat::for_name("files.7z"), Some(PackedFormat::SevenZip));
        assert_eq!(PackedFormat::for_name("notes.zip"), None);
    }

    #[test]
    fn tar_entries_are_listed() {
        let listing = list(PackedFormat::Tar, Cursor::new(sample_tar()), 10, u64::MAX).unwrap();
        assert_eq!(listing.total_entries, 2);
        assert_eq!(listing.entries[0], ArchiveEntry { path: "docs".to_string(), size_bytes: 0, is_folder: true });
        assert_eq!(listing.entries[1].path, "docs/readme.txt");
        assert_eq!(listing.entries[1].size_bytes, 5);
    }

    #[test]
    fn long_listings_are_cut_but_counted() {
        let listing = list(PackedFormat::Tar, Cursor::new(sample_tar()), 1, u64::MAX).unwrap();
        assert_eq!(listing.entries.len(), 1);
        assert_eq!(listing.total_entries, 2);
    }

    #[test]
    fn broken_archives_are_errors() {
        assert!(list(PackedFormat::SevenZip, Cursor::new(b"not a 7z file".to_vec()), 10, u64::MAX).is_err());
    }
}
