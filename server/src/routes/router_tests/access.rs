use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, COOKIE};
use axum::http::{Method, StatusCode};
use serde_json::json;

use super::harness::TestServer;

const ROOT: &str = "root";

#[tokio::test]
async fn signed_out_requests_are_refused() {
    let server = TestServer::start().await;
    let response = server
        .send(None, Method::GET, "/api/v1/nodes/root/children", Body::empty(), None)
        .await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn other_peoples_files_stay_hidden() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;
    let private_folder = server.create_folder(&ann, ROOT, "Private").await;
    let file_id = server.upload_new(&ann, &private_folder, "diary.txt", b"secret").await;

    assert!(server.child_names(&bob, ROOT).await.is_empty());
    assert_eq!(server.get(&bob, &format!("/api/v1/nodes/{file_id}")).await.status, StatusCode::NOT_FOUND);
    assert_eq!(server.download(&bob, &file_id).await.status, StatusCode::NOT_FOUND);
    assert_eq!(
        server.get(&bob, &format!("/api/v1/nodes/{private_folder}/children")).await.status,
        StatusCode::NOT_FOUND
    );

    let upload_into_theirs = server.upload(&bob, &private_folder, "intruder.txt", b"hello", "fail").await;
    assert_eq!(upload_into_theirs.status, StatusCode::NOT_FOUND);

    let rename_theirs = server
        .send_json(&bob, Method::PATCH, &format!("/api/v1/nodes/{file_id}"), json!({ "name": "mine.txt" }))
        .await;
    assert_eq!(rename_theirs.status, StatusCode::NOT_FOUND);

    let delete_theirs = server.send(Some(&bob), Method::DELETE, &format!("/api/v1/nodes/{file_id}"), Body::empty(), None).await;
    assert_eq!(delete_theirs.status, StatusCode::NOT_FOUND);

    assert_eq!(server.download(&ann, &file_id).await.body.as_ref(), b"secret");
}

#[tokio::test]
async fn changes_without_the_csrf_token_are_refused() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let cookie_only = server
        .send_with_headers(
            None,
            Method::POST,
            "/api/v1/nodes",
            Body::from(json!({ "parent_id": ROOT, "name": "Sneaky" }).to_string()),
            None,
            &[(CONTENT_TYPE.as_str(), "application/json"), (COOKIE.as_str(), ann.cookie())],
        )
        .await;
    assert_eq!(cookie_only.status, StatusCode::FORBIDDEN);
    assert!(server.child_names(&ann, ROOT).await.is_empty());
}

#[tokio::test]
async fn changes_from_another_site_are_refused() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let response = server
        .send_with_headers(
            Some(&ann),
            Method::POST,
            "/api/v1/nodes",
            Body::from(json!({ "parent_id": ROOT, "name": "Cross site" }).to_string()),
            Some("application/json"),
            &[("origin", "https://evil.example"), ("host", "drive.example.com")],
        )
        .await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert!(server.child_names(&ann, ROOT).await.is_empty());
}
