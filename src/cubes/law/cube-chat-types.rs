//! 🧊 CUBE: chat-types
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: wire types for the smart chat boundary and validated UI actions.
//! 🔲 FACES: input → JSON | output → typed request/response | errors → serde
//! 🧬 KIND: Law | REPLACE: any assistant adapter returns ChatResponse
//! 🧩 NEIGHBORS: chat port, AI gateway gate, chat UI | ⚡ PATH: serialization on event only
use crate::cubes::law::cube_station::Station;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatContext {
    pub station: Option<String>,
    pub eq_preset: Option<String>,
    pub genre: Option<String>,
    pub page: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub context: ChatContext,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChatAction {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub station_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl ChatAction {
    #[must_use]
    pub fn play(station_id: impl Into<String>) -> Self {
        Self { kind: "play".into(), station_id: Some(station_id.into()), query: None, preset: None, path: None }
    }
    #[must_use]
    pub fn eq(preset: impl Into<String>) -> Self {
        Self { kind: "eq".into(), station_id: None, query: None, preset: Some(preset.into()), path: None }
    }
    #[must_use]
    pub fn navigate(path: impl Into<String>) -> Self {
        Self { kind: "navigate".into(), station_id: None, query: None, preset: None, path: Some(path.into()) }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub reply: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<ChatAction>,
    pub stations: Vec<Station>,
    pub source: String,
}

impl ChatResponse {
    pub fn validate(&self) -> Result<(), String> {
        if self.reply.trim().is_empty() {
            return Err("empty reply".into());
        }
        if self.reply.len() > 8000 {
            return Err("reply too long".into());
        }
        if let Some(action) = &self.action {
            let allowed = matches!(action.kind.as_str(), "play" | "eq" | "navigate");
            if !allowed {
                return Err(format!("unknown action {}", action.kind));
            }
        }
        Ok(())
    }
}
