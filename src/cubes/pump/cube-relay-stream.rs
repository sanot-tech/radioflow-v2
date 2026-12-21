//! 🧊 CUBE: relay-stream
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: stream signed radio URLs same-origin with SSRF guard, slot cap and no time ceiling.
//! 🔲 FACES: input → GET /s/{token} | output → audio stream | errors → 400/415/502/503
//! 🧬 KIND: Pump | REPLACE: token/SSRF laws swapped without touching UI
//! 🧩 NEIGHBORS: token gate, relay-open, AppState | ⚡ PATH: event stream, no buffering, no timers
use crate::cubes::pump::cube_relay_open::open_audio;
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
    let Ok(permit) = state.slots().clone().try_acquire_owned() else {
        return plain(StatusCode::SERVICE_UNAVAILABLE, "too many streams");
    };
    let (upstream, content_type) = match open_audio(&state, &url).await {
        Ok(opened) => opened,
        Err((status, message)) => return plain(status, message),
    };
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
