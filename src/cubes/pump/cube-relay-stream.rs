//! 🧊 CUBE: relay-stream
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: stream signed radio URLs same-origin with SSRF guard, slot cap and no time ceiling.
//! 🔲 FACES: input → GET /s/{token} | output → audio stream | errors → 400/415/502/503
//! 🧬 KIND: Pump | REPLACE: token/SSRF laws swapped without touching UI
//! 🧩 NEIGHBORS: token gate, SSRF law, audio-format law, AppState | ⚡ PATH: event stream, no buffering, no timers
use crate::cubes::law::cube_audio_format::is_audio_content_type;
use crate::cubes::law::cube_ssrf::validate_public_url;
use crate::root::app::AppState;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;

fn plain(status: StatusCode, message: &'static str) -> Response {
    (status, message).into_response()
}

pub async fn handle(State(state): State<AppState>, Path(token): Path<String>) -> Response {
    let Some(url) = state.signer().verify(&token) else {
        return plain(StatusCode::BAD_REQUEST, "bad stream token");
    };
    let target = match validate_public_url(&url).await {
        Ok(url) => url,
        Err(_) => return plain(StatusCode::BAD_REQUEST, "stream url blocked"),
    };
    let Ok(permit) = state.slots().clone().try_acquire_owned() else {
        return plain(StatusCode::SERVICE_UNAVAILABLE, "too many streams");
    };
    let upstream = match state.client().get(target).header("User-Agent", "RadioFlow/0.2").header("Icy-MetaData", "0").header("Accept", "*/*").send().await {
        Ok(response) => response,
        Err(error) => {
            tracing::info!(%error, "relay upstream failed");
            return plain(StatusCode::BAD_GATEWAY, "upstream failed");
        }
    };
    if !matches!(upstream.status().as_u16(), 200 | 206) {
        return plain(StatusCode::BAD_GATEWAY, "upstream refused stream");
    }
    let content_type = upstream.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("audio/mpeg").to_owned();
    if !is_audio_content_type(&content_type) {
        return plain(StatusCode::UNSUPPORTED_MEDIA_TYPE, "upstream is not audio");
    }
    let body = Body::from_stream(upstream.bytes_stream().map(move |chunk| {
        let _hold_slot = &permit;
        chunk.map_err(|e| std::io::Error::other(e.to_string()))
    }));
    let mut response = Response::builder().status(StatusCode::OK).body(body).unwrap_or_else(|_| plain(StatusCode::INTERNAL_SERVER_ERROR, "response build failed"));
    let headers = response.headers_mut();
    if let Ok(value) = content_type.parse() {
        headers.insert(header::CONTENT_TYPE, value);
    }
    headers.insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store, no-cache"));
    headers.insert(header::HeaderName::from_static("x-content-type-options"), header::HeaderValue::from_static("nosniff"));
    headers.insert(header::HeaderName::from_static("access-control-allow-origin"), header::HeaderValue::from_static("*"));
    response
}
