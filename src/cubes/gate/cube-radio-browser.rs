//! 🧊 CUBE: radio-browser
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: live catalogue adapter with mirror fallback, in-process cache and offline fixture.
//! 🔲 FACES: input → Query | output → Vec<Station> | errors → fixture fallback
//! 🧬 KIND: Gate | REPLACE: implements Catalogue port; relay/UI untouched
//! 🧩 NEIGHBORS: port-catalogue, parse cube, fixture | ⚡ PATH: network only on user event
use crate::cubes::gate::cube_radio_browser_parse::parse_station;
use crate::cubes::law::cube_query::Query;
use crate::cubes::law::cube_station::Station;
use crate::cubes::law::cube_station_fixture::fallback_stations;
use crate::ports::port_catalogue::{CatFuture, Catalogue};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const MIRRORS: [&str; 3] = ["https://de1.api.radio-browser.info/json", "https://de2.api.radio-browser.info/json", "https://at1.api.radio-browser.info/json"];

#[derive(Debug)]
pub struct RadioBrowser {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, Arc<Vec<Station>>>>,
    mirrors: Vec<String>,
}

impl RadioBrowser {
    #[must_use]
    pub fn new(client: reqwest::Client) -> Self {
        Self { client, cache: Mutex::new(HashMap::new()), mirrors: MIRRORS.iter().map(|s| (*s).to_owned()).collect() }
    }
    /// Test seam: use a local mirror list without touching production endpoints.
    #[must_use]
    pub fn with_mirrors(client: reqwest::Client, mirrors: Vec<String>) -> Self {
        Self { client, cache: Mutex::new(HashMap::new()), mirrors }
    }
}

impl Catalogue for RadioBrowser {
    fn search<'a>(&'a self, query: Query) -> CatFuture<'a> {
        Box::pin(async move {
            let query = query.normalized();
            let key = query.cache_key();
            if let Some(hit) = self.cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
                return Ok((*hit).clone());
            }
            let mut params: Vec<(&str, String)> = vec![
                ("hidebroken", "true".into()),
                ("order", query.order.clone()),
                ("reverse", if query.order == "name" { "false".into() } else { "true".into() }),
                ("limit", query.limit.to_string()),
                ("offset", query.offset.to_string()),
            ];
            if let Some(q) = &query.q {
                params.push(("name", q.clone()));
            }
            if let Some(c) = &query.country {
                params.push(("country", c.clone()));
            }
            if let Some(t) = &query.tag {
                params.push(("tag", t.clone()));
            }
            for mirror in &self.mirrors {
                let url = format!("{mirror}/stations/search");
                let response = self.client.get(&url).query(&params).header("User-Agent", "RadioFlow/0.2").send().await;
                let Ok(response) = response else {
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
                let stations: Vec<Station> = items.iter().filter_map(parse_station).collect();
                if stations.is_empty() {
                    continue;
                }
                let arc = Arc::new(stations.clone());
                if let Ok(mut cache) = self.cache.lock() {
                    if cache.len() > 64 {
                        cache.clear();
                    }
                    cache.insert(key, arc);
                }
                return Ok(stations);
            }
            Ok(fallback_stations())
        })
    }
}
