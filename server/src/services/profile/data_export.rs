use async_zip::tokio::write::ZipFileWriter;
use async_zip::{Compression, ZipEntryBuilder};
use axum::body::Body;
use serde::Serialize;
use serde_json::json;
use tokio_util::io::ReaderStream;

use crate::clock::now_unix;
use crate::db::{Database, personal_data, saved_searches, sftp_access, tags};
use crate::error::AppResult;
use crate::models::user::User;

pub const EXPORT_FILE_NAME: &str = "ZuluDrive personal data.zip";
const EXPORT_BUFFER_BYTES: usize = 64 * 1024;

struct ExportFile {
    name: &'static str,
    contents: Vec<u8>,
}

fn json_file<T: Serialize>(name: &'static str, value: &T) -> AppResult<ExportFile> {
    let contents = serde_json::to_vec_pretty(value).map_err(anyhow::Error::from)?;
    Ok(ExportFile { name, contents })
}

fn profile(user: &User) -> serde_json::Value {
    json!({
        "id": user.id,
        "email": user.email,
        "display_name": user.display_name,
        "is_admin": user.is_admin,
        "has_password": user.password_hash.is_some(),
        "two_factor_enabled_at": user.two_factor_enabled_at,
        "password_changed_at": user.password_changed_at,
        "quota_bytes": user.quota_bytes,
        "disabled_at": user.disabled_at,
        "has_profile_photo": user.avatar_blob_id.is_some(),
        "exported_at": now_unix(),
    })
}

const README: &str = "This archive holds the personal data ZuluDrive keeps about your account.\n\n\
profile.json: your account details\n\
sign-in.json: linked sign-in providers, passkeys, SSH keys, app passwords and sessions\n\
files.json: names, sizes and dates of the files and folders you own\n\
sharing.json: what you shared with people and groups, and your share links\n\
groups.json: the groups you belong to\n\
comments.json: comments you wrote\n\
activity.json: actions recorded under your account\n\
notifications.json: notifications sent to you\n\
preferences.json: your settings, tags, starred items and saved searches\n\n\
The files themselves are not included. Download them from Settings, Storage.\n";

async fn collect_files(database: &Database, user: &User) -> AppResult<Vec<ExportFile>> {
    let pool = &database.reader;
    let user_id = user.id.as_str();

    let sign_in = json!({
        "identities": personal_data::identities(pool, user_id).await?,
        "passkeys": personal_data::passkeys(pool, user_id).await?,
        "ssh_keys": sftp_access::list_keys(pool, user_id).await?,
        "app_passwords": sftp_access::list_app_passwords(pool, user_id).await?,
        "sessions": personal_data::sessions(pool, user_id).await?,
    });
    let sharing = json!({
        "shared_with_people_and_groups": personal_data::shared_items(pool, user_id).await?,
        "share_links": personal_data::share_links(pool, user_id).await?,
    });
    let preferences = json!({
        "settings": personal_data::preferences(pool, user_id).await?,
        "tags": tags::list_for_owner(pool, user_id).await?,
        "starred": personal_data::starred_items(pool, user_id).await?,
        "saved_searches": saved_searches::list(pool, user_id).await?,
    });

    Ok(vec![
        ExportFile { name: "README.txt", contents: README.as_bytes().to_vec() },
        json_file("profile.json", &profile(user))?,
        json_file("sign-in.json", &sign_in)?,
        json_file("files.json", &personal_data::owned_items(pool, user_id).await?)?,
        json_file("sharing.json", &sharing)?,
        json_file("groups.json", &personal_data::group_memberships(pool, user_id).await?)?,
        json_file("comments.json", &personal_data::authored_comments(pool, user_id).await?)?,
        json_file("activity.json", &personal_data::recorded_actions(pool, user_id).await?)?,
        json_file("notifications.json", &personal_data::notifications(pool, user_id).await?)?,
        json_file("preferences.json", &preferences)?,
    ])
}

async fn write_zip(files: Vec<ExportFile>, output: tokio::io::DuplexStream) -> anyhow::Result<()> {
    let mut zip_writer = ZipFileWriter::with_tokio(output);
    for file in files {
        let builder = ZipEntryBuilder::new(file.name.into(), Compression::Stored);
        zip_writer.write_entry_whole(builder, &file.contents).await?;
    }
    zip_writer.close().await?;
    Ok(())
}

pub async fn export(database: &Database, user: &User) -> AppResult<Body> {
    let files = collect_files(database, user).await?;
    let (writer, reader) = tokio::io::duplex(EXPORT_BUFFER_BYTES);
    tokio::spawn(async move {
        if let Err(error) = write_zip(files, writer).await {
            tracing::warn!(error = ?error, "personal data export stopped");
        }
    });
    Ok(Body::from_stream(ReaderStream::new(reader)))
}
