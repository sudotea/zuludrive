use std::time::Instant;

use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::http::header::CONTENT_LENGTH;
use axum::middleware::Next;
use axum::response::Response;

use crate::metrics::CompletedRequest;
use crate::state::AppState;

fn content_length(headers: &HeaderMap) -> u64 {
    headers
        .get(CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

const LONG_LIVED_PATH: &str = "/api/v1/events";

pub async fn track_requests(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if request.uri().path() == LONG_LIVED_PATH {
        return next.run(request).await;
    }
    let started_at = Instant::now();
    let bytes_received = content_length(request.headers());
    state.metrics.request_started();
    let response = next.run(request).await;
    state.metrics.request_finished();

    state.metrics.record_request(CompletedRequest {
        latency_ms: started_at.elapsed().as_millis() as u64,
        is_server_error: response.status().is_server_error(),
        bytes_received,
        bytes_sent: content_length(response.headers()),
    });
    response
}
