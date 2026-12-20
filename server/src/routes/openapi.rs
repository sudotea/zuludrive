use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "ZuluDrive API",
        description = "HTTP API used by the ZuluDrive web app. Changes need the X-CSRF-Token header from the session response."
    ),
    components(schemas(
        crate::services::admin::performance::PerformanceRange,
        crate::services::files::naming::OnConflict,
        crate::services::files::photos::PhotoKind,
        crate::wopi::OfficeMode
    )),
    paths(
        super::public_shares::info,
        super::public_search::search,
        super::collections::record_opened,
        super::office::start_session,
        super::office::create_blank,
        super::files::drive_archive,
        super::admin_backups::download,
        super::admin_office::status,
        super::admin_office::test,
        super::admin_usage::usage,
        super::live::connect,
        super::comments::list,
        super::comments::add,
        super::comments::edit,
        super::comments::delete,
        super::comments::resolve,
        super::saved_searches::list,
        super::saved_searches::create,
        super::saved_searches::rename,
        super::saved_searches::delete,
        super::public_shares::unlock,
        super::public_shares::folder,
        super::public_shares::content,
        super::previews::shared_thumbnail,
        super::archive_contents::shared,
        super::public_shares::archive,
        super::public_shares::upload,
        super::shared_editing::text,
        super::shared_editing::save_text,
        super::shared_editing::comments,
        super::shared_editing::add_comment,
        super::shared_editing::resolve_comment,
        super::session::current,
        super::session::login,
        super::session::logout,
        super::session::second_factor,
        super::passkeys::second_factor_options,
        super::passkeys::start_second_factor,
        super::passkeys::finish_second_factor,
        super::passkeys::start_passwordless,
        super::passkeys::finish_passwordless,
        super::password_reset::request,
        super::invites::info,
        super::invites::accept,
        super::invites::sign_up,
        super::invites::list,
        super::invites::create,
        super::invites::revoke,
        super::password_reset::complete,
        super::oidc::providers,
        super::oidc::start,
        super::oidc::callback,
        super::oidc::list_identities,
        super::oidc::start_link,
        super::oidc::unlink,
        super::two_factor::status,
        super::two_factor::begin,
        super::two_factor::confirm,
        super::two_factor::disable,
        super::two_factor::regenerate_codes,
        super::passkeys::list,
        super::passkeys::begin_registration,
        super::passkeys::finish_registration,
        super::passkeys::rename,
        super::passkeys::remove,
        super::setup::status,
        super::setup::complete,
        super::me::profile,
        super::me::update_profile,
        super::me::storage,
        super::me::change_password,
        super::me::sessions,
        super::me::end_other_sessions,
        super::me::end_session,
        super::me::get_preferences,
        super::me::save_preferences,
        super::me::upload_avatar,
        super::me::remove_avatar,
        super::me::links,
        super::me::data_export,
        super::encrypted_folders::create,
        super::encrypted_folders::key,
        super::encrypted_folders::change_key,
        super::sftp::overview,
        super::sftp::add_key,
        super::sftp::remove_key,
        super::sftp::create_app_password,
        super::sftp::revoke_app_password,
        super::me::empty_trash,
        super::me::avatar_image,
        super::nodes::create_folder,
        super::nodes::show,
        super::nodes::update,
        super::nodes::delete,
        super::nodes::children,
        super::notifications::node_activity,
        super::events::stream,
        super::notifications::list,
        super::notifications::mark_all_read,
        super::notifications::mark_read,
        super::tags::set_item_tags,
        super::tags::set_folder_color,
        super::tags::list,
        super::tags::create,
        super::tags::update,
        super::tags::delete,
        super::tags::items,
        super::nodes::restore,
        super::nodes::copy,
        super::collections::add_star,
        super::collections::remove_star,
        super::shares::list,
        super::shares::create,
        super::shares::revoke,
        super::shares::access_log,
        super::people::owner,
        super::locks::set,
        super::locks::remove,
        super::locks::unlock,
        super::locks::relock,
        super::people::list,
        super::people::add,
        super::people::change_role,
        super::people::remove,
        super::people::search,
        super::groups::list,
        super::groups::create,
        super::groups::update,
        super::groups::delete,
        super::groups::members,
        super::groups::add_member,
        super::groups::set_member_role,
        super::groups::remove_member,
        super::group_trash::list,
        super::group_trash::empty,
        super::group_trash::save_settings,
        super::collections::shared_by_me,
        super::admin::overview,
        super::admin::list_users,
        super::admin::create_user,
        super::admin::update_user,
        super::admin::delete_user,
        super::admin::set_password,
        super::admin::reset_password,
        super::admin::sign_out_user,
        super::admin::list_groups,
        super::admin::set_group_quota,
        super::admin::apply_default_quota,
        super::admin_storage::get_storage,
        super::admin_storage::save_storage,
        super::admin_storage::reset_storage,
        super::admin_storage::test_storage,
        super::admin_encryption::status,
        super::admin_encryption::apply,
        super::admin_virus_scanner::status,
        super::admin_media::status,
        super::admin_sign_in::list_providers,
        super::admin_sign_in::create_provider,
        super::admin_sign_in::update_provider,
        super::admin_sign_in::delete_provider,
        super::branding::upload_asset,
        super::branding::remove_asset,
        super::branding::asset,
        super::admin::delete_group,
        super::admin::get_settings,
        super::admin::update_settings,
        super::admin::audit,
        super::admin::clear_previews,
        super::admin::performance,
        super::admin::about,
        super::admin::mail_log,
        super::admin::mail_status,
        super::admin::send_test_mail,
        super::admin::mail_previews,
        super::admin::check_storage,
        super::admin::rebuild_search_index,
        super::admin::backups,
        super::admin::create_backup,
        super::collections::site,
        super::nodes::trash_list,
        super::collections::photos,
        super::collections::recent,
        super::collections::starred,
        super::collections::shared_with_me,
        super::collections::search,
        super::files::upload,
        super::previews::thumbnail,
        super::previews::upload_thumbnail,
        super::files::content,
        super::files::save_content,
        super::archive_contents::owned,
        super::uploads::create,
        super::uploads::status,
        super::uploads::append,
        super::uploads::cancel,
        super::uploads::finish,
        super::versions::list,
        super::versions::update,
        super::versions::delete,
        super::versions::restore,
        super::files::archive,
        super::health::check
    )
)]
pub struct ApiDoc;

pub fn document_json() -> String {
    ApiDoc::openapi()
        .to_pretty_json()
        .expect("the API description is always valid JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_operation_id_is_unique() {
        let document = ApiDoc::openapi();
        let mut operation_ids: Vec<String> = document
            .paths
            .paths
            .values()
            .flat_map(|item| {
                [&item.get, &item.post, &item.put, &item.patch, &item.delete]
                    .into_iter()
                    .flatten()
                    .filter_map(|operation| operation.operation_id.clone())
                    .collect::<Vec<_>>()
            })
            .collect();
        let total = operation_ids.len();
        operation_ids.sort();
        operation_ids.dedup();
        assert_eq!(operation_ids.len(), total);
        assert!(total > 150);
    }

    #[test]
    fn committed_description_is_current() {
        let committed_path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/api/generated/openapi.json");
        let committed = std::fs::read_to_string(&committed_path)
            .unwrap_or_else(|_| panic!("{} is missing, run bun run gen:api", committed_path.display()));
        assert!(
            committed == document_json(),
            "the API changed, run bun run gen:api to update the generated types"
        );
    }

    fn collect_missing_references(value: &serde_json::Value, known: &std::collections::HashSet<String>, missing: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(reference) = map.get("$ref").and_then(serde_json::Value::as_str) {
                    let name = reference.trim_start_matches("#/components/schemas/").to_string();
                    if !known.contains(&name) {
                        missing.push(name);
                    }
                }
                map.values().for_each(|child| collect_missing_references(child, known, missing));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|child| collect_missing_references(child, known, missing)),
            _ => {}
        }
    }

    #[test]
    fn every_reference_points_to_a_described_type() {
        let document: serde_json::Value = serde_json::from_str(&document_json()).unwrap();
        let known: std::collections::HashSet<String> = document["components"]["schemas"]
            .as_object()
            .map(|schemas| schemas.keys().cloned().collect())
            .unwrap_or_default();
        let mut missing = Vec::new();
        collect_missing_references(&document, &known, &mut missing);
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "types used but not described: {missing:?}");
    }

    #[test]
    fn shared_types_are_described() {
        let document = ApiDoc::openapi();
        let schemas = document.components.expect("components are collected").schemas;
        for name in ["NodeView", "SessionResponse", "ServerSettings", "UserPreferences", "PasskeyList"] {
            assert!(schemas.contains_key(name), "{name} is missing from the API description");
        }
    }
}
