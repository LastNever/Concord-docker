use axum::body::Body;
use axum::http::{header, HeaderValue, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use rust_embed::Embed;

use super::error_response;

#[derive(Embed)]
#[folder = "assets/dist"]
struct WebAssets;

pub async fn spa_fallback(uri: Uri) -> Response {
    let raw_path = uri.path();
    if raw_path.starts_with("/api/") || raw_path == "/api" {
        return error_response(StatusCode::NOT_FOUND, "api endpoint not found");
    }

    let trimmed = raw_path.trim_start_matches('/');
    if trimmed.is_empty() || trimmed == "." {
        return serve_index();
    }

    // Prevent path traversal and normalize clean path
    let clean = clean_asset_path(trimmed);
    if !clean.is_empty() {
        if let Some(asset) = WebAssets::get(&clean) {
            let mime = mime_guess::from_path(&clean)
                .first_or_octet_stream()
                .to_string();
            let mut resp = Response::builder()
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, mime);
            if clean.starts_with("assets/") {
                resp = resp.header(
                    header::CACHE_CONTROL,
                    HeaderValue::from_static("public, max-age=31536000, immutable"),
                );
            }
            return resp
                .body(Body::from(asset.data.into_owned()))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        }
    }

    serve_index()
}

fn clean_asset_path(raw: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in raw.split('/') {
        match seg {
            "" | "." => continue,
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn serve_index() -> Response {
    match WebAssets::get("index.html") {
        Some(asset) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(Body::from(asset.data.into_owned()))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response()),
        None => (StatusCode::INTERNAL_SERVER_ERROR, "UI assets missing").into_response(),
    }
}
