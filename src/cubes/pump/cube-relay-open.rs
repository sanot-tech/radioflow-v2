//! 🧊 CUBE: relay-open
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: open an upstream audio stream, safely following up to 5 redirects with SSRF validation on every hop.
//! 🔲 FACES: input → AppState + signed URL | output → response + content-type | errors → status + reason
//! 🧬 KIND: Pump helper | REPLACE: redirect policy or upstream headers can change without touching the relay handler
//! 🧩 NEIGHBORS: relay-stream, SSRF law, audio-format law, AppState | ⚡ PATH: async on connect only, zero timers
use crate::cubes::law::cube_audio_format::is_audio_content_type;
use crate::cubes::law::cube_ssrf::validate_public_url;
use crate::root::app::AppState;
use axum::http::{StatusCode, header};

const MAX_HOPS: usize = 5;

fn failed(status: StatusCode, reason: &'static str) -> (StatusCode, &'static str) {
    (status, reason)
}

/// Request an upstream stream following HTTP redirects only after re-validating each hop.
pub async fn open_audio(state: &AppState, raw_url: &str) -> Result<(reqwest::Response, String), (StatusCode, &'static str)> {
    let mut current = match validate_public_url(raw_url).await {
        Ok(url) => url,
        Err(_) => return Err(failed(StatusCode::BAD_REQUEST, "stream url blocked")),
    };
    for _ in 0..=MAX_HOPS {
        let response =
            match state.client().get(current.clone()).header("User-Agent", "RadioFlow/0.2").header("Icy-MetaData", "0").header("Accept", "*/*").header("Accept-Encoding", "identity").send().await {
                Ok(response) => response,
                Err(error) => {
                    tracing::info!(%error, "relay upstream failed");
                    return Err(failed(StatusCode::BAD_GATEWAY, "upstream failed"));
                }
            };
        if matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
            let Some(location) = response.headers().get(header::LOCATION).and_then(|value| value.to_str().ok()) else {
                return Err(failed(StatusCode::BAD_GATEWAY, "upstream refused stream"));
            };
            let Ok(next) = current.join(location) else {
                return Err(failed(StatusCode::BAD_GATEWAY, "upstream refused stream"));
            };
            current = match validate_public_url(next.as_str()).await {
                Ok(url) => url,
                Err(_) => return Err(failed(StatusCode::BAD_REQUEST, "stream url blocked")),
            };
            continue;
        }
        if !matches!(response.status().as_u16(), 200 | 206) {
            return Err(failed(StatusCode::BAD_GATEWAY, "upstream refused stream"));
        }
        let content_type = response.headers().get(header::CONTENT_TYPE).and_then(|value| value.to_str().ok()).unwrap_or("audio/mpeg").to_owned();
        if !is_audio_content_type(&content_type) {
            return Err(failed(StatusCode::UNSUPPORTED_MEDIA_TYPE, "upstream is not audio"));
        }
        return Ok((response, content_type));
    }
    Err(failed(StatusCode::BAD_GATEWAY, "too many redirects"))
}
