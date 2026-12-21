//! 🧊 CUBE: radio-browser-fetch | 📅 2026-12-21 | 🎯 mirrored HTTP fetch helpers for stations, genres, countries.
//! 🔲 FACES: input → client/mirrors/path | output → parsed items + raw count | errors → None, try next mirror
//! 🧬 KIND: Gate helper | REPLACE: mirror list or parser swapped without touching adapter
//! 🧩 NEIGHBORS: radio-browser adapter, parse cubes | ⚡ PATH: network on user request event only
use crate::cubes::gate::cube_radio_browser_parse::parse_station;
use crate::cubes::gate::cube_taxonomy_parse::parse_taxonomy;
use crate::cubes::law::cube_station::Station;
use crate::cubes::law::cube_taxonomy::TaxonomyItem;

pub async fn fetch_stations(client: &reqwest::Client, mirrors: &[String], params: &[(&str, String)]) -> Result<(Vec<Station>, usize), String> {
    for mirror in mirrors {
        let result = client.get(format!("{mirror}/stations/search")).query(params).header("User-Agent", "RadioFlow/0.2").send().await;
        let Ok(response) = result else {
            continue;
        };
        if !response.status().is_success() {
            continue;
        }
        let Ok(body) = response.json::<serde_json::Value>().await else {
            continue;
        };
        let Some(items) = body.as_array() else {
            continue;
        };
        // A valid empty array is a real answer (for example a rare genre), not a mirror failure.
        let parsed = items.iter().filter_map(parse_station).collect();
        return Ok((parsed, items.len()));
    }
    Err("all mirrors failed".to_owned())
}

pub async fn fetch_taxonomy(client: &reqwest::Client, mirrors: &[String], path: &str, with_iso: bool) -> Result<Vec<TaxonomyItem>, String> {
    for mirror in mirrors {
        let result = client.get(format!("{mirror}/{path}")).header("User-Agent", "RadioFlow/0.2").send().await;
        let Ok(response) = result else {
            continue;
        };
        if !response.status().is_success() {
            continue;
        }
        let Ok(body) = response.json::<serde_json::Value>().await else {
            continue;
        };
        let items = parse_taxonomy(&body, with_iso);
        if !items.is_empty() {
            return Ok(items);
        }
    }
    Err("all mirrors failed for taxonomy".to_owned())
}
