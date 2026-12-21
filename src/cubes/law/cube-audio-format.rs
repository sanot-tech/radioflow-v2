//! 🧊 CUBE: audio-format
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: decide whether an upstream response is playable audio.
//! 🔲 FACES: input → content-type header | output → bool | errors → false
//! 🧬 KIND: Law | REPLACE: allowlist can grow without touching relay
//! 🧩 NEIGHBORS: relay pump | ⚡ PATH: sync, no allocation
#[must_use]
pub fn is_audio_content_type(ct: &str) -> bool {
    let head = ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase();
    head.starts_with("audio/")
        || matches!(head.as_str(), "application/ogg" | "application/octet-stream" | "video/mp2t")
}
