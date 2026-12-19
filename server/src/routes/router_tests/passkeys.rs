use axum::body::Body;
use axum::http::{Method, StatusCode};
use serde_json::json;

use super::harness::{TestServer, json_body};
use crate::test_support::TEST_PASSWORD;

const PUBLIC_URL: &str = "https://drive.example.com";

#[tokio::test]
async fn passkeys_are_unavailable_without_a_public_address() {
    let server = TestServer::start().await;
    let alice = server.add_user("alice@example.com").await;

    let list = server.get(&alice, "/api/v1/me/passkeys").await;
    assert_eq!(list.status, StatusCode::OK);
    assert_eq!(list.json()["available"], false);

    let register = server.send(Some(&alice), Method::POST, "/api/v1/me/passkeys/register", Body::empty(), None).await;
    assert_eq!(register.status, StatusCode::FORBIDDEN);

    let passwordless = server.send(None, Method::POST, "/api/v1/session/passkey", Body::empty(), None).await;
    assert_eq!(passwordless.status, StatusCode::FORBIDDEN);

    let site = server.send(None, Method::GET, "/api/v1/site", Body::empty(), None).await;
    assert_eq!(site.json()["passkeys_available"], false);
}

#[tokio::test]
async fn registration_asks_for_a_discoverable_passkey_for_the_user() {
    let server = TestServer::start_with_public_url(Some(PUBLIC_URL)).await;
    let alice = server.add_user("alice@example.com").await;

    let list = server.get(&alice, "/api/v1/me/passkeys").await;
    assert_eq!(list.json()["available"], true);
    assert_eq!(list.json()["passkeys"], json!([]));

    let register = server.send(Some(&alice), Method::POST, "/api/v1/me/passkeys/register", Body::empty(), None).await;
    assert_eq!(register.status, StatusCode::OK);
    let challenge = register.json();
    assert!(challenge["ceremony_token"].as_str().is_some_and(|token| !token.is_empty()));
    let public_key = &challenge["options"]["publicKey"];
    assert_eq!(public_key["rp"]["id"], "drive.example.com");
    assert_eq!(public_key["user"]["name"], "alice@example.com");
    assert_eq!(public_key["authenticatorSelection"]["residentKey"], "required");
}

#[tokio::test]
async fn passwordless_sign_in_starts_with_a_challenge() {
    let server = TestServer::start_with_public_url(Some(PUBLIC_URL)).await;

    let start = server.send(None, Method::POST, "/api/v1/session/passkey", Body::empty(), None).await;
    assert_eq!(start.status, StatusCode::OK);
    let challenge = start.json();
    assert!(challenge["options"]["publicKey"]["challenge"].as_str().is_some());

    let unknown_ceremony = json!({
        "ceremony_token": "not-a-real-token",
        "credential": {
            "id": "AAAA",
            "rawId": "AAAA",
            "type": "public-key",
            "response": { "authenticatorData": "AAAA", "clientDataJSON": "AAAA", "signature": "AAAA", "userHandle": null },
            "extensions": {}
        }
    });
    let finish = server
        .send(None, Method::POST, "/api/v1/session/passkey/finish", json_body(&unknown_ceremony), Some("application/json"))
        .await;
    assert_eq!(finish.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn second_factor_options_need_a_pending_sign_in() {
    let server = TestServer::start_with_public_url(Some(PUBLIC_URL)).await;

    let body = json!({ "challenge_token": "not-a-real-token" });
    let options = server
        .send(None, Method::POST, "/api/v1/session/two-factor/options", json_body(&body), Some("application/json"))
        .await;
    assert_eq!(options.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn unknown_passkeys_cannot_be_renamed_or_removed() {
    let server = TestServer::start_with_public_url(Some(PUBLIC_URL)).await;
    let alice = server.add_user("alice@example.com").await;

    let rename = server
        .send_json(&alice, Method::PATCH, "/api/v1/me/passkeys/missing", json!({ "name": "Laptop" }))
        .await;
    assert_eq!(rename.status, StatusCode::NOT_FOUND);

    let remove = server
        .send_json(&alice, Method::DELETE, "/api/v1/me/passkeys/missing", json!({ "password": TEST_PASSWORD }))
        .await;
    assert_eq!(remove.status, StatusCode::NOT_FOUND);
}
