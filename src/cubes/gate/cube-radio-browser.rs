//! 🧊 CUBE: radio-browser | 📅 2026-12-21 | 🎯 live catalogue adapter: stations, all genres, all countries.
//! 🔲 FACES: input → Query / taxonomy | output → cached items | errors → fixture / message
//! 🧬 KIND: Gate | REPLACE: implements Catalogue port; relay/UI untouched
//! 🧩 NEIGHBORS: port-catalogue, fetch/parse helpers, fixture | ⚡ PATH: network only on user event
use crate::cubes::gate::cube_radio_browser_fetch::{fetch_stations, fetch_taxonomy};
use crate::cubes::law::cube_query::Query;
use crate::cubes::law::cube_station::Station;
use crate::cubes::law::cube_station_fixture::fallback_stations;
use crate::cubes::law::cube_taxonomy::TaxonomyItem;
use crate::ports::port_catalogue::{CatFuture, Catalogue, TaxFuture};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const MIRRORS: [&str; 3] = ["https://de1.api.radio-browser.info/json", "https://de2.api.radio-browser.info/json", "https://at1.api.radio-browser.info/json"];
const TAX_CACHE_MAX: usize = 8;

#[derive(Debug)]
pub struct RadioBrowser {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, Arc<Vec<Station>>>>,
    taxonomy: Mutex<HashMap<String, Arc<Vec<TaxonomyItem>>>>,
    mirrors: Vec<String>,
}

impl RadioBrowser {
    #[must_use]
    pub fn new(client: reqwest::Client) -> Self {
        Self { client, cache: Mutex::new(HashMap::new()), taxonomy: Mutex::new(HashMap::new()), mirrors: MIRRORS.iter().map(|s| (*s).to_owned()).collect() }
    }
    /// Test seam: use a local mirror list without touching production endpoints.
    #[must_use]
    pub fn with_mirrors(client: reqwest::Client, mirrors: Vec<String>) -> Self {
        Self { client, cache: Mutex::new(HashMap::new()), taxonomy: Mutex::new(HashMap::new()), mirrors }
    }
    async fn load_taxonomy(&self, key: &'static str, path: &'static str, with_iso: bool) -> Result<Vec<TaxonomyItem>, String> {
        if let Some(hit) = self.taxonomy.lock().ok().and_then(|c| c.get(key).cloned()) {
            return Ok((*hit).clone());
        }
        let items = fetch_taxonomy(&self.client, &self.mirrors, path, with_iso).await?;
        let arc = Arc::new(items.clone());
        if let Ok(mut cache) = self.taxonomy.lock() {
            if cache.len() >= TAX_CACHE_MAX {
                cache.clear();
            }
            cache.insert(key.to_owned(), arc);
        }
        Ok(items)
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
            let stations = match fetch_stations(&self.client, &self.mirrors, &params).await {
                Ok(stations) => stations,
                Err(_) => return Ok(fallback_stations()),
            };
            if let Ok(mut cache) = self.cache.lock() {
                if cache.len() > 64 {
                    cache.clear();
                }
                cache.insert(key, Arc::new(stations.clone()));
            }
            Ok(stations)
        })
    }
    fn genres<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async move { self.load_taxonomy("genres", "tags?order=stationcount&reverse=true&hidebroken=true&limit=100000", false).await })
    }
    fn countries<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async move { self.load_taxonomy("countries", "countries?order=stationcount&reverse=true&hidebroken=true", true).await })
    }
}
