//! 🧊 CUBE: chat-intent
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: deterministic understanding of play/eq/nav/search commands for fallback and tools.
//! 🔲 FACES: input → user text | output → structured intent | errors → none
//! 🧬 KIND: Law | REPLACE: richer parser keeps the same output
//! 🧩 NEIGHBORS: Kilo assistant, chat UI | ⚡ PATH: sync, tiny string operations
use crate::cubes::law::cube_presets::preset_by_id;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Intent {
    pub search: Option<String>,
    pub play: bool,
    pub eq: Option<String>,
    pub path: Option<String>,
}

const PLAY_WORDS: &[&str] = &["play ", "put on ", "listen to ", "включи ", "поставь "];
const EQ_WORDS: &[(&str, &str)] = &[
    ("bass", "bass"), ("бас", "bass"), ("vocal", "vocal"), ("вокал", "vocal"),
    ("rock", "rock"), ("рок", "rock"), ("jazz", "jazz"), ("джаз", "jazz"),
    ("news", "news"), ("новост", "news"), ("night", "night"), ("ноч", "night"),
    ("electronic", "electronic"), ("электрон", "electronic"), ("flat", "flat"), ("ровн", "flat"),
];
const NAV_WORDS: &[(&str, &str)] = &[
    ("favorites", "/favorites"), ("избранн", "/favorites"),
    ("genres", "/genres"), ("жанр", "/genres"),
    ("countries", "/countries"), ("стран", "/countries"),
    ("trending", "/genre/trending"), ("тренд", "/genre/trending"),
    ("top", "/genre/top-vote"), ("топ", "/genre/top-vote"),
    ("guide", "/guide"), ("помощ", "/guide"),
];

/// Lowercase text and extract one deterministic intent. No timers, no state.
#[must_use]
pub fn detect(text: &str) -> Intent {
    let lower = text.trim().to_ascii_lowercase();
    let mut intent = Intent::default();
    if matches!(lower.as_str(), "play" | "put on" | "listen to" | "включи" | "поставь") || lower.is_empty() {
        return intent;
    }
    for prefix in ["find ", "search ", "найди "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            let query = rest.trim().trim_matches(|c: char| c == '"' || c == '\'' || c == '.' || c == '!').to_owned();
            if !query.is_empty() { intent.search = Some(query); }
            return intent;
        }
    }
    for word in PLAY_WORDS {
        if let Some(rest) = lower.strip_prefix(word) {
            let query = rest.trim().trim_matches(|c: char| c == '"' || c == '\'' || c == '.' || c == '!').to_owned();
            if !query.is_empty() { intent.search = Some(query); intent.play = true; }
            return intent;
        }
    }
    let eq_context = ["eq", "preset", "mode", "boost", "make it", "switch", "сделай", "добавь", "режим"]
        .iter().any(|t| lower.contains(t)) || matches!(lower.as_str(), "flat" | "ровно");
    if eq_context {
        for (needle, preset) in EQ_WORDS {
            if lower.contains(needle) {
                if let Some(p) = preset_by_id(preset) { intent.eq = Some(p.id.to_owned()); }
                break;
            }
        }
    }
    for (needle, path) in NAV_WORDS {
        if lower.contains(needle) { intent.path = Some((*path).to_owned()); break; }
    }
    if intent.eq.is_none() && intent.path.is_none() {
        let search = lower.trim_end_matches(['?', '.', '!']).trim();
        if !search.is_empty() { intent.search = Some(search.to_owned()); }
    }
    intent
}

#[must_use]
pub fn fallback_reply(intent: &Intent, count: usize) -> String {
    if intent.play && count > 0 { return format!("Playing the best match from {count} stations I found."); }
    if let Some(preset) = &intent.eq { return format!("Switched the equalizer to the {preset} preset."); }
    if let Some(path) = &intent.path { return format!("Opening {path} for you."); }
    if count > 0 {
        return format!("I found {count} stations for you. Pick one below or ask me to play the first one.");
    }
    "I could not find matching stations. Try a genre, a country, or ask me to open favorites.".to_owned()
}
