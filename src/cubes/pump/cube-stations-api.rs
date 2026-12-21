//! 🧊 CUBE: stations-api
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: expose catalogue search as public station cards with signed stream URLs.
//! 🔲 FACES: input → GET /api/stations?q=... | output → JSON stations | errors → 502 JSON
//! 🧬 KIND: Pump | REPLACE: catalogue port can be stubbed; response shape stays
//! 🧩 NEIGHBORS: catalogue port, station view, token gate | ⚡ PATH: request event only
use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;
use crate::cubes::gate::cube_station_view::project;
use crate::cubes::law::cube_query::Query as CatQuery;
use crate::root::app::AppState;

pub async fn handle(State(state): State<AppState>, Query(raw): Query<CatQuery>) -> Response {
    match state.catalogue().search(raw).await {
        Ok(stations) => {
            let views: Vec<_> = stations.iter().map(|s| project(s, state.signer())).collect();
            Json(json!({ "stations": views })).into_response()
        }
        Err(error) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": error }))).into_response(),
    }
}
