//! 🧊 CUBE: taxonomy-parse | 📅 2026-12-21 | 🎯 parse Radio Browser tag/country JSON arrays into TaxonomyItem lists.
//! 🔲 FACES: input → serde_json::Value array | output → Vec<TaxonomyItem> | errors → skipped rows
//! 🧬 KIND: Gate helper | REPLACE: another taxonomy JSON parser keeps the same items
//! 🧩 NEIGHBORS: radio-browser fetch, taxonomy law | ⚡ PATH: sync on taxonomy request only
use crate::cubes::law::cube_taxonomy::TaxonomyItem;
use serde_json::Value;

#[must_use]
pub fn parse_taxonomy(value: &Value, with_iso: bool) -> Vec<TaxonomyItem> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    let mut out: Vec<TaxonomyItem> = items
        .iter()
        .filter_map(|item| {
            let name = item.get("name")?.as_str()?;
            let count = item.get("stationcount").and_then(Value::as_u64).unwrap_or(0).min(u64::from(u32::MAX)) as u32;
            let iso = if with_iso { item.get("iso_3166_1").and_then(Value::as_str) } else { None };
            TaxonomyItem::new(name, count, iso)
        })
        .collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));
    out
}
