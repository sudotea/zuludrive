use std::io::Cursor;

use axum::body::Body;
use axum::http::{Method, StatusCode};
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};

use super::harness::TestServer;
use crate::services::previews::worker::make_missing_previews;

const ROOT: &str = "root";

fn sample_png() -> Vec<u8> {
    let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(900, 600, Rgb([40, 90, 160])));
    let mut bytes = Vec::new();
    image.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png).unwrap();
    bytes
}

fn sample_tar() -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(11);
    header.set_mode(0o644);
    builder.append_data(&mut header, "notes/hello.txt", &b"hello world"[..]).unwrap();
    builder.into_inner().unwrap()
}

#[tokio::test]
async fn previews_are_made_in_the_background() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let photo_id = server.upload_new(&ann, ROOT, "photo.png", &sample_png()).await;
    server.upload_new(&ann, ROOT, "notes.txt", b"no preview for text").await;

    let made = make_missing_previews(server.state()).await.unwrap();
    assert_eq!(made, 1);
    assert_eq!(make_missing_previews(server.state()).await.unwrap(), 0);

    let large = server.get(&ann, &format!("/api/v1/files/{photo_id}/thumbnail?size=large")).await;
    assert_eq!(large.status, StatusCode::OK);
    assert_eq!(large.header("content-type"), Some("image/jpeg"));
}

#[tokio::test]
async fn tar_archives_are_listed() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let archive_id = server.upload_new(&ann, ROOT, "backup.tar", &sample_tar()).await;

    let listing = server.get(&ann, &format!("/api/v1/files/{archive_id}/entries")).await;
    assert_eq!(listing.status, StatusCode::OK);
    let contents = listing.json();
    assert_eq!(contents["total_entries"], 1);
    assert_eq!(contents["entries"][0]["path"], "notes/hello.txt");
    assert_eq!(contents["entries"][0]["size_bytes"], 11);
}

#[tokio::test]
async fn drawings_accept_thumbnails_from_the_editor() {
    let server = TestServer::start().await;
    let ann = server.add_user("ann@example.com").await;
    let drawing_id = server.upload_new(&ann, ROOT, "sketch.excalidraw", br#"{"type":"excalidraw","elements":[]}"#).await;
    let text_id = server.upload_new(&ann, ROOT, "notes.txt", b"hello").await;

    let missing = server.get(&ann, &format!("/api/v1/files/{drawing_id}/thumbnail")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);

    let sent = server
        .send(Some(&ann), Method::PUT, &format!("/api/v1/files/{drawing_id}/thumbnail"), Body::from(sample_png()), Some("application/octet-stream"))
        .await;
    assert!(sent.status.is_success(), "thumbnail upload failed: {}", sent.status);
    let thumbnail = server.get(&ann, &format!("/api/v1/files/{drawing_id}/thumbnail?size=small")).await;
    assert_eq!(thumbnail.status, StatusCode::OK);

    let refused = server
        .send(Some(&ann), Method::PUT, &format!("/api/v1/files/{text_id}/thumbnail"), Body::from(sample_png()), Some("application/octet-stream"))
        .await;
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
}
