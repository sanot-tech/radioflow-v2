//! 🧊 CUBE: stream-url
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: decide whether a catalogue URL is a directly playable audio stream, not a playlist/HLS manifest.
//! 🔲 FACES: input → raw URL | output → bool | errors → false
//! 🧬 KIND: Law | REPLACE: extension denylist can grow without touching adapter or relay
//! 🧩 NEIGHBORS: radio-browser parse, relay | ⚡ PATH: sync, allocation-light
use url::Url;

const PLAYLIST_SUFFIXES: [&str; 7] = [".m3u8", ".m3u", ".pls", ".asx", ".xspf", ".ram", ".smil"];

/// True only for HTTP(S) audio stream URLs that browsers can feed to an audio element.
#[must_use]
pub fn is_playable_stream(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw.trim()) else {
        return false;
    };
    if !matches!(url.scheme(), "http" | "https") {
        return false;
    }
    let path = url.path().to_ascii_lowercase();
    !PLAYLIST_SUFFIXES.iter().any(|ext| path.ends_with(ext))
}
