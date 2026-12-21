//! 🧊 CUBE: station
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: station law + display-name cleaning; no network, no IO.
//! 🔲 FACES: input → raw station fields | output → validated Station | errors → Result
//! 🧬 KIND: Law | REPLACE: sample data source keeps the same type
//! 🧩 NEIGHBORS: catalogue gate, station view gate | ⚡ PATH: sync, allocation-light
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Station {
    pub id: String,
    pub name: String,
    pub genre: String,
    pub country: String,
    pub bitrate: u32,
    pub image: String,
    pub tags: String,
    pub url: String,
    pub preset: String,
    pub votes: u32,
    pub clicks: u32,
}

/// Clean a radio name: drop bitrate/frequency/ordinal noise, keep words, &, apostrophe.
#[must_use]
pub fn clean_station_name(raw: &str) -> String {
    let mut tokens: Vec<String> = Vec::new();
    let mut word = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '&' || ch == '\'' || ch == '.' {
            word.push(ch);
        } else if !word.is_empty() {
            tokens.push(std::mem::take(&mut word));
        }
    }
    if !word.is_empty() {
        tokens.push(word);
    }
    let lower: Vec<String> = tokens.iter().map(|t| t.to_ascii_lowercase()).collect();
    let mut out: Vec<String> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let low = &lower[i];
        let trimmed = token.trim_matches('.');
        if trimmed.is_empty() {
            continue;
        }
        let unit_stripped = low.trim_end_matches("kbps").trim_end_matches("mhz").trim_end_matches("hz");
        let joined_unit = unit_stripped.len() < low.len() && !unit_stripped.is_empty() && unit_stripped.chars().all(|c| c.is_ascii_digit() || c == '.');
        if matches!(low.as_str(), "kbps" | "mhz" | "hz") || joined_unit {
            continue;
        }
        let numeric = trimmed.chars().all(|c| c.is_ascii_digit() || c == '.') && trimmed.chars().any(|c| c.is_ascii_digit());
        if numeric {
            let next_unit = tokens.get(i + 1).map(|t| t.to_ascii_lowercase()).is_some_and(|n| matches!(n.as_str(), "kbps" | "mhz" | "hz"));
            let prev_no = out.last().is_some_and(|w| w.eq_ignore_ascii_case("no"));
            if next_unit || prev_no || out.is_empty() {
                continue;
            }
        }
        let mut chars = trimmed.chars();
        let mut clean = String::new();
        if let Some(first) = chars.next() {
            clean.push(first.to_ascii_uppercase());
            clean.extend(chars);
        }
        out.push(clean);
    }
    if out.is_empty() { "Radio".to_owned() } else { out.join(" ") }
}

/// Clamp a station payload into safe UI ranges; never panics.
#[must_use]
pub fn sanitize_text(value: &str, max: usize) -> String {
    value.chars().filter(|c| !c.is_control()).take(max).collect()
}
