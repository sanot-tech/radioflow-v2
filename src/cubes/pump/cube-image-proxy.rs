//! 🧊 CUBE: image-proxy | 📅 2026-12-21 | 🎯 same-origin HTTPS proxy for station artwork with SSRF guard and size cap.
//! 🔲 FACES: input → GET /img/{signed token} | output → image bytes | errors → 400/413/415/502
//! 🧬 KIND: Pump | REPLACE: station view token strategy stays; UI only sees /img/... URLs
//! 🧩 NEIGHBORS: token gate, SSRF law, AppState | ⚡ PATH: bounded streaming on image request event
use crate::cubes::law::cube_ssrf::validate_public_url;
use crate::root::app::AppState;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;

const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_HOPS: usize = 4;

fn fail(status: StatusCode, text: &'static str) -> Response {
    (status, text).into_response()
}

pub async fn handle(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    let Some(raw) = state.signer().verify(&token) else {
        return fail(StatusCode::BAD_REQUEST, "bad image token");
    };
    let mut target = match validate_public_url(&raw).await {
        Ok(url) => url,
        Err(_) => return fail(StatusCode::BAD_REQUEST, "image url blocked"),
    };
    for _ in 0..MAX_HOPS {
        let upstream = match state.client().get(target.clone()).header("User-Agent", "RadioFlow/0.2").header("Accept", "image/*").send().await {
            Ok(response) => response,
            Err(_) => return fail(StatusCode::BAD_GATEWAY, "image fetch failed"),
        };
        if upstream.status().is_redirection() {
            let location = upstream.headers().get(header::LOCATION).and_then(|v| v.to_str().ok()).unwrap_or("");
            let Ok(next) = target.join(location) else {
                return fail(StatusCode::BAD_GATEWAY, "bad redirect");
            };
            target = match validate_public_url(next.as_str()).await {
                Ok(url) => url,
                Err(_) => return fail(StatusCode::BAD_REQUEST, "redirect blocked"),
            };
            continue;
        }
        if !upstream.status().is_success() {
            return fail(StatusCode::BAD_GATEWAY, "image upstream refused");
        }
        let content_type = upstream.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
        if !content_type.starts_with("image/") {
            return fail(StatusCode::UNSUPPORTED_MEDIA_TYPE, "not an image");
        }
        if upstream.content_length().is_some_and(|len| len > MAX_BYTES as u64) {
            return fail(StatusCode::PAYLOAD_TOO_LARGE, "image too large");
        }
        let mut bytes = Vec::new();
        let mut stream = upstream.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let Ok(chunk) = chunk else {
                return fail(StatusCode::BAD_GATEWAY, "image stream failed");
            };
            if bytes.len() + chunk.len() > MAX_BYTES {
                return fail(StatusCode::PAYLOAD_TOO_LARGE, "image too large");
            }
            bytes.extend_from_slice(&chunk);
        }
        let mut headers = HeaderMap::new();
        if let Ok(value) = HeaderValue::from_str(&content_type) {
            headers.insert(header::CONTENT_TYPE, value);
        }
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
        headers.insert(header::HeaderName::from_static("x-content-type-options"), HeaderValue::from_static("nosniff"));
        return (StatusCode::OK, headers, Body::from(bytes)).into_response();
    }
    fail(StatusCode::BAD_GATEWAY, "too many image redirects")
}
