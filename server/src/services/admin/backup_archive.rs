use std::path::{Path, PathBuf};

use async_zip::tokio::write::ZipFileWriter;
use async_zip::{Compression, ZipEntryBuilder};
use axum::body::Body;
use tokio::io::DuplexStream;
use tokio_util::compat::TokioAsyncReadCompatExt;
use tokio_util::io::ReaderStream;

const ARCHIVE_BUFFER_BYTES: usize = 256 * 1024;

async fn files_inside(root: &Path) -> std::io::Result<Vec<(PathBuf, String)>> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let mut entries = tokio::fs::read_dir(&folder).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let file_type = entry.file_type().await?;
            if file_type.is_dir() {
                pending.push(path);
            } else if file_type.is_file() {
                let relative = path
                    .strip_prefix(root)
                    .map(|relative| relative.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                found.push((path, relative));
            }
        }
    }
    found.sort_by(|left, right| left.1.cmp(&right.1));
    Ok(found)
}

async fn write_folder(root: PathBuf, output: DuplexStream) -> anyhow::Result<()> {
    let mut zip_writer = ZipFileWriter::with_tokio(output);
    for (path, relative) in files_inside(&root).await? {
        let file = tokio::fs::File::open(&path).await?;
        let mut entry_writer = zip_writer
            .write_entry_stream(ZipEntryBuilder::new(relative.into(), Compression::Stored))
            .await?;
        futures_util::io::copy(file.compat(), &mut entry_writer).await?;
        entry_writer.close().await?;
    }
    zip_writer.close().await?;
    Ok(())
}

pub fn stream_folder(root: PathBuf) -> Body {
    let (writer, reader) = tokio::io::duplex(ARCHIVE_BUFFER_BYTES);
    tokio::spawn(async move {
        if let Err(error) = write_folder(root, writer).await {
            tracing::warn!(error = ?error, "backup download stopped");
        }
    });
    Body::from_stream(ReaderStream::new(reader))
}
