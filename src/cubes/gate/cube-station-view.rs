//! 🧊 CUBE: station-view
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: project internal Station to public JSON with a signed same-origin stream URL.
//! 🔲 FACES: input → Station + signer | output → PublicStation | errors → local url kept
//! 🧬 KIND: Gate | REPLACE: URL strategy swapped without touching catalogue or UI
//! 🧩 NEIGHBORS: stations API, chat API, token gate | ⚡ PATH: sync, on response only
use crate::cubes::gate::cube_token::TokenSigner;
use crate::cubes::law::cube_station::Station;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicStation {
    pub id: String,
    pub name: String,
    pub genre: String,
    pub country: String,
    pub bitrate: u32,
    pub image: String,
    pub tags: String,
    pub preset: String,
    pub votes: u32,
    pub clicks: u32,
    pub stream: String,
}

#[must_use]
pub fn project(station: &Station, signer: &TokenSigner) -> PublicStation {
    let stream = match station.url.strip_prefix("local:") {
        Some(local) => local.to_owned(),
        None => format!("/s/{}", signer.sign(&station.url)),
    };
    let image = if station.image.is_empty() { String::new() } else { format!("/img/{}", signer.sign(&station.image)) };
    PublicStation {
        id: station.id.clone(),
        name: station.name.clone(),
        genre: station.genre.clone(),
        country: station.country.clone(),
        bitrate: station.bitrate,
        image,
        tags: station.tags.clone(),
        preset: station.preset.clone(),
        votes: station.votes,
        clicks: station.clicks,
        stream,
    }
}
