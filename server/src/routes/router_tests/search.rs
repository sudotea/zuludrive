use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use super::harness::TestServer;
use crate::services::content_index;

const ROOT: &str = "root";

fn result_names(results: &Value) -> Vec<String> {
    results["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn text_inside_files_is_found_with_a_snippet() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let notes_id = server
        .upload_new(&ann, ROOT, "notes.txt", b"Plans for the quarterly zebra migration review")
        .await;
    server.upload_new(&ann, ROOT, "zebra.png", b"not really an image").await;
    server.upload_new(&ann, ROOT, "other.txt", b"nothing to see").await;

    let indexed = content_index::index_batch(server.state()).await.unwrap();
    assert_eq!(indexed, 3);

    let search = server.get(&ann, "/api/v1/search?q=zebra").await;
    assert_eq!(search.status, StatusCode::OK);
    let results = search.json();
    let mut names = result_names(&results);
    names.sort();
    assert_eq!(names, vec!["notes.txt", "zebra.png"]);
    assert_eq!(result_names(&results)[0], "zebra.png");
    let snippet = results["snippets"][&notes_id].as_str().unwrap();
    assert!(snippet.contains("\u{2}zebra\u{3}"));
}

#[tokio::test]
async fn other_peoples_file_text_stays_hidden() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;
    server.upload_new(&ann, ROOT, "secret.txt", b"the hidden walrus plan").await;
    content_index::index_batch(server.state()).await.unwrap();

    let search = server.get(&bob, "/api/v1/search?q=walrus&owner=anyone").await;
    assert_eq!(result_names(&search.json()), Vec::<String>::new());
}

#[tokio::test]
async fn opened_files_show_in_recent_and_filters() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let old_id = server.upload_new(&ann, ROOT, "old.txt", b"one").await;
    server.upload_new(&ann, ROOT, "new.txt", b"two").await;

    let opened = server
        .send(Some(&ann), Method::POST, &format!("/api/v1/nodes/{old_id}/opened"), Body::empty(), None)
        .await;
    assert_eq!(opened.status, StatusCode::NO_CONTENT);

    let filtered = server.get(&ann, "/api/v1/search?opened=today").await;
    assert_eq!(result_names(&filtered.json()), vec!["old.txt"]);

    let recent = server.get(&ann, "/api/v1/recent").await;
    let names: Vec<String> = recent
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names.len(), 2);
}

#[tokio::test]
async fn saved_searches_can_be_added_renamed_and_removed() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let bob = server.add_user("bob@example.com").await;

    let created = server
        .send_json(&ann, Method::POST, "/api/v1/me/saved-searches", json!({ "name": "PDFs", "query": "?type=pdf" }))
        .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let search_id = created.json()["id"].as_str().unwrap().to_string();
    assert_eq!(created.json()["query"], "type=pdf");

    let renamed = server
        .send_json(&ann, Method::PATCH, &format!("/api/v1/me/saved-searches/{search_id}"), json!({ "name": "All PDFs" }))
        .await;
    assert_eq!(renamed.status, StatusCode::NO_CONTENT);
    let list = server.get(&ann, "/api/v1/me/saved-searches").await;
    assert_eq!(list.json()[0]["name"], "All PDFs");

    let theirs = server
        .send(Some(&bob), Method::DELETE, &format!("/api/v1/me/saved-searches/{search_id}"), Body::empty(), None)
        .await;
    assert_eq!(theirs.status, StatusCode::NOT_FOUND);

    let removed = server
        .send(Some(&ann), Method::DELETE, &format!("/api/v1/me/saved-searches/{search_id}"), Body::empty(), None)
        .await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert_eq!(server.get(&ann, "/api/v1/me/saved-searches").await.json(), json!([]));
}
