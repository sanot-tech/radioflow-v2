//! 🧊 CUBE: port-catalogue
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: contract for any station catalogue; relay/chat depend on this, not radio-browser.
//! 🔲 FACES: input → Query | output → stations | errors → String
//! 🧬 KIND: Port | REPLACE: stub, local file, radio-browser all implement it
//! 🧩 NEIGHBORS: radio-browser adapter, tests | ⚡ PATH: async on request event
use std::future::Future;
use std::pin::Pin;
use crate::cubes::law::cube_query::Query;
use crate::cubes::law::cube_station::Station;
pub type CatFuture<'a> = Pin<Box<dyn Future<Output = Result<Vec<Station>, String>> + Send + 'a>>;
pub trait Catalogue: Send + Sync {
    fn search<'a>(&'a self, query: Query) -> CatFuture<'a>;
}
