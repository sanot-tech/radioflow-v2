//! 🧊 CUBE: health
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: report liveness and stream slot usage without touching upstream stations.
//! 🔲 FACES: input → GET /api/health | output → JSON counters | errors → none
//! 🧬 KIND: Pump | REPLACE: health endpoint can grow fields; probes use ok only
//! 🧩 NEIGHBORS: AppState | ⚡ PATH: sync, atomic semaphore read
use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};
use crate::root::app::AppState;

pub async fn handle(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "streams_in_flight": state.in_flight(),
        "streams_max": state.max_streams(),
        "ai_configured": state.assistant_configured()
    }))
}
