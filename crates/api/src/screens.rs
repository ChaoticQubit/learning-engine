use std::path::{Path, PathBuf};

use axum::http::{Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use contract::Code;

use crate::error::ApiError;

/// Answers a path that is no route with a file of the screens.
pub(crate) async fn screen(folder: Option<PathBuf>, method: Method, uri: Uri) -> Response {
    let path = uri.path();
    let is_call = path == "/v1" || path.starts_with("/v1/");
    if is_call || !(method == Method::GET || method == Method::HEAD) {
        return ApiError::not_found().into_response();
    }
    match file(folder.as_deref(), path).await {
        Ok((kind, bytes)) => ([(header::CONTENT_TYPE, kind)], bytes).into_response(),
        Err(why) => why.into_response(),
    }
}

async fn file(folder: Option<&Path>, path: &str) -> Result<(&'static str, Vec<u8>), ApiError> {
    let root = match folder {
        Some(folder) => tokio::fs::canonicalize(folder).await.ok(),
        None => None,
    };
    let root = root.ok_or_else(no_screens)?;
    let wanted = inside(path).ok_or_else(ApiError::not_found)?;
    let found = tokio::fs::canonicalize(root.join(wanted)).await;
    let found = found.ok().filter(|found| found.starts_with(&root));
    let found = found.ok_or_else(ApiError::not_found)?;
    let bytes = tokio::fs::read(&found).await;
    let bytes = bytes.map_err(|_| ApiError::not_found())?;
    Ok((kind(&found), bytes))
}

/// `path` as a place below the folder. No part may climb or be hidden.
fn inside(path: &str) -> Option<PathBuf> {
    let path = path.strip_prefix('/')?;
    if path.is_empty() {
        return Some(PathBuf::from("index.html"));
    }
    let plain =
        |part: &str| !part.is_empty() && !part.starts_with('.') && !part.contains(['\\', ':']);
    path.split('/').all(plain).then(|| PathBuf::from(path))
}

fn kind(file: &Path) -> &'static str {
    match file.extension().and_then(|end| end.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn no_screens() -> ApiError {
    let why = "the screens are not built, or their folder is missing";
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, Code::Unavailable, why)
}
