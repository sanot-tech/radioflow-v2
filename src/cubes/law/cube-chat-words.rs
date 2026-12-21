//! 🧊 CUBE: chat-words | 📅 2026-12-21 | 🎯 trigger words for deterministic chat intent (play/eq/nav).
//! 🔲 FACES: input → none | output → const tables | errors → none
//! 🧬 KIND: Law data | REPLACE: wording can change without touching intent logic
//! 🧩 NEIGHBORS: chat-intent law | ⚡ PATH: const lookup, no allocation
pub const PLAY_WORDS: &[&str] = &["play ", "put on ", "listen to ", "включи ", "поставь "];
pub const EQ_WORDS: &[(&str, &str)] = &[
    ("bass", "bass"),
    ("бас", "bass"),
    ("vocal", "vocal"),
    ("вокал", "vocal"),
    ("rock", "rock"),
    ("рок", "rock"),
    ("jazz", "jazz"),
    ("джаз", "jazz"),
    ("news", "news"),
    ("новост", "news"),
    ("night", "night"),
    ("ноч", "night"),
    ("electronic", "electronic"),
    ("электрон", "electronic"),
    ("flat", "flat"),
    ("ровн", "flat"),
];
pub const NAV_WORDS: &[(&str, &str)] = &[
    ("favorites", "/favorites"),
    ("избранн", "/favorites"),
    ("genres", "/genres"),
    ("жанр", "/genres"),
    ("countries", "/countries"),
    ("стран", "/countries"),
    ("trending", "/genre/trending"),
    ("тренд", "/genre/trending"),
    ("top", "/genre/top-vote"),
    ("топ", "/genre/top-vote"),
    ("guide", "/guide"),
    ("помощ", "/guide"),
];
