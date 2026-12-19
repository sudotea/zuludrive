use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::json;

use super::harness::TestServer;

const ROOT: &str = "root";
const REPORT: &[u8] = b"Quarterly report: revenue went up.";

#[tokio::test]
async fn uploaded_files_download_unchanged_with_caching_headers() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "report.txt", REPORT).await;

    assert_eq!(server.child_names(&ann, ROOT).await, vec!["report.txt"]);

    let download = server.download(&ann, &file_id).await;
    assert_eq!(download.status, StatusCode::OK);
    assert_eq!(download.body.as_ref(), REPORT);
    assert_eq!(download.header("x-content-type-options"), Some("nosniff"));
    let etag = download.header("etag").expect("downloads have an ETag").to_string();

    let cached = server
        .send_with_headers(
            Some(&ann),
            Method::GET,
            &format!("/api/v1/files/{file_id}/content"),
            Body::empty(),
            None,
            &[("if-none-match", &etag)],
        )
        .await;
    assert_eq!(cached.status, StatusCode::NOT_MODIFIED);
}

#[tokio::test]
async fn range_requests_return_part_of_the_file() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "report.txt", REPORT).await;

    let partial = server
        .send_with_headers(
            Some(&ann),
            Method::GET,
            &format!("/api/v1/files/{file_id}/content"),
            Body::empty(),
            None,
            &[("range", "bytes=0-8")],
        )
        .await;
    assert_eq!(partial.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(partial.body.as_ref(), &REPORT[0..=8]);
    assert_eq!(partial.header("content-range"), Some(format!("bytes 0-8/{}", REPORT.len()).as_str()));

    let outside = server
        .send_with_headers(
            Some(&ann),
            Method::GET,
            &format!("/api/v1/files/{file_id}/content"),
            Body::empty(),
            None,
            &[("range", "bytes=5000-6000")],
        )
        .await;
    assert_eq!(outside.status, StatusCode::RANGE_NOT_SATISFIABLE);
}

#[tokio::test]
async fn name_conflicts_follow_the_chosen_rule() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "notes.txt", b"first").await;

    let refused = server.upload(&ann, ROOT, "notes.txt", b"second", "fail").await;
    assert_eq!(refused.status, StatusCode::CONFLICT);

    let kept = server.upload(&ann, ROOT, "notes.txt", b"second", "keep_both").await;
    assert_eq!(kept.status, StatusCode::CREATED);
    assert_eq!(kept.json()["node"]["name"], "notes (1).txt");

    let skipped = server.upload(&ann, ROOT, "notes.txt", b"third", "skip").await;
    assert_eq!(skipped.json()["outcome"], "skipped");

    let replaced = server.upload(&ann, ROOT, "notes.txt", b"newest", "replace").await;
    assert_eq!(replaced.json()["outcome"], "replaced");
    assert_eq!(replaced.json()["node"]["id"], file_id.as_str());

    assert_eq!(server.download(&ann, &file_id).await.body.as_ref(), b"newest");
    let versions = server.get(&ann, &format!("/api/v1/files/{file_id}/versions")).await;
    assert_eq!(versions.json().as_array().unwrap().len(), 2);

    let mut names = server.child_names(&ann, ROOT).await;
    names.sort();
    assert_eq!(names, vec!["notes (1).txt", "notes.txt"]);
}

#[tokio::test]
async fn folders_can_be_renamed_and_moved_but_not_into_themselves() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let projects = server.create_folder(&ann, ROOT, "Projects").await;
    let drafts = server.create_folder(&ann, ROOT, "Drafts").await;
    let inner = server.create_folder(&ann, &drafts, "Inner").await;

    let moved = server
        .send_json(&ann, Method::PATCH, &format!("/api/v1/nodes/{drafts}"), json!({ "parent_id": projects }))
        .await;
    assert_eq!(moved.status, StatusCode::OK);
    assert_eq!(server.child_names(&ann, &projects).await, vec!["Drafts"]);

    let into_itself = server
        .send_json(&ann, Method::PATCH, &format!("/api/v1/nodes/{projects}"), json!({ "parent_id": inner }))
        .await;
    assert_eq!(into_itself.status, StatusCode::BAD_REQUEST);

    let renamed = server
        .send_json(&ann, Method::PATCH, &format!("/api/v1/nodes/{projects}"), json!({ "name": "Work" }))
        .await;
    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(server.child_names(&ann, ROOT).await, vec!["Work"]);
}

#[tokio::test]
async fn invalid_names_are_rejected() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    for bad_name in ["a/b", "..", ".", "", "nul\u{0}byte"] {
        let response = server
            .send_json(&ann, Method::POST, "/api/v1/nodes", json!({ "parent_id": ROOT, "name": bad_name }))
            .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "name {bad_name:?} should be refused");
    }
}

#[tokio::test]
async fn trash_hides_items_until_restored_and_permanent_delete_removes_them() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let folder = server.create_folder(&ann, ROOT, "Old stuff").await;
    let file_id = server.upload_new(&ann, &folder, "letter.txt", b"Dear Bob").await;

    let trashed = server.send(Some(&ann), Method::DELETE, &format!("/api/v1/nodes/{folder}"), Body::empty(), None).await;
    assert!(trashed.status.is_success());
    assert!(server.child_names(&ann, ROOT).await.is_empty());
    assert_eq!(server.download(&ann, &file_id).await.status, StatusCode::NOT_FOUND);

    let trash = server.get(&ann, "/api/v1/trash").await.json();
    assert_eq!(trash.as_array().unwrap().len(), 1);
    assert_eq!(trash[0]["name"], "Old stuff");

    let restored = server.send(Some(&ann), Method::POST, &format!("/api/v1/nodes/{folder}/restore"), Body::empty(), None).await;
    assert!(restored.status.is_success());
    assert_eq!(server.download(&ann, &file_id).await.body.as_ref(), b"Dear Bob");

    server.send(Some(&ann), Method::DELETE, &format!("/api/v1/nodes/{folder}"), Body::empty(), None).await;
    let removed = server
        .send(Some(&ann), Method::DELETE, &format!("/api/v1/nodes/{folder}?permanent=true"), Body::empty(), None)
        .await;
    assert!(removed.status.is_success());
    assert!(server.get(&ann, "/api/v1/trash").await.json().as_array().unwrap().is_empty());
    assert_eq!(server.get(&ann, &format!("/api/v1/nodes/{folder}")).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn copies_have_the_same_contents_in_the_new_place() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let archive = server.create_folder(&ann, ROOT, "Archive").await;
    let file_id = server.upload_new(&ann, ROOT, "report.txt", REPORT).await;

    let copied = server
        .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/copy"), json!({ "parent_id": archive }))
        .await;
    assert!(copied.status.is_success(), "copy failed: {}", String::from_utf8_lossy(&copied.body));
    let copy_id = copied.json()["node"]["id"].as_str().unwrap().to_string();
    assert_ne!(copy_id, file_id);
    assert_eq!(server.download(&ann, &copy_id).await.body.as_ref(), REPORT);
    assert_eq!(server.child_names(&ann, &archive).await, vec!["report.txt"]);
}

#[tokio::test]
async fn folder_listings_come_folders_first_in_name_order() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    server.upload_new(&ann, ROOT, "b.txt", b"b").await;
    server.create_folder(&ann, ROOT, "zebra").await;
    server.upload_new(&ann, ROOT, "A.txt", b"a").await;
    server.create_folder(&ann, ROOT, "Apples").await;

    assert_eq!(server.child_names(&ann, ROOT).await, vec!["Apples", "zebra", "A.txt", "b.txt"]);
}

#[tokio::test]
async fn blank_office_files_are_created_with_unique_names() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    for (kind, expected) in [
        ("document", "Untitled document.docx"),
        ("spreadsheet", "Untitled spreadsheet.xlsx"),
        ("presentation", "Untitled presentation.pptx"),
    ] {
        let created = server
            .send_json(&ann, Method::POST, "/api/v1/files/blank", serde_json::json!({ "parent": ROOT, "kind": kind }))
            .await;
        assert_eq!(created.status, StatusCode::CREATED);
        assert_eq!(created.json()["name"], expected);
        let file_id = created.json()["id"].as_str().unwrap().to_string();
        let download = server.download(&ann, &file_id).await;
        assert!(download.body.starts_with(b"PK"));
    }
    let again = server
        .send_json(&ann, Method::POST, "/api/v1/files/blank", serde_json::json!({ "parent": ROOT, "kind": "document" }))
        .await;
    assert_eq!(again.json()["name"], "Untitled document (1).docx");
}

#[tokio::test]
async fn the_whole_drive_downloads_as_one_zip_unless_turned_off() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let empty = server.get(&ann, "/api/v1/archive/drive").await;
    assert_eq!(empty.status, StatusCode::BAD_REQUEST);

    let folder = server.create_folder(&ann, ROOT, "Projects").await;
    server.upload_new(&ann, &folder, "plan.txt", b"inside").await;
    server.upload_new(&ann, ROOT, "notes.txt", b"top").await;

    let archive = server.get(&ann, "/api/v1/archive/drive").await;
    assert_eq!(archive.status, StatusCode::OK);
    assert!(archive.header("content-disposition").unwrap().contains("My Drive.zip"));
    let text = String::from_utf8_lossy(&archive.body).into_owned();
    assert!(text.contains("Projects/plan.txt"));
    assert!(text.contains("notes.txt"));

    let mut settings = server.state().settings();
    settings.allow_drive_download = false;
    *server.state().settings.write().unwrap() = settings;
    let refused = server.get(&ann, "/api/v1/archive/drive").await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn storage_is_split_by_file_type() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    server.upload_new(&ann, ROOT, "report.txt", REPORT).await;
    server.upload_new(&ann, ROOT, "notes.txt", b"short").await;
    server.upload_new(&ann, ROOT, "main.rs", b"fn main() {}").await;

    let storage = server.get(&ann, "/api/v1/me/storage").await;
    assert_eq!(storage.status, StatusCode::OK);
    let categories = storage.json()["categories"].as_array().cloned().unwrap();
    let text = categories.iter().find(|entry| entry["category"] == "text").unwrap();
    assert_eq!(text["file_count"], 2);
    assert_eq!(text["bytes"], (REPORT.len() + 5) as i64);
    let code = categories.iter().find(|entry| entry["category"] == "code").unwrap();
    assert_eq!(code["bytes"], 12);
    assert_eq!(categories[0]["category"], "text");
}

#[tokio::test]
async fn admins_see_storage_by_type_for_everyone() {
    let server = TestServer::start().await;
    let admin = server.add_admin("admin@example.com").await;
    let ann = server.add_user("ann@example.com").await;
    server.upload_new(&admin, ROOT, "report.txt", REPORT).await;
    server.upload_new(&ann, ROOT, "main.rs", b"fn main() {}").await;

    let usage = server.get(&admin, "/api/v1/admin/storage/usage").await;
    assert_eq!(usage.status, StatusCode::OK);
    let body = usage.json();
    assert_eq!(body["current_bytes"], (REPORT.len() + 12) as i64);
    let categories = body["categories"].as_array().cloned().unwrap();
    assert!(categories.iter().any(|entry| entry["category"] == "text" && entry["bytes"] == REPORT.len() as i64));
    assert!(categories.iter().any(|entry| entry["category"] == "code" && entry["bytes"] == 12));

    let refused = server.get(&ann, "/api/v1/admin/storage/usage").await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND);
}
