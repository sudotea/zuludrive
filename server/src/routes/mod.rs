mod admin;
mod admin_backups;
mod admin_encryption;
mod admin_media;
mod admin_office;
mod admin_sign_in;
mod admin_storage;
mod admin_usage;
mod admin_virus_scanner;
mod archive_contents;
mod branding;
mod collections;
mod comments;
mod encrypted_folders;
pub mod files;
mod groups;
mod group_trash;
mod events;
mod health;
mod invites;
mod live;
mod me;
mod nodes;
mod notifications;
mod office;
mod oidc;
pub mod openapi;
mod passkeys;
mod password_reset;
mod people;
mod preview_origin;
mod previews;
mod public_search;
mod public_shares;
mod saved_searches;
#[cfg(test)]
mod router_tests;
mod session;
mod setup;
mod sftp;
mod shared_editing;
mod shares;
mod tags;
mod uploads;
mod two_factor;
mod locks;
mod versions;
mod web_app;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{any, delete, get, patch, post, put};
use tower_http::trace::TraceLayer;

use crate::auth::csrf::require_same_origin;
use crate::http::security_headers::add_security_headers;
use crate::metrics::middleware::track_requests;
use crate::error::AppError;
use crate::state::AppState;

const AVATAR_BODY_LIMIT_BYTES: usize = 3 * 1024 * 1024;
const BRANDING_BODY_LIMIT_BYTES: usize = 6 * 1024 * 1024;
const THUMBNAIL_BODY_LIMIT_BYTES: usize = 5 * 1024 * 1024;
const EDITOR_BODY_LIMIT_BYTES: usize = 6 * 1024 * 1024;
const CHUNK_BODY_LIMIT_BYTES: usize = 64 * 1024 * 1024;

pub fn router(state: AppState) -> Router {
    let public_share_routes = Router::new()
        .route("/{token}", get(public_shares::info))
        .route("/{token}/unlock", post(public_shares::unlock))
        .route("/{token}/folders/{folder_id}", get(public_shares::folder))
        .route("/{token}/files/{file_id}/content", get(public_shares::content))
        .route("/{token}/files/{file_id}/thumbnail", get(previews::shared_thumbnail))
        .route("/{token}/files/{file_id}/entries", get(archive_contents::shared))
        .route("/{token}/archive", get(public_shares::archive))
        .route("/{token}/search", get(public_search::search))
        .route(
            "/{token}/text",
            get(shared_editing::text)
                .put(shared_editing::save_text)
                .layer(DefaultBodyLimit::max(EDITOR_BODY_LIMIT_BYTES)),
        )
        .route(
            "/{token}/comments",
            get(shared_editing::comments).post(shared_editing::add_comment),
        )
        .route(
            "/{token}/comments/{comment_id}/resolved",
            put(shared_editing::resolve_comment),
        )
        .route(
            "/{token}/files",
            put(public_shares::upload).layer(DefaultBodyLimit::disable()),
        )
        .layer(middleware::map_response(public_shares::no_referrer));

    let api_routes = Router::new()
        .route(
            "/session",
            get(session::current).post(session::login).delete(session::logout),
        )
        .route("/session/two-factor", post(session::second_factor))
        .route("/session/two-factor/options", post(passkeys::second_factor_options))
        .route("/session/two-factor/passkey", post(passkeys::start_second_factor))
        .route("/session/two-factor/passkey/finish", post(passkeys::finish_second_factor))
        .route("/session/passkey", post(passkeys::start_passwordless))
        .route("/session/passkey/finish", post(passkeys::finish_passwordless))
        .route("/password-reset", post(password_reset::request))
        .route("/invites/info", post(invites::info))
        .route("/invites/accept", post(invites::accept))
        .route("/signup", post(invites::sign_up))
        .route("/admin/invites", get(invites::list).post(invites::create))
        .route("/admin/invites/{invite_id}", delete(invites::revoke))
        .route("/password-reset/complete", post(password_reset::complete))
        .route("/auth/providers", get(oidc::providers))
        .route("/auth/oidc/{provider_id}/start", get(oidc::start))
        .route("/auth/oidc/{provider_id}/callback", get(oidc::callback))
        .route("/me/identities", get(oidc::list_identities))
        .route("/me/identities/link/{provider_id}", post(oidc::start_link))
        .route("/me/identities/{identity_id}", delete(oidc::unlink))
        .route("/me/two-factor", get(two_factor::status))
        .route("/me/two-factor/setup", post(two_factor::begin))
        .route("/me/two-factor/confirm", post(two_factor::confirm))
        .route("/me/two-factor/disable", post(two_factor::disable))
        .route("/me/two-factor/recovery-codes", post(two_factor::regenerate_codes))
        .route("/me/passkeys", get(passkeys::list))
        .route("/me/passkeys/register", post(passkeys::begin_registration))
        .route("/me/passkeys/register/finish", post(passkeys::finish_registration))
        .route("/me/passkeys/{passkey_id}", patch(passkeys::rename).delete(passkeys::remove))
        .route("/setup", get(setup::status).post(setup::complete))
        .route("/me", get(me::profile).patch(me::update_profile))
        .route("/me/storage", get(me::storage))
        .route("/me/password", put(me::change_password))
        .route("/me/sessions", get(me::sessions).delete(me::end_other_sessions))
        .route("/me/sessions/{session_id}", delete(me::end_session))
        .route("/me/preferences", get(me::get_preferences).put(me::save_preferences))
        .route(
            "/me/avatar",
            put(me::upload_avatar)
                .delete(me::remove_avatar)
                .layer(DefaultBodyLimit::max(AVATAR_BODY_LIMIT_BYTES)),
        )
        .route("/me/links", get(me::links))
        .route("/encrypted-folders", post(encrypted_folders::create))
        .route("/encrypted-folders/{id}/key", get(encrypted_folders::key).put(encrypted_folders::change_key))
        .route("/me/data-export", get(me::data_export))
        .route("/me/sftp", get(sftp::overview))
        .route("/me/ssh-keys", post(sftp::add_key))
        .route("/me/ssh-keys/{key_id}", delete(sftp::remove_key))
        .route("/me/app-passwords", post(sftp::create_app_password))
        .route("/me/app-passwords/{password_id}", delete(sftp::revoke_app_password))
        .route("/me/trash", delete(me::empty_trash))
        .route("/me/saved-searches", get(saved_searches::list).post(saved_searches::create))
        .route(
            "/me/saved-searches/{search_id}",
            patch(saved_searches::rename).delete(saved_searches::delete),
        )
        .route("/users/{user_id}/avatar", get(me::avatar_image))
        .route("/nodes", post(nodes::create_folder))
        .route(
            "/nodes/{id}",
            get(nodes::show).patch(nodes::update).delete(nodes::delete),
        )
        .route("/nodes/{id}/children", get(nodes::children))
        .route("/nodes/{id}/activity", get(notifications::node_activity))
        .route("/events", get(events::stream))
        .route("/notifications", get(notifications::list))
        .route("/notifications/read", post(notifications::mark_all_read))
        .route("/notifications/{notification_id}/read", post(notifications::mark_read))
        .route("/nodes/{id}/tags", put(tags::set_item_tags))
        .route("/nodes/{id}/color", put(tags::set_folder_color))
        .route("/tags", get(tags::list).post(tags::create))
        .route("/tags/{tag_id}", patch(tags::update).delete(tags::delete))
        .route("/tags/{tag_id}/items", get(tags::items))
        .route("/nodes/{id}/restore", post(nodes::restore))
        .route("/nodes/{id}/copy", post(nodes::copy))
        .route("/nodes/{id}/opened", post(collections::record_opened))
        .route("/nodes/{id}/comments", get(comments::list).post(comments::add))
        .route("/comments/{comment_id}", patch(comments::edit).delete(comments::delete))
        .route("/comments/{comment_id}/resolved", put(comments::resolve))
        .route(
            "/nodes/{id}/star",
            put(collections::add_star).delete(collections::remove_star),
        )
        .route("/nodes/{id}/shares", get(shares::list).post(shares::create))
        .route("/shares/{share_id}", delete(shares::revoke))
        .route("/shares/{share_id}/access-log", get(shares::access_log))
        .route("/nodes/{id}/owner", get(people::owner))
        .route("/nodes/{id}/lock", put(locks::set))
        .route("/nodes/{id}/lock/remove", post(locks::remove))
        .route("/nodes/{id}/unlock", post(locks::unlock))
        .route("/nodes/{id}/relock", post(locks::relock))
        .route("/nodes/{id}/grants", get(people::list).post(people::add))
        .route(
            "/grants/{grant_id}",
            patch(people::change_role).delete(people::remove),
        )
        .route("/people", get(people::search))
        .route("/groups", get(groups::list).post(groups::create))
        .route(
            "/groups/{group_id}",
            patch(groups::update).delete(groups::delete),
        )
        .route("/groups/{group_id}/trash", get(group_trash::list).delete(group_trash::empty))
        .route("/groups/{group_id}/trash/settings", put(group_trash::save_settings))
        .route(
            "/groups/{group_id}/members",
            get(groups::members).post(groups::add_member),
        )
        .route(
            "/groups/{group_id}/members/{member_id}",
            patch(groups::set_member_role).delete(groups::remove_member),
        )
        .route("/shared-by-me", get(collections::shared_by_me))
        .route("/admin/overview", get(admin::overview))
        .route("/admin/users", get(admin::list_users).post(admin::create_user))
        .route(
            "/admin/users/{user_id}",
            patch(admin::update_user).delete(admin::delete_user),
        )
        .route("/admin/users/{user_id}/password", put(admin::set_password))
        .route("/admin/users/{user_id}/temporary-password", post(admin::reset_password))
        .route("/admin/users/{user_id}/sessions", delete(admin::sign_out_user))
        .route("/admin/groups", get(admin::list_groups))
        .route("/admin/groups/{group_id}/quota", put(admin::set_group_quota))
        .route("/admin/quotas/apply-default", post(admin::apply_default_quota))
        .route(
            "/admin/storage",
            get(admin_storage::get_storage)
                .put(admin_storage::save_storage)
                .delete(admin_storage::reset_storage),
        )
        .route("/admin/storage/test", post(admin_storage::test_storage))
        .route("/admin/storage/usage", get(admin_usage::usage))
        .route("/admin/encryption", get(admin_encryption::status))
        .route("/admin/encryption/apply", post(admin_encryption::apply))
        .route("/admin/virus-scanner", get(admin_virus_scanner::status))
        .route("/admin/media-tools", get(admin_media::status))
        .route("/admin/office", get(admin_office::status))
        .route("/admin/office/test", post(admin_office::test))
        .route(
            "/admin/sign-in-providers",
            get(admin_sign_in::list_providers).post(admin_sign_in::create_provider),
        )
        .route(
            "/admin/sign-in-providers/{provider_id}",
            put(admin_sign_in::update_provider).delete(admin_sign_in::delete_provider),
        )
        .route(
            "/admin/branding/{asset}",
            put(branding::upload_asset)
                .delete(branding::remove_asset)
                .layer(DefaultBodyLimit::max(BRANDING_BODY_LIMIT_BYTES)),
        )
        .route("/branding/{asset}", get(branding::asset))
        .route("/admin/groups/{group_id}", delete(admin::delete_group))
        .route(
            "/admin/settings",
            get(admin::get_settings).put(admin::update_settings),
        )
        .route("/admin/audit", get(admin::audit))
        .route("/admin/previews/clear", post(admin::clear_previews))
        .route("/admin/performance", get(admin::performance))
        .route("/admin/about", get(admin::about))
        .route("/admin/mail-log", get(admin::mail_log))
        .route("/admin/mail", get(admin::mail_status))
        .route("/admin/mail/test", post(admin::send_test_mail))
        .route("/admin/mail/previews", get(admin::mail_previews))
        .route("/admin/maintenance/fsck", post(admin::check_storage))
        .route("/admin/maintenance/search-index", post(admin::rebuild_search_index))
        .route("/admin/maintenance/backups", get(admin::backups).post(admin::create_backup))
        .route("/admin/maintenance/backups/{kind}/{name}/download", get(admin_backups::download))
        .route("/site", get(collections::site))
        .nest("/public/shares", public_share_routes)
        .route("/trash", get(nodes::trash_list))
        .route("/photos", get(collections::photos))
        .route("/recent", get(collections::recent))
        .route("/starred", get(collections::starred))
        .route("/shared", get(collections::shared_with_me))
        .route("/search", get(collections::search))
        .route(
            "/files",
            put(files::upload).layer(DefaultBodyLimit::disable()),
        )
        .route(
            "/files/{id}/thumbnail",
            get(previews::thumbnail)
                .put(previews::upload_thumbnail)
                .layer(DefaultBodyLimit::max(THUMBNAIL_BODY_LIMIT_BYTES)),
        )
        .route(
            "/files/{id}/content",
            get(files::content)
                .put(files::save_content)
                .layer(DefaultBodyLimit::max(EDITOR_BODY_LIMIT_BYTES)),
        )
        .route("/files/{id}/entries", get(archive_contents::owned))
        .route("/files/{id}/office-session", post(office::start_session))
        .route("/files/blank", post(office::create_blank))
        .route("/files/{id}/live", get(live::connect))
        .route("/uploads", post(uploads::create))
        .route(
            "/uploads/{upload_id}",
            get(uploads::status)
                .patch(uploads::append)
                .delete(uploads::cancel)
                .layer(DefaultBodyLimit::max(CHUNK_BODY_LIMIT_BYTES)),
        )
        .route("/uploads/{upload_id}/finish", post(uploads::finish))
        .route("/files/{id}/versions", get(versions::list))
        .route(
            "/files/{id}/versions/{version_id}",
            patch(versions::update).delete(versions::delete),
        )
        .route(
            "/files/{id}/versions/{version_id}/restore",
            post(versions::restore),
        )
        .route("/archive", get(files::archive))
        .route("/archive/drive", get(files::drive_archive))
        .fallback(|| async { AppError::NotFound })
        .layer(middleware::from_fn_with_state(state.clone(), require_same_origin));

    Router::new()
        .route("/healthz", get(health::check))
        .route("/preview/{token}/thumbnail/{size}", get(preview_origin::thumbnail))
        .route("/preview/{token}/content", get(preview_origin::content))
        .route(
            "/wopi/files/{file_id}",
            get(crate::wopi::endpoints::check_file_info).post(crate::wopi::endpoints::file_operation),
        )
        .route(
            "/wopi/files/{file_id}/contents",
            get(crate::wopi::endpoints::get_file).post(crate::wopi::endpoints::put_file),
        )
        .route("/dav", any(crate::webdav::handle))
        .route("/dav/", any(crate::webdav::handle))
        .route("/dav/{*path}", any(crate::webdav::handle))
        .nest("/api/v1", api_routes)
        .fallback(web_app::serve)
        .layer(middleware::from_fn_with_state(state.clone(), add_security_headers))
        .layer(middleware::from_fn(preview_origin::separate_hosts))
        .layer(middleware::from_fn_with_state(state.clone(), track_requests))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
