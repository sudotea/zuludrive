use axum::body::Body;
use axum::http::header::{
    ACCEPT_ENCODING, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_TYPE, ETAG, IF_NONE_MATCH, REFERRER_POLICY,
    VARY,
};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::{EmbeddedFile, RustEmbed};

use crate::hex::to_hex;
use crate::http::{header_matches_etag, set_header};
use crate::services::sharing::link_preview::{self, LinkPreview};
use crate::state::AppState;

#[derive(RustEmbed)]
#[folder = "../build/"]
#[allow_missing = true]
struct WebAssets;

const INDEX_FILE: &str = "index.html";
const SHARE_PAGE_PREFIX: &str = "s/";
const APP_ASSET_PREFIX: &str = "_app/";
const IMMUTABLE_ASSET_PREFIX: &str = "_app/immutable/";
const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";
const REVALIDATE_CACHE: &str = "no-cache";
const COMPRESSED_VARIANTS: [(&str, &str); 2] = [("br", ".br"), ("gzip", ".gz")];
const SHARE_PAGE_CACHE: &str = "no-store";
const HEAD_END_TAG: &str = "</head>";
const MISSING_BUILD_MESSAGE: &str =
    "The web app is not built. Run `bun run build` in the project folder, then rebuild the server.";

pub async fn serve(State(state): State<AppState>, uri: Uri, request_headers: HeaderMap) -> Response {
    let requested_path = uri.path().trim_start_matches('/');
    let path = if requested_path.is_empty() {
        INDEX_FILE
    } else {
        requested_path
    };

    if let Some(file) = WebAssets::get(path) {
        return file_response(path, file, &request_headers);
    }

    if path.starts_with(APP_ASSET_PREFIX) {
        return StatusCode::NOT_FOUND.into_response();
    }

    let Some(index) = WebAssets::get(INDEX_FILE) else {
        return (StatusCode::NOT_FOUND, MISSING_BUILD_MESSAGE).into_response();
    };

    if let Some(share_path) = requested_path.strip_prefix(SHARE_PAGE_PREFIX) {
        let token = share_path.split('/').next().unwrap_or_default();
        let preview = link_preview::for_token(&state, token).await;
        return share_page_response(index, &preview);
    }

    file_response(INDEX_FILE, index, &request_headers)
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn preview_tags(preview: &LinkPreview) -> String {
    let title = escape_html(&preview.title);
    let description = escape_html(&preview.description);
    format!(
        "<meta name=\"description\" content=\"{description}\" />\
         <meta property=\"og:type\" content=\"website\" />\
         <meta property=\"og:title\" content=\"{title}\" />\
         <meta property=\"og:description\" content=\"{description}\" />\
         <meta name=\"twitter:card\" content=\"summary\" />\
         <meta name=\"twitter:title\" content=\"{title}\" />\
         <meta name=\"twitter:description\" content=\"{description}\" />\
         <meta name=\"robots\" content=\"noindex, nofollow\" />\
         <meta name=\"referrer\" content=\"no-referrer\" />"
    )
}

fn with_preview(html: &str, preview: &LinkPreview) -> String {
    let title_tag = format!("<title>{}</title>", escape_html(&preview.title));
    let without_title = match (html.find("<title>"), html.find("</title>")) {
        (Some(start), Some(end)) if end > start => format!("{}{}", &html[..start], &html[end + "</title>".len()..]),
        _ => html.to_string(),
    };
    without_title.replacen(HEAD_END_TAG, &format!("{title_tag}{}{HEAD_END_TAG}", preview_tags(preview)), 1)
}

fn share_page_response(index: EmbeddedFile, preview: &LinkPreview) -> Response {
    let html = with_preview(&String::from_utf8_lossy(&index.data), preview);
    let mut response = Response::new(Body::from(html));
    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, "text/html; charset=utf-8");
    set_header(headers, CACHE_CONTROL, SHARE_PAGE_CACHE);
    set_header(headers, REFERRER_POLICY, "no-referrer");
    response
}

fn file_response(path: &str, file: EmbeddedFile, request_headers: &HeaderMap) -> Response {
    let etag = format!("\"{}\"", to_hex(&file.metadata.sha256_hash()));
    let cache_control = if path.starts_with(IMMUTABLE_ASSET_PREFIX) {
        IMMUTABLE_CACHE
    } else {
        REVALIDATE_CACHE
    };

    if header_matches_etag(request_headers, IF_NONE_MATCH, &etag) {
        let mut response = StatusCode::NOT_MODIFIED.into_response();
        let headers = response.headers_mut();
        set_header(headers, ETAG, &etag);
        set_header(headers, CACHE_CONTROL, cache_control);
        return response;
    }

    let content_type = file.metadata.mimetype().to_string();
    let (body, content_encoding) = match compressed_variant(path, request_headers) {
        Some((compressed_file, encoding)) => (compressed_file.data, Some(encoding)),
        None => (file.data, None),
    };

    let mut response = Response::new(Body::from(body));
    let headers = response.headers_mut();
    set_header(headers, CONTENT_TYPE, &content_type);
    set_header(headers, CACHE_CONTROL, cache_control);
    set_header(headers, ETAG, &etag);
    set_header(headers, VARY, "Accept-Encoding");
    if let Some(encoding) = content_encoding {
        set_header(headers, CONTENT_ENCODING, encoding);
    }
    response
}

fn compressed_variant(path: &str, request_headers: &HeaderMap) -> Option<(EmbeddedFile, &'static str)> {
    let accepted_encodings = request_headers
        .get(ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();

    COMPRESSED_VARIANTS
        .into_iter()
        .filter(|(encoding, _)| accepts_encoding(accepted_encodings, encoding))
        .find_map(|(encoding, extension)| {
            WebAssets::get(&format!("{path}{extension}")).map(|file| (file, encoding))
        })
}

fn accepts_encoding(accepted_encodings: &str, encoding: &str) -> bool {
    accepted_encodings
        .split(',')
        .filter_map(|part| part.split(';').next())
        .any(|name| name.trim().eq_ignore_ascii_case(encoding))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_previews_replace_the_title_and_are_escaped() {
        let preview = LinkPreview {
            title: "<b>Report</b> - Drive".to_string(),
            description: "Shared by \"Ann\"".to_string(),
        };
        let html = with_preview("<html><head><title>ZuluDrive</title></head><body></body></html>", &preview);

        assert!(html.contains("<title>&lt;b&gt;Report&lt;/b&gt; - Drive</title>"));
        assert!(html.contains("content=\"Shared by &quot;Ann&quot;\""));
        assert!(!html.contains("<title>ZuluDrive</title>"));
    }

    #[test]
    fn encoding_list_is_parsed() {
        assert!(accepts_encoding("gzip, deflate, br;q=1.0", "br"));
        assert!(accepts_encoding("gzip", "gzip"));
        assert!(!accepts_encoding("gzip, deflate", "br"));
        assert!(!accepts_encoding("", "gzip"));
    }
}
