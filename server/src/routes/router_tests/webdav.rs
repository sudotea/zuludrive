use axum::body::Body;
use axum::http::{Method, StatusCode};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::harness::{TestResponse, TestServer};
use crate::test_support::TEST_PASSWORD;

const EMAIL: &str = "ann@example.com";

async fn dav_server() -> TestServer {
    let server = TestServer::start_with(|config| config.webdav.enabled = true).await;
    server.add_user(EMAIL).await;
    server
}

fn method(name: &str) -> Method {
    Method::from_bytes(name.as_bytes()).unwrap()
}

async fn dav(server: &TestServer, method_name: &str, path: &str, body: &[u8], extra: &[(&str, &str)]) -> TestResponse {
    let authorization = format!("Basic {}", STANDARD.encode(format!("{EMAIL}:{TEST_PASSWORD}")));
    let mut headers = vec![("authorization", authorization.as_str())];
    headers.extend_from_slice(extra);
    server
        .send_with_headers(None, method(method_name), path, Body::from(body.to_vec()), None, &headers)
        .await
}

#[tokio::test]
async fn webdav_is_off_unless_enabled() {
    let server = TestServer::start().await;
    let response = server.send(None, method("PROPFIND"), "/dav/", Body::empty(), None).await;
    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sign_in_is_required() {
    let server = dav_server().await;
    let options = server.send(None, Method::OPTIONS, "/dav/", Body::empty(), None).await;
    assert_eq!(options.header("dav"), Some("1, 2"));

    let anonymous = server.send(None, method("PROPFIND"), "/dav/", Body::empty(), None).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    assert!(anonymous.header("www-authenticate").unwrap().starts_with("Basic"));
}

#[tokio::test]
async fn files_can_be_written_listed_moved_and_removed() {
    let server = dav_server().await;

    assert_eq!(dav(&server, "MKCOL", "/dav/My%20Docs", b"", &[]).await.status, StatusCode::CREATED);
    assert_eq!(dav(&server, "MKCOL", "/dav/My%20Docs", b"", &[]).await.status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(dav(&server, "MKCOL", "/dav/missing/inner", b"", &[]).await.status, StatusCode::CONFLICT);

    assert_eq!(dav(&server, "PUT", "/dav/My%20Docs/a.txt", b"hello", &[]).await.status, StatusCode::CREATED);
    assert_eq!(dav(&server, "PUT", "/dav/My%20Docs/a.txt", b"hello again", &[]).await.status, StatusCode::NO_CONTENT);
    let read = dav(&server, "GET", "/dav/My%20Docs/a.txt", b"", &[]).await;
    assert_eq!(read.body.as_ref(), b"hello again");

    let listing = dav(&server, "PROPFIND", "/dav/My%20Docs/", b"", &[("depth", "1")]).await;
    assert_eq!(listing.status.as_u16(), 207);
    let listing_text = String::from_utf8_lossy(&listing.body).into_owned();
    assert!(listing_text.contains("<D:href>/dav/My%20Docs/a.txt</D:href>"));
    assert!(listing_text.contains("<D:getcontentlength>11</D:getcontentlength>"));

    let moved = dav(&server, "MOVE", "/dav/My%20Docs/a.txt", b"", &[("destination", "http://localhost/dav/My%20Docs/b.txt")]).await;
    assert_eq!(moved.status, StatusCode::CREATED);
    let copied = dav(&server, "COPY", "/dav/My%20Docs/b.txt", b"", &[("destination", "/dav/c.txt")]).await;
    assert_eq!(copied.status, StatusCode::CREATED);
    let refused = dav(&server, "COPY", "/dav/My%20Docs/b.txt", b"", &[("destination", "/dav/c.txt"), ("overwrite", "F")]).await;
    assert_eq!(refused.status, StatusCode::PRECONDITION_FAILED);

    assert_eq!(dav(&server, "DELETE", "/dav/c.txt", b"", &[]).await.status, StatusCode::NO_CONTENT);
    assert_eq!(dav(&server, "GET", "/dav/c.txt", b"", &[]).await.status, StatusCode::NOT_FOUND);
    assert_eq!(dav(&server, "GET", "/dav/My%20Docs/b.txt", b"", &[]).await.body.as_ref(), b"hello again");
}

#[tokio::test]
async fn locks_and_property_changes_are_accepted() {
    let server = dav_server().await;
    let locked = dav(&server, "LOCK", "/dav/new.docx", b"", &[]).await;
    assert_eq!(locked.status, StatusCode::CREATED);
    assert!(locked.header("lock-token").unwrap().starts_with("<opaquelocktoken:"));

    let body = br#"<?xml version="1.0"?><D:propertyupdate xmlns:D="DAV:" xmlns:Z="urn:schemas-microsoft-com:"><D:set><D:prop><Z:Win32FileAttributes>00000020</Z:Win32FileAttributes></D:prop></D:set></D:propertyupdate>"#;
    let patched = dav(&server, "PROPPATCH", "/dav/new.docx", body, &[]).await;
    assert_eq!(patched.status.as_u16(), 207);
    assert!(String::from_utf8_lossy(&patched.body).contains("Win32FileAttributes"));
    assert_eq!(dav(&server, "UNLOCK", "/dav/new.docx", b"", &[]).await.status, StatusCode::NO_CONTENT);
}
