use std::path::Path;

use anyhow::Context;

use crate::config::Config;

pub async fn prepare(config: &Config) -> anyhow::Result<()> {
    let directories = [config.data_dir.clone(), config.blobs_dir(), config.temp_dir()];

    for directory in &directories {
        tokio::fs::create_dir_all(directory)
            .await
            .with_context(|| format!("failed to create directory {}", directory.display()))?;
    }

    restrict_permissions(&config.data_dir).await
}

#[cfg(unix)]
async fn restrict_permissions(path: &Path) -> anyhow::Result<()> {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;

    tokio::fs::set_permissions(path, Permissions::from_mode(0o700))
        .await
        .with_context(|| format!("failed to set permissions on {}", path.display()))
}

#[cfg(not(unix))]
async fn restrict_permissions(_path: &Path) -> anyhow::Result<()> {
    Ok(())
}
