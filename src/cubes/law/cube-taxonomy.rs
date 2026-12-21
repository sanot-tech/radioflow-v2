//! 🧊 CUBE: taxonomy | 📅 2026-12-21 | 🎯 shared item law for all Radio Browser genres and countries.
//! 🔲 FACES: input → name/count/iso | output → TaxonomyItem | errors → None if blank
//! 🧬 KIND: Law | REPLACE: any catalogue can return these items
//! 🧩 NEIGHBORS: taxonomy parse, catalogue port, select dialogs | ⚡ PATH: sync, tiny allocation
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxonomyItem {
    pub name: String,
    pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso: Option<String>,
}

impl TaxonomyItem {
    /// Build a safe item; blank names are dropped at the boundary.
    #[must_use]
    pub fn new(name: &str, count: u32, iso: Option<&str>) -> Option<Self> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return None;
        }
        let iso = iso.map(str::trim).filter(|s| !s.is_empty() && s.len() <= 3).map(str::to_owned);
        Some(Self { name: name.to_owned(), count, iso })
    }
}
