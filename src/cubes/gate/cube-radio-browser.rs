//! 🧊 CUBE: radio-browser | 📅 2026-12-21 | 🎯 live catalogue adapter: paged stations, all genres, all countries.
//! 🔲 FACES: input → Query / taxonomy | output → cached StationPage / items | errors → fixture / message
//! 🧬 KIND: Gate | REPLACE: implements Catalogue port; relay/UI untouched
//! 🧩 NEIGHBORS: port-catalogue, page loader, fetch/parse helpers, fixture | ⚡ PATH: network only on user event
use crate::cubes::gate::cube_radio_browser_fetch::fetch_taxonomy;
use crate::cubes::gate::cube_radio_browser_page::load_page;
use crate::cubes::law::cube_query::Query;
use crate::cubes::law::cube_station_fixture::fallback_stations;
use crate::cubes::law::cube_taxonomy::TaxonomyItem;
use crate::ports::port_catalogue::{CatFuture, Catalogue, PageFuture, StationPage, TaxFuture};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const MIRRORS: [&str; 3] = ["https://de1.api.radio-browser.info/json", "https://de2.api.radio-browser.info/json", "https://at1.api.radio-browser.info/json"];
const TAX_CACHE_MAX: usize = 8;
const PAGE_CACHE_MAX: usize = 128;

#[derive(Debug)]
pub struct RadioBrowser {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, Arc<StationPage>>>,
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
        Box::pin(async move { self.search_page(query).await.map(|page| page.stations) })
    }
    fn search_page<'a>(&'a self, query: Query) -> PageFuture<'a> {
        Box::pin(async move {
            let query = query.normalized();
            let key = query.cache_key();
            if let Some(hit) = self.cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
                return Ok((*hit).clone());
            }
            let page = match load_page(&self.client, &self.mirrors, &query).await {
                Ok(page) => page,
                Err(_) => StationPage { stations: fallback_stations(), next_offset: query.offset, has_more: false },
            };
            if let Ok(mut cache) = self.cache.lock() {
                if cache.len() > PAGE_CACHE_MAX {
                    cache.clear();
                }
                cache.insert(key, Arc::new(page.clone()));
            }
            Ok(page)
        })
    }
    fn genres<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async move { self.load_taxonomy("genres", "tags?order=stationcount&reverse=true&hidebroken=true&limit=100000", false).await })
    }
    fn countries<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async move { self.load_taxonomy("countries", "countries?order=stationcount&reverse=true&hidebroken=true", true).await })
    }
}
