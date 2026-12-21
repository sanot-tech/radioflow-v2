//! 🧊 CUBE: chat-action-validate
//! 📅 DATE: 2026-12-21
//! 🎯 PURPOSE: validate model-proposed actions against server-owned facts (no invented URLs).
//! 🔲 FACES: input → candidate ids + action | output → safe action | errors → None
//! 🧬 KIND: Law | REPLACE: any model adapter validates through this cube
//! 🧩 NEIGHBORS: AI gateway assistant | ⚡ PATH: sync, no IO
use crate::cubes::law::cube_chat_types::{ChatAction, ChatResponse};
use crate::cubes::law::cube_presets::preset_by_id;

/// Keep an action only when it references a station we fetched or a known preset/path.
#[must_use]
pub fn validate_action(action: Option<ChatAction>, candidate_ids: &[String]) -> Option<ChatAction> {
    let action = action?;
    match action.kind.as_str() {
        "play" => {
            let id = action.station_id?;
            if candidate_ids.iter().any(|c| c == &id) { Some(ChatAction::play(id)) } else { None }
        }
        "eq" => {
            let preset = action.preset?;
            if preset_by_id(&preset).is_some() { Some(ChatAction::eq(preset)) } else { None }
        }
        "navigate" => {
            let path = action.path?;
            let allowed = ["/", "/favorites", "/genres", "/countries", "/genre/top-vote", "/genre/trending", "/guide"];
            if allowed.contains(&path.as_str()) { Some(ChatAction::navigate(path)) } else { None }
        }
        _ => None,
    }
}

pub fn validate_response(response: &ChatResponse, candidate_ids: &[String]) -> Result<ChatResponse, String> {
    response.validate()?;
    let mut out = response.clone();
    out.action = validate_action(response.action.clone(), candidate_ids);
    Ok(out)
}
