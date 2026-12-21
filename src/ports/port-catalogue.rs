//! 🧊 CUBE: port-catalogue
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: contract for any station catalogue; relay/chat depend on this, not radio-browser.
//! 🔲 FACES: input → Query | output → StationPage / stations / genres / countries | errors → String
//! 🧬 KIND: Port | REPLACE: stub, local file, radio-browser all implement it
//! 🧩 NEIGHBORS: radio-browser adapter, tests | ⚡ PATH: async on request event
use crate::cubes::law::cube_query::Query;
use crate::cubes::law::cube_station::Station;
use crate::cubes::law::cube_taxonomy::TaxonomyItem;
use std::future::Future;
use std::pin::Pin;

pub type CatFuture<'a> = Pin<Box<dyn Future<Output = Result<Vec<Station>, String>> + Send + 'a>>;
pub type PageFuture<'a> = Pin<Box<dyn Future<Output = Result<StationPage, String>> + Send + 'a>>;
pub type TaxFuture<'a> = Pin<Box<dyn Future<Output = Result<Vec<TaxonomyItem>, String>> + Send + 'a>>;

/// One visible station page plus the raw catalogue cursor that produced it.
#[derive(Debug, Clone)]
pub struct StationPage {
    pub stations: Vec<Station>,
    /// Offset for the next request after skipped/filtered raw rows.
    pub next_offset: usize,
    /// True when more raw rows may still be available after `next_offset`.
    pub has_more: bool,
}

pub trait Catalogue: Send + Sync {
    fn search<'a>(&'a self, query: Query) -> CatFuture<'a>;
    /// Paged search; adapters that filter results should override and report the raw cursor.
    fn search_page<'a>(&'a self, query: Query) -> PageFuture<'a> {
        Box::pin(async move {
            let offset = query.offset;
            let limit = query.limit.clamp(1, 100);
            let stations = self.search(query).await?;
            let has_more = stations.len() >= limit;
            let next_offset = offset.saturating_add(stations.len());
            Ok(StationPage { stations, next_offset, has_more })
        })
    }
    /// All genres/tags from the catalogue; default is empty for minimal stubs.
    fn genres<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async { Ok(Vec::new()) })
    }
    /// All countries from the catalogue; default is empty for minimal stubs.
    fn countries<'a>(&'a self) -> TaxFuture<'a> {
        Box::pin(async { Ok(Vec::new()) })
    }
}
