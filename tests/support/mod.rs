//! 🧪 test support: stub ports, fixture station and router builder; no network, no timers.
#![allow(dead_code)]
use axum::Router;
use radioflow::AppState;
use radioflow::cubes::gate::cube_token::TokenSigner;
use radioflow::cubes::law::cube_chat_types::{ChatAction, ChatRequest, ChatResponse};
use radioflow::cubes::law::cube_query::Query;
use radioflow::cubes::law::cube_station::Station;
use radioflow::ports::port_assistant::{Assistant, AssistantFuture};
use radioflow::ports::port_catalogue::{CatFuture, Catalogue};
use std::sync::Arc;

#[derive(Debug)]
pub struct StubCatalogue;
impl Catalogue for StubCatalogue {
    fn search<'a>(&'a self, query: Query) -> CatFuture<'a> {
        Box::pin(async move {
            let q = query.normalized();
            let mut items = vec![station("rf-test-tone", "RadioFlow Test Tone", "Test")];
            if q.q.as_deref() == Some("empty") {
                return Ok(Vec::new());
            }
            if q.tag.as_deref() == Some("jazz") {
                items = vec![station("jazz-1", "Smooth Jazz", "Jazz")];
            }
            Ok(items)
        })
    }
}
#[derive(Debug)]
pub struct StubAssistant;
impl Assistant for StubAssistant {
    fn reply<'a>(&'a self, _req: &'a ChatRequest) -> AssistantFuture<'a> {
        Box::pin(async move {
            ChatResponse {
                reply: "Stub reply: try Smooth Jazz".into(),
                action: Some(ChatAction::play("rf-test-tone")),
                stations: vec![station("rf-test-tone", "RadioFlow Test Tone", "Test")],
                source: "stub".into(),
            }
        })
    }
}
pub fn station(id: &str, name: &str, genre: &str) -> Station {
    Station {
        id: id.into(),
        name: name.into(),
        genre: genre.into(),
        country: "Local".into(),
        bitrate: 128,
        image: String::new(),
        tags: genre.to_lowercase(),
        url: "local:/test/tone.wav".into(),
        preset: "flat".into(),
        votes: 1,
        clicks: 1,
    }
}
pub fn test_app() -> Router {
    let state = AppState::new(Arc::new(StubCatalogue), Arc::new(StubAssistant), TokenSigner::new("test-secret"), reqwest::Client::builder().build().expect("client"), 2);
    radioflow::build_router(state)
}
pub fn test_state() -> AppState {
    AppState::new(Arc::new(StubCatalogue), Arc::new(StubAssistant), TokenSigner::new("test-secret"), reqwest::Client::builder().build().expect("client"), 2)
}
