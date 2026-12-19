use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::json;

use super::harness::TestServer;

const ROOT: &str = "root";

#[tokio::test]
async fn people_with_access_can_discuss_a_file() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;
    let carol = server.add_user("carol@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "plan.docx", b"draft").await;
    let shared = server
        .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/grants"), json!({ "email": "bob@example.com", "role": "commenter" }))
        .await;
    assert_eq!(shared.status, StatusCode::CREATED);

    let outsider = server
        .send_json(&carol, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "hi" }))
        .await;
    assert_eq!(outsider.status, StatusCode::NOT_FOUND);

    let question = server
        .send_json(&bob, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "Is page 2 final?" }))
        .await;
    assert_eq!(question.status, StatusCode::CREATED);
    let thread_id = question.json()["id"].as_str().unwrap().to_string();

    let reply = server
        .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "Yes, @bob@example.com", "thread_id": thread_id }))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);

    let notifications = server.get(&ann, "/api/v1/notifications").await.json();
    assert!(notifications["items"][0]["title"].as_str().unwrap().contains("commented on plan.docx"));
    let bob_notifications = server.get(&bob, "/api/v1/notifications").await.json();
    assert!(
        bob_notifications["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["title"].as_str().unwrap_or_default().contains("replied"))
    );

    let listing = server.get(&ann, &format!("/api/v1/nodes/{file_id}/comments")).await.json();
    assert_eq!(listing["threads"].as_array().unwrap().len(), 1);
    assert_eq!(listing["threads"][0]["replies"][0]["body"], "Yes, @bob@example.com");
    assert_eq!(listing["threads"][0]["comment"]["can_edit"], false);
    assert_eq!(listing["threads"][0]["comment"]["can_delete"], true);

    let children = server.get(&ann, "/api/v1/nodes/root/children").await.json();
    assert_eq!(children["items"][0]["comment_count"], 1);

    let resolved = server
        .send_json(&ann, Method::PUT, &format!("/api/v1/comments/{thread_id}/resolved"), json!({ "resolved": true }))
        .await;
    assert_eq!(resolved.status, StatusCode::NO_CONTENT);
    let children = server.get(&ann, "/api/v1/nodes/root/children").await.json();
    assert_eq!(children["items"][0]["comment_count"], 0);
}

#[tokio::test]
async fn only_authors_edit_and_viewers_cannot_delete_others_comments() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "notes.txt", b"text").await;
    server
        .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/grants"), json!({ "email": "bob@example.com", "role": "viewer" }))
        .await;
    let comment = server
        .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "Owner note" }))
        .await;
    let comment_id = comment.json()["id"].as_str().unwrap().to_string();

    let edit = server.send_json(&bob, Method::PATCH, &format!("/api/v1/comments/{comment_id}"), json!({ "body": "changed" })).await;
    assert_eq!(edit.status, StatusCode::FORBIDDEN);
    let delete = server.send(Some(&bob), Method::DELETE, &format!("/api/v1/comments/{comment_id}"), Body::empty(), None).await;
    assert_eq!(delete.status, StatusCode::FORBIDDEN);

    let own_edit = server.send_json(&ann, Method::PATCH, &format!("/api/v1/comments/{comment_id}"), json!({ "body": "Owner note, updated" })).await;
    assert_eq!(own_edit.status, StatusCode::NO_CONTENT);
    let listing = server.get(&ann, &format!("/api/v1/nodes/{file_id}/comments")).await.json();
    assert_eq!(listing["threads"][0]["comment"]["body"], "Owner note, updated");
    assert!(listing["threads"][0]["comment"]["edited_at"].is_i64());
}

#[tokio::test]
async fn viewers_read_comments_but_only_commenters_add_them() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let viewer = server.add_user("vic@example.com").await;
    let commenter = server.add_user("cora@example.com").await;
    let file_id = server.upload_new(&ann, ROOT, "draft.docx", b"text").await;
    for (email, role) in [("vic@example.com", "viewer"), ("cora@example.com", "commenter")] {
        let shared = server
            .send_json(&ann, Method::POST, &format!("/api/v1/nodes/{file_id}/grants"), json!({ "email": email, "role": role }))
            .await;
        assert_eq!(shared.status, StatusCode::CREATED);
    }

    let refused = server
        .send_json(&viewer, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "Can I say something?" }))
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    let accepted = server
        .send_json(&commenter, Method::POST, &format!("/api/v1/nodes/{file_id}/comments"), json!({ "body": "Typo in line 3" }))
        .await;
    assert_eq!(accepted.status, StatusCode::CREATED);

    let viewer_listing = server.get(&viewer, &format!("/api/v1/nodes/{file_id}/comments")).await.json();
    assert_eq!(viewer_listing["can_comment"], false);
    assert_eq!(viewer_listing["threads"][0]["comment"]["body"], "Typo in line 3");
    let commenter_listing = server.get(&commenter, &format!("/api/v1/nodes/{file_id}/comments")).await.json();
    assert_eq!(commenter_listing["can_comment"], true);

    let rename = server
        .send_json(&commenter, Method::PATCH, &format!("/api/v1/nodes/{file_id}"), json!({ "name": "mine.docx" }))
        .await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);
}
