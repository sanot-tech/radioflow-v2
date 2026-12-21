//! 🧊 CUBE: port-assistant
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: contract for smart chat providers; HTTP/UI never know which model answers.
//! 🔲 FACES: input → ChatRequest | output → ChatResponse | errors → deterministic fallback
//! 🧬 KIND: Port | REPLACE: Gateway, stub, future local model implement same trait
//! 🧩 NEIGHBORS: AI gateway adapter, chat API, tests | ⚡ PATH: async on user message event
use crate::cubes::law::cube_chat_types::{ChatRequest, ChatResponse};
use std::future::Future;
use std::pin::Pin;
pub type AssistantFuture<'a> = Pin<Box<dyn Future<Output = ChatResponse> + Send + 'a>>;
pub trait Assistant: Send + Sync {
    fn reply<'a>(&'a self, req: &'a ChatRequest) -> AssistantFuture<'a>;
}
