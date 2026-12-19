use std::path::Path;

use anyhow::Context;

use crate::routes::openapi::document_json;

pub async fn write(output: &Path) -> anyhow::Result<()> {
    if let Some(folder) = output.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        tokio::fs::create_dir_all(folder)
            .await
            .with_context(|| format!("could not create {}", folder.display()))?;
    }
    tokio::fs::write(output, document_json())
        .await
        .with_context(|| format!("could not write {}", output.display()))?;
    println!("API description written to {}", output.display());
    Ok(())
}
