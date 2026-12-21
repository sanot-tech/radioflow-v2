//! 🧊 CUBE: static-ui
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: embed every vanilla UI cube into the Rust binary and serve without filesystem lookups.
//! 🔲 FACES: input → GET /, /ui/{*path}, /favicon.svg | output → bytes | errors → 404
//! 🧬 KIND: Pump | REPLACE: UI build could move to CDN; paths/signatures stay
//! 🧩 NEIGHBORS: ui/ files, http cube | ⚡ PATH: include_str lookup, gzip middleware
use axum::extract::Path;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

use crate::cubes::pump::cube_static_manifest::FILES;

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
