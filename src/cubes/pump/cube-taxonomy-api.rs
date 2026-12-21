//! 🧊 CUBE: taxonomy-api | 📅 2026-12-21 | 🎯 expose all Radio Browser genres and countries from the Catalogue port.
//! 🔲 FACES: input → GET /api/genres, /api/countries | output → JSON lists | errors → 502 JSON
//! 🧬 KIND: Pump | REPLACE: catalogue port can be stubbed; response shape stays
//! 🧩 NEIGHBORS: catalogue port, AppState | ⚡ PATH: request event only, in-process cache
use crate::root::app::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

pub async fn genres(State(state): State<AppState>) -> Response {
    match state.catalogue().genres().await {
        Ok(items) => Json(json!({ "genres": items })).into_response(),
        Err(error) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": error }))).into_response(),
    }
}
pub async fn countries(State(state): State<AppState>) -> Response {
    match state.catalogue().countries().await {
        Ok(items) => Json(json!({ "countries": items })).into_response(),
        Err(error) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": error }))).into_response(),
    }
}
