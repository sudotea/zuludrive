use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::{CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::auth::csrf::CSRF_HEADER;
use crate::auth::session::SESSION_COOKIE_NAME;
use crate::models::settings::TwoFactorRequirement;
use crate::routes;
use crate::state::AppState;
use crate::test_support::{self, TEST_PASSWORD, TestFolder};

const MAX_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

pub struct TestServer {
    router: Router,
    state: AppState,
    _folder: TestFolder,
}

pub struct TestUser {
    cookie: String,
    csrf_token: String,
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

impl TestUser {
    pub fn cookie(&self) -> &str {
        &self.cookie
    }
}

impl TestResponse {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|_| {
            panic!("response was not JSON: {}", String::from_utf8_lossy(&self.body))
        })
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }
}

impl TestServer {
    pub async fn start() -> Self {
        Self::start_with_public_url(None).await
    }

    pub async fn start_with_public_url(public_url: Option<&str>) -> Self {
        Self::start_with(|config| config.public_url = public_url.map(str::to_string)).await
    }

    pub async fn start_with(configure: impl FnOnce(&mut crate::config::Config)) -> Self {
        let folder = TestFolder::new("router");
        let state = test_support::start_state_with(&folder, configure).await;
        Self {
            router: routes::router(state.clone()),
            state,
            _folder: folder,
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub async fn add_user(&self, email: &str) -> TestUser {
        test_support::add_user(&self.state, email).await;
        self.sign_in(email).await
    }

    pub async fn add_admin(&self, email: &str) -> TestUser {
        let mut settings = self.state.settings();
        settings.two_factor_requirement = TwoFactorRequirement::Nobody;
        self.state.replace_settings(settings);
        test_support::add_admin(&self.state, email).await;
        self.sign_in(email).await
    }

    async fn sign_in(&self, email: &str) -> TestUser {
        let body = json!({ "email": email, "password": TEST_PASSWORD });
        let response = self.send(None, Method::POST, "/api/v1/session", json_body(&body), Some("application/json")).await;
        assert_eq!(response.status, StatusCode::OK, "sign-in failed: {}", String::from_utf8_lossy(&response.body));
        let cookie = response
            .headers
            .get_all(SET_COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .find(|value| value.starts_with(SESSION_COOKIE_NAME))
            .and_then(|value| value.split(';').next())
            .expect("sign-in did not set a session cookie")
            .to_string();
        let csrf_token = response.json()["csrf_token"].as_str().unwrap().to_string();
        TestUser { cookie, csrf_token }
    }

    pub async fn send(
        &self,
        user: Option<&TestUser>,
        method: Method,
        path: &str,
        body: Body,
        content_type: Option<&str>,
    ) -> TestResponse {
        self.send_with_headers(user, method, path, body, content_type, &[]).await
    }

    pub async fn send_with_headers(
        &self,
        user: Option<&TestUser>,
        method: Method,
        path: &str,
        body: Body,
        content_type: Option<&str>,
        extra_headers: &[(&str, &str)],
    ) -> TestResponse {
        let mut builder = Request::builder().method(method).uri(path);
        if let Some(user) = user {
            builder = builder.header(COOKIE, &user.cookie).header(CSRF_HEADER, &user.csrf_token);
        }
        if let Some(content_type) = content_type {
            builder = builder.header(CONTENT_TYPE, content_type);
        }
        for (name, value) in extra_headers {
            builder = builder.header(*name, *value);
        }
        let response = self.router.clone().oneshot(builder.body(body).unwrap()).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), MAX_RESPONSE_BYTES).await.unwrap();
        TestResponse { status, headers, body }
    }

    pub async fn get(&self, user: &TestUser, path: &str) -> TestResponse {
        self.send(Some(user), Method::GET, path, Body::empty(), None).await
    }

    pub async fn send_json(&self, user: &TestUser, method: Method, path: &str, body: Value) -> TestResponse {
        self.send(Some(user), method, path, json_body(&body), Some("application/json")).await
    }

    pub async fn upload(&self, user: &TestUser, parent: &str, name: &str, contents: &[u8], on_conflict: &str) -> TestResponse {
        let path = format!(
            "/api/v1/files?parent={}&name={}&on_conflict={on_conflict}",
            encode(parent),
            encode(name)
        );
        self.send(
            Some(user),
            Method::PUT,
            &path,
            Body::from(contents.to_vec()),
            Some("application/octet-stream"),
        )
        .await
    }

    pub async fn upload_new(&self, user: &TestUser, parent: &str, name: &str, contents: &[u8]) -> String {
        let response = self.upload(user, parent, name, contents, "fail").await;
        assert_eq!(response.status, StatusCode::CREATED, "upload failed: {}", String::from_utf8_lossy(&response.body));
        response.json()["node"]["id"].as_str().unwrap().to_string()
    }

    pub async fn create_folder(&self, user: &TestUser, parent: &str, name: &str) -> String {
        let response = self
            .send_json(user, Method::POST, "/api/v1/nodes", json!({ "parent_id": parent, "name": name }))
            .await;
        assert_eq!(response.status, StatusCode::CREATED, "folder failed: {}", String::from_utf8_lossy(&response.body));
        response.json()["node"]["id"].as_str().unwrap().to_string()
    }

    pub async fn child_names(&self, user: &TestUser, folder: &str) -> Vec<String> {
        let response = self.get(user, &format!("/api/v1/nodes/{folder}/children")).await;
        assert_eq!(response.status, StatusCode::OK);
        response.json()["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_string())
            .collect()
    }

    pub async fn download(&self, user: &TestUser, file_id: &str) -> TestResponse {
        self.get(user, &format!("/api/v1/files/{file_id}/content")).await
    }
}

pub fn json_body(value: &Value) -> Body {
    Body::from(serde_json::to_vec(value).unwrap())
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
