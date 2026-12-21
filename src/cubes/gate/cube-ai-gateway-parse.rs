//! 🧊 CUBE: ai-gateway-parse | 📅 2026-12-21 | 🎯 AI gateway prompt + strict JSON reply parser; pure text boundaries.
//! 🔲 FACES: input → candidates/content | output → prompt / parsed reply+action | errors → None
//! 🧬 KIND: Gate helper | REPLACE: other model adapter may reuse or replace parser
//! 🧩 NEIGHBORS: cube-ai-gateway, chat types | ⚡ PATH: sync, only on user chat event
use crate::cubes::law::cube_chat_types::{ChatAction, ChatRequest};
use crate::cubes::law::cube_station::Station;

pub fn system_prompt(candidates: &[Station], req: &ChatRequest) -> String {
    let list = candidates
        .iter()
        .map(|s| {
            format!("{{\"id\":\"{}\",\"name\":\"{}\",\"genre\":\"{}\",\"country\":\"{}\"}}", s.id.replace('"', "'"), s.name.replace('"', "'"), s.genre.replace('"', "'"), s.country.replace('"', "'"))
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "You are RadioFlow's smart radio assistant. Answer briefly using ONLY the candidate stations. Reply as strict JSON: {{\"reply\":\"text\",\"station_ids\":[\"id\"],\"action\":null}} where action is null or one of {{\"type\":\"play\",\"station_id\":\"id\"}},\"{{\"type\":\"eq\",\"preset\":\"flat|rock|pop|jazz|classical|bass|vocal|electronic|hiphop|metal|news|night|acoustic|latin|reggae|lofi\"}},\"{{\"type\":\"navigate\",\"path\":\"/favorites|/genres|/countries|/genre/top-vote|/genre/trending|/guide|/\"}}. Never invent URLs. Current station: {:?}. EQ: {:?}. Candidates: [{}]",
        req.context.station, req.context.eq_preset, list
    )
}

pub fn parse_model_json(content: &str) -> Option<(String, Option<ChatAction>, Vec<String>)> {
    let start = content.find('{')?;
    let end = content.rfind('}')?;
    let value: serde_json::Value = serde_json::from_str(&content[start..=end]).ok()?;
    let reply = value.get("reply")?.as_str()?.trim().to_owned();
    if reply.is_empty() {
        return None;
    }
    let ids = value.get("station_ids").and_then(serde_json::Value::as_array).map(|items| items.iter().filter_map(serde_json::Value::as_str).map(str::to_owned).collect::<Vec<_>>()).unwrap_or_default();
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
