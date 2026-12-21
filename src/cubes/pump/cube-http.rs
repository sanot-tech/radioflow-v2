//! 🧊 CUBE: http
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: assemble all routes and middleware in one composition point.
//! 🔲 FACES: input → AppState | output → axum Router | errors → none
//! 🧬 KIND: Pump | REPLACE: routes can be added per cube without touching handlers
//! 🧩 NEIGHBORS: all pump handlers, static UI | ⚡ PATH: static middleware, no timers
use crate::cubes::pump::cube_chat_api;
use crate::cubes::pump::cube_health;
use crate::cubes::pump::cube_image_proxy;
use crate::cubes::pump::cube_relay_stream;
use crate::cubes::pump::cube_static_ui;
use crate::cubes::pump::cube_stations_api;
use crate::cubes::pump::cube_taxonomy_api;
use crate::cubes::pump::cube_tone;
use crate::root::app::AppState;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, post};
use tower_http::compression::CompressionLayer;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(cube_static_ui::index))
        .route("/ui/{*path}", get(cube_static_ui::asset))
        .route("/favicon.svg", get(cube_static_ui::favicon))
        .route("/manifest.webmanifest", get(cube_static_ui::manifest))
        .route("/sw.js", get(cube_static_ui::service_worker))
        .route("/api/health", get(cube_health::handle))
        .route("/api/stations", get(cube_stations_api::handle))
        .route("/api/genres", get(cube_taxonomy_api::genres))
        .route("/api/countries", get(cube_taxonomy_api::countries))
        .route("/img/{token}", get(cube_image_proxy::handle))
        .route("/api/chat", post(cube_chat_api::handle).layer(DefaultBodyLimit::max(64 * 1024)))
        .route("/s/{token}", get(cube_relay_stream::handle))
        .route("/test/tone.wav", get(cube_tone::handle))
        .layer(CompressionLayer::new())
        .with_state(state)
}
