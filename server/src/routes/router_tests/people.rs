use axum::http::StatusCode;

use super::harness::TestServer;

fn emails(response: &serde_json::Value) -> Vec<String> {
    response
        .as_array()
        .unwrap()
        .iter()
        .map(|person| person["email"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn an_empty_search_lists_everyone_else() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    server.add_user("bob@example.com").await;
    server.add_user("cara@example.com").await;

    let listed = server.get(&ann, "/api/v1/people").await;
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(emails(&listed.json()), vec!["bob@example.com", "cara@example.com"]);

    let searched = server.get(&ann, "/api/v1/people?q=b").await;
    assert_eq!(emails(&searched.json()), vec!["bob@example.com"]);
}

#[tokio::test]
async fn admins_can_turn_off_the_people_list() {
    let server = TestServer::start().await;
    let admin = server.add_admin("admin@example.com").await;
    let ann = server.add_user("ann@example.com").await;
    server.add_user("bob@example.com").await;
    let mut settings = server.state().settings();
    settings.people_directory_enabled = false;
    *server.state().settings.write().unwrap() = settings;

    let hidden = server.get(&ann, "/api/v1/people?q=bob").await;
    assert_eq!(hidden.status, StatusCode::OK);
    assert!(emails(&hidden.json()).is_empty());

    let for_admin = server.get(&admin, "/api/v1/people?q=bob").await;
    assert_eq!(emails(&for_admin.json()), vec!["bob@example.com"]);
}
