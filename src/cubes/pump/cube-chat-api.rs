//! 🧊 CUBE: chat-api
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: validate browser chat input, call Assistant port, return reply + safe actions + stations.
//! 🔲 FACES: input → POST /api/chat JSON | output → JSON reply | errors → 400/502 JSON
//! 🧬 KIND: Pump | REPLACE: any Assistant implementation keeps the same wire shape
//! 🧩 NEIGHBORS: Assistant port, station view | ⚡ PATH: async request event, no retries/timers
use crate::cubes::gate::cube_station_view::project;
use crate::cubes::law::cube_chat_types::ChatRequest;
use crate::root::app::AppState;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

const MAX_MESSAGES: usize = 40;

fn validate(req: &ChatRequest) -> Result<(), &'static str> {
    if req.messages.is_empty() {
        return Err("messages must not be empty");
    }
    if req.messages.len() > MAX_MESSAGES {
        return Err("too many messages");
    }
    if req.messages.iter().any(|m| m.content.len() > 4000) {
        return Err("message is too long");
    }
    if !req.messages.iter().any(|m| m.role == "user" && !m.content.trim().is_empty()) {
        return Err("a user message is required");
    }
    Ok(())
}

pub async fn handle(State(state): State<AppState>, Json(req): Json<ChatRequest>) -> Response {
    if let Err(error) = validate(&req) {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": error }))).into_response();
    }
    let response = state.assistant().reply(&req).await;
    if let Err(error) = response.validate() {
        return (StatusCode::BAD_GATEWAY, Json(json!({ "error": error }))).into_response();
    }
    let stations: Vec<_> = response.stations.iter().map(|s| project(s, state.signer())).collect();
    Json(json!({ "reply": response.reply, "action": response.action, "stations": stations, "source": response.source })).into_response()
}
