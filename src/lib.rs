//! 🧊 CUBE: radioflow-library
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: public library surface for the relay binary, tests and audit runner.
//! 🔲 FACES: input → modules | output → build_router/AppState | errors → none
//! 🧬 KIND: Root | REPLACE: binaries link this lib; internal cubes stay isolated
//! 🧩 NEIGHBORS: main, rf-cdp, tests | ⚡ PATH: compile-time composition only
#![forbid(unsafe_code)]
pub mod cubes;
pub mod ports;
pub mod root;

pub use cubes::pump::cube_http::build_router;
pub use root::app::AppState;
