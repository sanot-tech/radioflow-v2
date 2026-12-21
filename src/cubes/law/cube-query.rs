//! 🧊 CUBE: query
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: validated catalogue query parameters shared by API and rules.
//! 🔲 FACES: input → HTTP query | output → Query | errors → clamped values
//! 🧬 KIND: Law | REPLACE: any catalogue adapter accepts Query
//! 🧩 NEIGHBORS: filter, catalogue gate | ⚡ PATH: sync, no allocations beyond fields
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Query {
    pub q: Option<String>,
    pub country: Option<String>,
    pub tag: Option<String>,
    pub order: String,
    pub limit: usize,
    pub offset: usize,
    pub mode: String,
}

impl Default for Query {
    fn default() -> Self {
        Self { q: None, country: None, tag: None, order: String::new(), limit: 24, offset: 0, mode: String::new() }
    }
}

impl Query {
    /// Clamp untrusted input and pick a catalogue ordering from mode.
    #[must_use]
    pub fn normalized(mut self) -> Self {
        self.q = self.q.map(|s| s.trim().chars().take(80).collect::<String>()).filter(|s| !s.is_empty());
        self.country = self.country.map(|s| s.trim().chars().take(60).collect::<String>()).filter(|s| !s.is_empty());
        self.tag = self.tag.map(|s| s.trim().chars().take(60).collect::<String>().to_lowercase()).filter(|s| !s.is_empty());
        self.limit = self.limit.clamp(1, 100);
        self.offset = self.offset.min(10_000);
        let allowed = ["clickcount", "votes", "clicktrend", "random", "name", "bitrate"];
        if self.order.is_empty() {
            self.order = match self.mode.as_str() {
                "top" => "votes".to_owned(),
                "trending" => "clicktrend".to_owned(),
                "random" => "random".to_owned(),
                "name" => "name".to_owned(),
                _ => "clickcount".to_owned(),
            };
        }
        if !allowed.contains(&self.order.as_str()) {
            self.order = "clickcount".to_owned();
        }
        if !matches!(self.mode.as_str(), "top" | "trending" | "random" | "name") {
            self.mode = "default".to_owned();
        }
        self
    }
    #[must_use]
    pub fn cache_key(&self) -> String {
        format!("{:?}|{:?}|{:?}|{}|{}|{}|{}", self.q, self.country, self.tag, self.order, self.limit, self.offset, self.mode)
    }
}
