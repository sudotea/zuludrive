use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::json;

use super::harness::{TestServer, TestUser};
use crate::clock::now_unix;
use crate::db::nodes::{self, TrashExpiry};

struct SharedGroup {
    server: TestServer,
    manager: TestUser,
    member: TestUser,
    group_id: String,
    file_id: String,
}

async fn remove(server: &TestServer, user: &TestUser, path: &str) -> StatusCode {
    server.send(Some(user), Method::DELETE, path, Body::empty(), None).await.status
}

async fn trashed_count(server: &TestServer, user: &TestUser, path: &str) -> usize {
    server.get(user, path).await.json().as_array().unwrap().len()
}

async fn group_with_trashed_file() -> SharedGroup {
    let server = TestServer::start().await;
    let manager = server.add_user("ann@example.com").await;
    let member = server.add_user("bob@example.com").await;
    let group = server.send_json(&manager, Method::POST, "/api/v1/groups", json!({ "name": "Design" })).await;
    let group_id = group.json()["id"].as_str().unwrap().to_string();
    let added = server
        .send_json(
            &manager,
            Method::POST,
            &format!("/api/v1/groups/{group_id}/members"),
            json!({ "email": "bob@example.com" }),
        )
        .await;
    assert_eq!(added.status, StatusCode::OK);

    let file_id = server.upload_new(&member, &format!("group:{group_id}"), "plan.txt", b"plan").await;
    assert!(remove(&server, &member, &format!("/api/v1/nodes/{file_id}")).await.is_success());
    SharedGroup { server, manager, member, group_id, file_id }
}

#[tokio::test]
async fn group_files_stay_out_of_personal_trash() {
    let shared = group_with_trashed_file().await;
    let group_trash = format!("/api/v1/groups/{}/trash", shared.group_id);

    for user in [&shared.manager, &shared.member] {
        assert_eq!(trashed_count(&shared.server, user, "/api/v1/trash").await, 0);
        assert!(remove(&shared.server, user, "/api/v1/me/trash").await.is_success());
        assert_eq!(trashed_count(&shared.server, user, &group_trash).await, 1);
    }

    let outsider = shared.server.add_user("cara@example.com").await;
    assert_eq!(shared.server.get(&outsider, &group_trash).await.status, StatusCode::NOT_FOUND);
    assert_eq!(remove(&shared.server, &outsider, &group_trash).await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn members_restore_but_only_managers_erase() {
    let shared = group_with_trashed_file().await;
    let group_trash = format!("/api/v1/groups/{}/trash", shared.group_id);
    let file = format!("/api/v1/nodes/{}", shared.file_id);
    let erase = format!("{file}?permanent=true");

    assert_eq!(remove(&shared.server, &shared.member, &erase).await, StatusCode::FORBIDDEN);
    assert_eq!(remove(&shared.server, &shared.member, &group_trash).await, StatusCode::FORBIDDEN);

    let restored = shared
        .server
        .send(Some(&shared.member), Method::POST, &format!("{file}/restore"), Body::empty(), None)
        .await;
    assert!(restored.status.is_success());
    assert_eq!(remove(&shared.server, &shared.member, &erase).await, StatusCode::FORBIDDEN);

    assert!(remove(&shared.server, &shared.member, &file).await.is_success());
    assert_eq!(remove(&shared.server, &shared.manager, &group_trash).await, StatusCode::OK);
    assert_eq!(trashed_count(&shared.server, &shared.manager, &group_trash).await, 0);
}

#[tokio::test]
async fn group_trash_follows_its_own_retention() {
    let shared = group_with_trashed_file().await;
    let path = format!("/api/v1/groups/{}/trash/settings", shared.group_id);

    let refused = shared.server.send_json(&shared.member, Method::PUT, &path, json!({ "retention_days": 7 })).await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let invalid = shared.server.send_json(&shared.manager, Method::PUT, &path, json!({ "retention_days": 3 })).await;
    assert_eq!(invalid.status, StatusCode::BAD_REQUEST);
    let saved = shared.server.send_json(&shared.manager, Method::PUT, &path, json!({ "retention_days": 7 })).await;
    assert_eq!(saved.json()["trash_retention_days"], 7);

    let database = &shared.server.state().database;
    let expired_after = |days: i64, server_days: Option<i64>| async move {
        let expiry = TrashExpiry {
            now: now_unix() + days * 86_400 + 60,
            server_days,
            preferences_key: "ui",
            limit: 10,
        };
        nodes::list_expired_trash(&database.reader, database.kind, &expiry).await.unwrap().len()
    };
    assert_eq!(expired_after(6, Some(30)).await, 0);
    assert_eq!(expired_after(7, Some(30)).await, 1);
    assert_eq!(expired_after(7, None).await, 1);
    assert_eq!(expired_after(1, Some(1)).await, 1);
}
