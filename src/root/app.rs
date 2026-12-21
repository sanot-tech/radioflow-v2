//! 🧊 CUBE: app-state
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: hold injected ports, signer and stream slots; the only shared wiring object.
//! 🔲 FACES: input → ports/config | output → Clone handle | errors → none
//! 🧬 KIND: Root | REPLACE: tests inject stub Catalogue/Assistant; handlers unchanged
//! 🧩 NEIGHBORS: all pump handlers | ⚡ PATH: Arc clones only; admission via Semaphore::try_acquire
use crate::cubes::gate::cube_token::TokenSigner;
use crate::ports::port_assistant::Assistant;
use crate::ports::port_catalogue::Catalogue;
use axum::extract::FromRef;
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    catalogue: Arc<dyn Catalogue>,
    assistant: Arc<dyn Assistant>,
    signer: Arc<TokenSigner>,
    client: reqwest::Client,
    slots: Arc<Semaphore>,
    max_streams: usize,
    assistant_configured: bool,
}

impl AppState {
    #[must_use]
    pub fn new(catalogue: Arc<dyn Catalogue>, assistant: Arc<dyn Assistant>, signer: TokenSigner, client: reqwest::Client, max_streams: usize) -> Self {
        Self { catalogue, assistant, signer: Arc::new(signer), client, slots: Arc::new(Semaphore::new(max_streams.max(1))), max_streams: max_streams.max(1), assistant_configured: true }
    }
    #[must_use]
    pub fn with_ai_flag(mut self, configured: bool) -> Self {
        self.assistant_configured = configured;
        self
    }
    #[must_use]
    pub fn catalogue(&self) -> &Arc<dyn Catalogue> {
        &self.catalogue
    }
    #[must_use]
    pub fn assistant(&self) -> &Arc<dyn Assistant> {
        &self.assistant
    }
    #[must_use]
    pub fn signer(&self) -> &TokenSigner {
        &self.signer
    }
    #[must_use]
    pub fn client(&self) -> &reqwest::Client {
        &self.client
    }
    #[must_use]
    pub fn slots(&self) -> &Arc<Semaphore> {
        &self.slots
    }
    #[must_use]
    pub fn max_streams(&self) -> usize {
        self.max_streams
    }
    #[must_use]
    pub fn in_flight(&self) -> usize {
        self.max_streams.saturating_sub(self.slots.available_permits())
    }
    #[must_use]
    pub fn assistant_configured(&self) -> bool {
        self.assistant_configured
    }
}

impl FromRef<AppState> for Arc<dyn Catalogue> {
    fn from_ref(state: &AppState) -> Self {
        state.catalogue.clone()
    }
}
impl FromRef<AppState> for Arc<dyn Assistant> {
    fn from_ref(state: &AppState) -> Self {
        state.assistant.clone()
    }
}
impl FromRef<AppState> for Arc<TokenSigner> {
    fn from_ref(state: &AppState) -> Self {
        state.signer.clone()
    }
}
impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState").field("max_streams", &self.max_streams).field("in_flight", &self.in_flight()).finish()
    }
}
