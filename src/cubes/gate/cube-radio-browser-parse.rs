//! 🧊 CUBE: radio-browser-parse
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: parse untrusted radio-browser JSON into validated Station values; drop HLS/playlist entries browsers cannot play.
//! 🔲 FACES: input → serde_json::Value | output → Option<Station> | errors → None
//! 🧬 KIND: Gate | REPLACE: another catalogue JSON parser returns Station
//! 🧩 NEIGHBORS: radio-browser adapter, URL law, stream-url law | ⚡ PATH: on API event only
use crate::cubes::law::cube_presets::preset_for;
use crate::cubes::law::cube_ssrf::validate_url;
use crate::cubes::law::cube_station::{Station, sanitize_text};
use crate::cubes::law::cube_stream_url::is_playable_stream;
use serde_json::Value;

fn text(v: &Value, key: &str, max: usize) -> String {
    sanitize_text(v.get(key).and_then(Value::as_str).unwrap_or(""), max).trim().to_owned()
}
fn number(v: &Value, key: &str) -> u32 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0).min(u64::from(u32::MAX)) as u32
}

#[must_use]
pub fn parse_station(v: &Value) -> Option<Station> {
    let id = text(v, "stationuuid", 80);
    let name = text(v, "name", 160);
    if id.is_empty() || name.is_empty() {
        return None;
    }
    let raw_url = {
        let resolved = text(v, "url_resolved", 2048);
        if resolved.is_empty() { text(v, "url", 2048) } else { resolved }
    };
    if validate_url(&raw_url).is_err() || !is_playable_stream(&raw_url) || number(v, "hls") > 0 {
        return None;
    }
    let tags = text(v, "tags", 240);
    let genre = tags.split(',').map(str::trim).find(|s| !s.is_empty()).map(str::to_lowercase).unwrap_or_else(|| "Unknown".to_owned());
    let country = {
        let c = text(v, "country", 80);
        if c.is_empty() { "Unknown".to_owned() } else { c }
    };
    let favicon = text(v, "favicon", 512);
    let image = if favicon.starts_with("https://") || favicon.starts_with("http://") { favicon } else { String::new() };
    let bitrate = number(v, "bitrate").min(2000);
    Some(Station {
        id,
        name: name.clone(),
        preset: preset_for(&genre, &tags).to_owned(),
        genre,
        country,
        bitrate,
        image,
        tags,
        url: raw_url,
        votes: number(v, "votes"),
        clicks: number(v, "clickcount"),
    })
}
