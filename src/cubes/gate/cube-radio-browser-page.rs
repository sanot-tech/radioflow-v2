//! 🧊 CUBE: radio-browser-page
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: build a full visible station page from Radio Browser, advancing raw offsets past filtered HLS/playlist entries.
//! 🔲 FACES: input → client/mirrors/query | output → StationPage | errors → String
//! 🧬 KIND: Gate helper | REPLACE: paging strategy can change without touching the adapter or UI
//! 🧩 NEIGHBORS: radio-browser adapter, fetch helper, query law | ⚡ PATH: network only on user request event
use crate::cubes::gate::cube_radio_browser_fetch::fetch_stations;
use crate::cubes::law::cube_query::Query;
use crate::ports::port_catalogue::StationPage;

const MAX_FILL_STEPS: usize = 8;

fn params(query: &Query, offset: usize, limit: usize) -> Vec<(&'static str, String)> {
    let mut params: Vec<(&'static str, String)> = vec![
        ("hidebroken", "true".into()),
        ("order", query.order.clone()),
        ("reverse", if query.order == "name" { "false".into() } else { "true".into() }),
        ("limit", limit.to_string()),
        ("offset", offset.to_string()),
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
    params
}

/// Fetch enough raw pages to return up to `limit` playable stations and the exact next raw offset.
pub async fn load_page(client: &reqwest::Client, mirrors: &[String], query: &Query) -> Result<StationPage, String> {
    let mut offset = query.offset;
    let mut collected = Vec::with_capacity(query.limit);
    let mut raw_seen = 0usize;
    let mut exhausted = false;
    for _ in 0..MAX_FILL_STEPS {
        if collected.len() >= query.limit {
            break;
        }
        let need = query.limit - collected.len();
        let chunk_params = params(query, offset, need);
        let (stations, raw_count) = fetch_stations(client, mirrors, &chunk_params).await?;
        raw_seen += raw_count;
        offset += raw_count;
        collected.extend(stations);
        if raw_count < need {
            exhausted = true;
            break;
        }
    }
    let has_more = !exhausted && raw_seen > 0;
    Ok(StationPage { stations: collected, next_offset: offset, has_more })
}
