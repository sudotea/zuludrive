use axum::body::Body;
use axum::http::{Method, StatusCode};

use super::harness::{TestResponse, TestServer, TestUser};
use crate::clock::now_unix;
use crate::wopi::token::{self, AccessGrant};

const ROOT: &str = "root";

async fn token_for(server: &TestServer, user: &TestUser, file_id: &str, can_write: bool) -> String {
    let me = server.get(user, "/api/v1/me").await.json();
    let grant = AccessGrant {
        file_id: file_id.to_string(),
        user_id: me["id"].as_str().unwrap().to_string(),
        can_write,
        suggest_only: false,
        expires_at: now_unix() + 600,
    };
    token::issue(&server.state().secret_key, &grant)
}

async fn wopi(server: &TestServer, method: Method, path: &str, body: &[u8], headers: &[(&str, &str)]) -> TestResponse {
    server
        .send_with_headers(None, method, path, Body::from(body.to_vec()), None, headers)
        .await
}

#[tokio::test]
async fn office_servers_can_read_lock_and_save_files() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "plan.docx", b"first draft").await;
    let token = token_for(&server, &ann, &file_id, true).await;
    let info_path = format!("/wopi/files/{file_id}?access_token={token}");
    let contents_path = format!("/wopi/files/{file_id}/contents?access_token={token}");

    let info = wopi(&server, Method::GET, &info_path, b"", &[]).await;
    assert_eq!(info.status, StatusCode::OK);
    assert_eq!(info.json()["BaseFileName"], "plan.docx");
    assert_eq!(info.json()["UserCanWrite"], true);
    assert_eq!(info.json()["Size"], 11);

    let locked = wopi(&server, Method::POST, &info_path, b"", &[("x-wopi-override", "LOCK"), ("x-wopi-lock", "lock-a")]).await;
    assert_eq!(locked.status, StatusCode::OK);

    let blocked = wopi(&server, Method::POST, &contents_path, b"other", &[("x-wopi-override", "PUT"), ("x-wopi-lock", "lock-b")]).await;
    assert_eq!(blocked.status, StatusCode::CONFLICT);
    assert_eq!(blocked.header("x-wopi-lock"), Some("lock-a"));

    let saved = wopi(&server, Method::POST, &contents_path, b"second draft", &[("x-wopi-override", "PUT"), ("x-wopi-lock", "lock-a")]).await;
    assert_eq!(saved.status, StatusCode::OK);
    assert!(saved.header("x-wopi-itemversion").is_some());

    let read = wopi(&server, Method::GET, &contents_path, b"", &[]).await;
    assert_eq!(read.body.as_ref(), b"second draft");

    let current = wopi(&server, Method::POST, &info_path, b"", &[("x-wopi-override", "GET_LOCK")]).await;
    assert_eq!(current.header("x-wopi-lock"), Some("lock-a"));
    let unlocked = wopi(&server, Method::POST, &info_path, b"", &[("x-wopi-override", "UNLOCK"), ("x-wopi-lock", "lock-a")]).await;
    assert_eq!(unlocked.status, StatusCode::OK);

    let versions = server.get(&ann, &format!("/api/v1/files/{file_id}/versions")).await.json();
    assert_eq!(versions.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn read_only_and_bad_tokens_are_refused() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "plan.docx", b"draft").await;
    let read_only = token_for(&server, &ann, &file_id, false).await;

    let info = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={read_only}"), b"", &[]).await;
    assert_eq!(info.json()["UserCanWrite"], false);
    let save = wopi(
        &server,
        Method::POST,
        &format!("/wopi/files/{file_id}/contents?access_token={read_only}"),
        b"changed",
        &[("x-wopi-override", "PUT")],
    )
    .await;
    assert_eq!(save.status, StatusCode::UNAUTHORIZED);

    let forged = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token=forged.token"), b"", &[]).await;
    assert_eq!(forged.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn two_people_can_edit_the_same_shared_file() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "notes.docx", b"shared draft").await;
    let shared = server
        .send_json(
            &ann,
            Method::POST,
            &format!("/api/v1/nodes/{file_id}/grants"),
            serde_json::json!({ "email": "bob@example.com", "role": "editor" }),
        )
        .await;
    assert_eq!(shared.status, StatusCode::CREATED);

    let ann_token = token_for(&server, &ann, &file_id, true).await;
    let bob_token = token_for(&server, &bob, &file_id, true).await;
    let ann_info = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={ann_token}"), b"", &[]).await.json();
    let bob_info = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={bob_token}"), b"", &[]).await.json();
    assert_ne!(ann_info["UserId"], bob_info["UserId"]);
    assert_eq!(bob_info["UserCanWrite"], true);
    assert_eq!(ann_info["Version"], bob_info["Version"]);

    let lock = [("x-wopi-override", "LOCK"), ("x-wopi-lock", "session-1")];
    assert_eq!(wopi(&server, Method::POST, &format!("/wopi/files/{file_id}?access_token={ann_token}"), b"", &lock).await.status, StatusCode::OK);
    let save = [("x-wopi-override", "PUT"), ("x-wopi-lock", "session-1")];
    let saved = wopi(&server, Method::POST, &format!("/wopi/files/{file_id}/contents?access_token={bob_token}"), b"edited by bob", &save).await;
    assert_eq!(saved.status, StatusCode::OK);
    assert!(saved.json()["LastModifiedTime"].as_str().is_some());
}

#[tokio::test]
async fn saves_over_changes_made_elsewhere_are_refused_until_confirmed() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "plan.xlsx", b"first").await;
    let token = token_for(&server, &ann, &file_id, true).await;
    let info_path = format!("/wopi/files/{file_id}?access_token={token}");
    let contents_path = format!("/wopi/files/{file_id}/contents?access_token={token}");
    let opened_time = wopi(&server, Method::GET, &info_path, b"", &[]).await.json()["LastModifiedTime"]
        .as_str()
        .unwrap()
        .to_string();

    let matching = wopi(&server, Method::POST, &contents_path, b"second", &[("x-wopi-override", "PUT"), ("x-cool-wopi-timestamp", &opened_time)]).await;
    assert_eq!(matching.status, StatusCode::OK);
    let saved_time = matching.json()["LastModifiedTime"].as_str().unwrap().to_string();

    let stale_time = "2000-01-01T00:00:00Z";
    let stale = wopi(&server, Method::POST, &contents_path, b"third", &[("x-wopi-override", "PUT"), ("x-cool-wopi-timestamp", stale_time)]).await;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert_eq!(stale.json()["COOLStatusCode"], 1010);

    let confirmed = wopi(&server, Method::POST, &contents_path, b"third", &[("x-wopi-override", "PUT"), ("x-cool-wopi-timestamp", &saved_time)]).await;
    assert_eq!(confirmed.status, StatusCode::OK);
    let forced = wopi(&server, Method::POST, &contents_path, b"fourth", &[("x-wopi-override", "PUT")]).await;
    assert_eq!(forced.status, StatusCode::OK);
    assert_eq!(wopi(&server, Method::GET, &contents_path, b"", &[]).await.body.as_ref(), b"fourth");
}

#[tokio::test]
async fn commenters_save_only_through_suggest_tokens() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let cora = server.add_user("cora@example.com").await;
    let vic = server.add_user("vic@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "report.docx", b"original").await;
    for (email, role) in [("cora@example.com", "commenter"), ("vic@example.com", "viewer")] {
        server
            .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/grants"), serde_json::json!({ "email": email, "role": role }))
            .await;
    }

    let suggest_token = |user_id: String| AccessGrant {
        file_id: file_id.clone(),
        user_id,
        can_write: true,
        suggest_only: true,
        expires_at: now_unix() + 600,
    };
    let cora_id = server.get(&cora, "/api/v1/me").await.json()["id"].as_str().unwrap().to_string();
    let vic_id = server.get(&vic, "/api/v1/me").await.json()["id"].as_str().unwrap().to_string();
    let cora_token = token::issue(&server.state().secret_key, &suggest_token(cora_id));
    let vic_token = token::issue(&server.state().secret_key, &suggest_token(vic_id));

    let info = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={cora_token}"), b"", &[]).await.json();
    assert_eq!(info["UserCanWrite"], true);
    assert_eq!(info["EnableShare"], false);
    let saved = wopi(
        &server,
        Method::POST,
        &format!("/wopi/files/{file_id}/contents?access_token={cora_token}"),
        b"original with tracked changes",
        &[("x-wopi-override", "PUT")],
    )
    .await;
    assert_eq!(saved.status, StatusCode::OK);

    let viewer_attempt = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={vic_token}"), b"", &[]).await;
    assert_eq!(viewer_attempt.status, StatusCode::NOT_FOUND);

    let full_edit_for_commenter = token_for(&server, &cora, &file_id, true).await;
    let refused = wopi(&server, Method::GET, &format!("/wopi/files/{file_id}?access_token={full_edit_for_commenter}"), b"", &[]).await;
    assert_eq!(refused.status, StatusCode::NOT_FOUND);
}
