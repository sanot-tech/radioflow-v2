//! 🧊 CUBE: static-ui
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: embed every vanilla UI cube into the Rust binary and serve without filesystem lookups.
//! 🔲 FACES: input → GET /, /ui/{*path}, /favicon.svg | output → bytes | errors → 404
//! 🧬 KIND: Pump | REPLACE: UI build could move to CDN; paths/signatures stay
//! 🧩 NEIGHBORS: ui/ files, http cube | ⚡ PATH: include_str lookup, gzip middleware
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

const FILES: &[(&str, &str, &str)] = &[
    ("index.html", "text/html; charset=utf-8", include_str!("../../../ui/index.html")),
    ("favicon.svg", "image/svg+xml", include_str!("../../../ui/favicon.svg")),
    ("manifest.webmanifest", "application/manifest+json", include_str!("../../../ui/manifest.webmanifest")),
    ("sw.js", "text/javascript; charset=utf-8", include_str!("../../../ui/sw.js")),
    ("main.js", "text/javascript; charset=utf-8", include_str!("../../../ui/main.js")),
    ("styles/cube-audio.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-audio.css")),
    ("styles/cube-base.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-base.css")),
    ("styles/cube-chat.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-chat.css")),
    ("styles/cube-controls.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-controls.css")),
    ("styles/cube-dialogs.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-dialogs.css")),
    ("styles/cube-layout.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-layout.css")),
    ("styles/cube-player.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-player.css")),
    ("styles/cube-responsive.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-responsive.css")),
    ("styles/cube-tiles.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-tiles.css")),
    ("styles/cube-tokens.css", "text/css; charset=utf-8", include_str!("../../../ui/styles/cube-tokens.css")),
    ("cubes/cube-api.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-api.js")),
    ("cubes/cube-audio-engine.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-audio-engine.js")),
    ("cubes/cube-audio-graph.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-audio-graph.js")),
    ("cubes/cube-catalog-data.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-catalog-data.js")),
    ("cubes/cube-chat-chips.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-chat-chips.js")),
    ("cubes/cube-chat-panel.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-chat-panel.js")),
    ("cubes/cube-chat-render.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-chat-render.js")),
    ("cubes/cube-chat.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-chat.js")),
    ("cubes/cube-dialogs.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-dialogs.js")),
    ("cubes/cube-eq-panel.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-eq-panel.js")),
    ("cubes/cube-eq-view.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-eq-view.js")),
    ("cubes/cube-events.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-events.js")),
    ("cubes/cube-favorites.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-favorites.js")),
    ("cubes/cube-fixed-controls.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-fixed-controls.js")),
    ("cubes/cube-format.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-format.js")),
    ("cubes/cube-fps.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-fps.js")),
    ("cubes/cube-guide.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-guide.js")),
    ("cubes/cube-header.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-header.js")),
    ("cubes/cube-home-route.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-home-route.js")),
    ("cubes/cube-home-view.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-home-view.js")),
    ("cubes/cube-home.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-home.js")),
    ("cubes/cube-notifications.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-notifications.js")),
    ("cubes/cube-now-playing.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-now-playing.js")),
    ("cubes/cube-player-transport.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-player-transport.js")),
    ("cubes/cube-player-ui.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-player-ui.js")),
    ("cubes/cube-player.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-player.js")),
    ("cubes/cube-presets.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-presets.js")),
    ("cubes/cube-recent.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-recent.js")),
    ("cubes/cube-recorder.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-recorder.js")),
    ("cubes/cube-router.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-router.js")),
    ("cubes/cube-search-overlay.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-search-overlay.js")),
    ("cubes/cube-select-dialogs.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-select-dialogs.js")),
    ("cubes/cube-spectrum-map.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-spectrum-map.js")),
    ("cubes/cube-state.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-state.js")),
    ("cubes/cube-station-tile.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-station-tile.js")),
    ("cubes/cube-storage.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-storage.js")),
    ("cubes/cube-visualizer-draw.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-visualizer-draw.js")),
    ("cubes/cube-visualizer.js", "text/javascript; charset=utf-8", include_str!("../../../ui/cubes/cube-visualizer.js")),
];

fn find(key: &str) -> Option<(&'static str, &'static str)> {
    FILES.iter().find(|(path, _, _)| *path == key).map(|(_, ct, body)| (*ct, *body))
}

fn reply(ct: &'static str, body: &'static str) -> Response {
    (StatusCode::OK, [(header::CONTENT_TYPE, ct), (header::CACHE_CONTROL, "no-cache")], body).into_response()
}

pub async fn index() -> Response {
    reply("text/html; charset=utf-8", FILES[0].2)
}
pub async fn favicon() -> Response {
    reply(FILES[1].1, FILES[1].2)
}
pub async fn manifest() -> Response {
    reply(FILES[2].1, FILES[2].2)
}
pub async fn service_worker() -> Response {
    reply(FILES[3].1, FILES[3].2)
}
pub async fn asset(Path(path): Path<String>) -> Response {
    match find(&path) {
        Some((ct, body)) => reply(ct, body),
        None => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}
