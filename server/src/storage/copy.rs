use tokio::io::AsyncReadExt;

use crate::storage::BlobStore;

const COPY_CHUNK_BYTES: usize = 1024 * 1024;

pub async fn copy_blob(source: &BlobStore, target: &BlobStore, blob_id: &str) -> anyhow::Result<()> {
    let mut reader = source.open(blob_id, None).await?;
    let mut pending = target.begin_with_id(blob_id.to_string()).await?;
    let mut buffer = vec![0u8; COPY_CHUNK_BYTES];
    loop {
        let read = match reader.read(&mut buffer).await {
            Ok(read) => read,
            Err(error) => {
                target.abort(pending).await;
                return Err(error.into());
            }
        };
        if read == 0 {
            break;
        }
        if let Err(error) = pending.write(&buffer[..read]).await {
            target.abort(pending).await;
            return Err(error);
        }
    }
    target.commit(pending).await?;
    Ok(())
}
