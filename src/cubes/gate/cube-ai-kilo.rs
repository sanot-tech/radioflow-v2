//! 🧊 CUBE: ai-kilo
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: server-side OpenAI-compatible Kilo Gateway adapter with deterministic fallback.
//! 🔲 FACES: input → ChatRequest | output → ChatResponse | errors → local fallback
//! 🧬 KIND: Gate | REPLACE: implements Assistant; UI only sees /api/chat
//! 🧩 NEIGHBORS: port-assistant, catalogue, intent/action laws | ⚡ PATH: event only, no client keys
use std::sync::Arc;
use crate::cubes::law::cube_chat_action_validate::validate_response;
use crate::cubes::law::cube_chat_intent::{detect, fallback_reply};
use crate::cubes::law::cube_chat_types::{ChatAction, ChatMessage, ChatRequest, ChatResponse};
use crate::cubes::law::cube_query::Query;
use crate::ports::port_assistant::{Assistant, AssistantFuture};
use crate::ports::port_catalogue::Catalogue;

#[derive(Clone)]
pub struct KiloAssistant {
    client: reqwest::Client,
    catalogue: Arc<dyn Catalogue>,
    base_url: String,
    model: String,
    api_key: String,
}

impl KiloAssistant {
    #[must_use] pub fn new(client: reqwest::Client, catalogue: Arc<dyn Catalogue>, base_url: String, model: String, api_key: String) -> Self {
        Self { client, catalogue, base_url: base_url.trim_end_matches('/').to_owned(), model, api_key }
    }
    fn system_prompt(candidates: &[crate::cubes::law::cube_station::Station], req: &ChatRequest) -> String {
        let list = candidates.iter().map(|s| format!("{{\"id\":\"{}\",\"name\":\"{}\",\"genre\":\"{}\",\"country\":\"{}\"}}", s.id.replace('"', "'"), s.name.replace('"', "'"), s.genre.replace('"', "'"), s.country.replace('"', "'"))).collect::<Vec<_>>().join(",");
        format!("You are RadioFlow's smart radio assistant. Answer briefly using ONLY the candidate stations. Reply as strict JSON: {{\"reply\":\"text\",\"station_ids\":[\"id\"],\"action\":null}} where action is null or one of {{\"type\":\"play\",\"station_id\":\"id\"}},\"{{\"type\":\"eq\",\"preset\":\"flat|rock|pop|jazz|classical|bass|vocal|electronic|hiphop|metal|news|night|acoustic|latin|reggae|lofi\"}},\"{{\"type\":\"navigate\",\"path\":\"/favorites|/genres|/countries|/genre/top-vote|/genre/trending|/guide|/\"}}. Never invent URLs. Current station: {:?}. EQ: {:?}. Candidates: [{}]", req.context.station, req.context.eq_preset, list)
    }
}

fn parse_model_json(content: &str) -> Option<(String, Option<ChatAction>, Vec<String>)> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;
    let value: serde_json::Value = serde_json::from_str(&content[start..=end]).ok()?;
    let reply = value.get("reply")?.as_str()?.trim().to_owned();
    if reply.is_empty() { return None; }
    let ids = value.get("station_ids").and_then(serde_json::Value::as_array)
        .map(|items| items.iter().filter_map(serde_json::Value::as_str).map(str::to_owned).collect::<Vec<_>>())
        .unwrap_or_default();
    let action = value.get("action").and_then(|a| {
        let kind = a.get("type")?.as_str()?;
        match kind {
            "play" => Some(ChatAction::play(a.get("station_id")?.as_str()?)),
            "eq" => Some(ChatAction::eq(a.get("preset")?.as_str()?)),
            "navigate" => Some(ChatAction::navigate(a.get("path")?.as_str()?)),
            _ => None,
        }
    });
    Some((reply, action, ids))
}

impl Assistant for KiloAssistant {
    fn reply<'a>(&'a self, req: &'a ChatRequest) -> AssistantFuture<'a> {
        Box::pin(async move {
            let last = req.messages.iter().rev().find(|m| m.role == "user").map(|m| m.content.clone()).unwrap_or_default();
            let intent = detect(&last);
            let query = Query { q: intent.search.clone(), limit: 8, ..Query::default() };
            let stations = self.catalogue.search(query).await.unwrap_or_default();
            let ids: Vec<String> = stations.iter().map(|s| s.id.clone()).collect();
            let mut action = None;
            if let (true, Some(first)) = (intent.play, stations.first()) { action = Some(ChatAction::play(first.id.clone())); }
            if action.is_none() { action = intent.eq.as_ref().map(|preset| ChatAction::eq(preset.clone())); }
            if action.is_none() { action = intent.path.as_ref().map(|path| ChatAction::navigate(path.clone())); }
            let fallback = ChatResponse {
                reply: fallback_reply(&intent, stations.len()), action: action.clone(), stations: stations.clone(), source: "local".into(),
            };
            if self.api_key.is_empty() || self.base_url.is_empty() { return fallback; }
            let candidates = stations.iter().take(6).cloned().collect::<Vec<_>>();
            let mut messages = vec![ChatMessage { role: "system".into(), content: Self::system_prompt(&candidates, req) }];
            for m in req.messages.iter().rev().take(10).collect::<Vec<_>>().into_iter().rev() {
                if m.role == "user" || m.role == "assistant" { messages.push(ChatMessage { role: m.role.clone(), content: m.content.chars().take(2000).collect() }); }
            }
            let body = serde_json::json!({ "model": self.model, "messages": messages, "temperature": 0.4 });
            let response = self.client.post(format!("{}/chat/completions", self.base_url))
                .bearer_auth(&self.api_key).json(&body).send().await;
            let Ok(response) = response else { return fallback; };
            if !response.status().is_success() { return fallback; }
            let Ok(value) = response.json::<serde_json::Value>().await else { return fallback; };
            let content = value.pointer("/choices/0/message/content").and_then(serde_json::Value::as_str).unwrap_or("");
            let Some((reply, model_action, chosen_ids)) = parse_model_json(content) else { return fallback; };
            let chosen_stations: Vec<_> = stations.iter().filter(|s| chosen_ids.is_empty() || chosen_ids.contains(&s.id)).cloned().collect();
            let response = ChatResponse { reply, action: model_action.or(action), stations: chosen_stations, source: "kilo".into() };
            validate_response(&response, &ids).unwrap_or(fallback)
        })
    }
}
