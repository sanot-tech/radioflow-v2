//! 🧊 CUBE: cdp-helpers | 📅 2026-12-21 | 🎯 screenshot + report check helpers for native CDP device passes.
//! 🔲 FACES: input → page/result/extra | output → PNG files + check rows | errors → String
//! 🧬 KIND: Pump helper | REPLACE: check assertions can grow without launching Chrome
//! 🧩 NEIGHBORS: cdp-device, rf-cdp bin | ⚡ PATH: sync JSON helpers + CDP screenshot event
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotFormat;
use chromiumoxide::page::{Page, ScreenshotParams};
use std::path::Path;

pub async fn screenshot(page: &Page, path: &Path) -> Result<String, String> {
    let params = ScreenshotParams::builder().format(CaptureScreenshotFormat::Png).build();
    page.save_screenshot(params, path).await.map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
pub fn shots_to_strings(shots: &[String]) -> Vec<String> {
    shots.to_vec()
}
pub fn add_check(result: &mut serde_json::Value, name: &str, pass: bool, detail: impl Into<String>) {
    let detail = detail.into();
    if let Some(list) = result.get_mut("checks").and_then(serde_json::Value::as_array_mut) {
        list.push(serde_json::json!({ "name": name, "pass": pass, "detail": detail }));
    }
}
pub fn add_device_checks(result: &mut serde_json::Value, name: &str, extra: &serde_json::Value) {
    let eq = extra.get("eqOpen").and_then(serde_json::Value::as_bool) == Some(true);
    if name == "mobile" {
        add_check(result, "mobile menu opens", extra.get("menuOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(result, "mobile equalizer opens", eq, "");
    } else if name == "tablet" {
        add_check(result, "tablet equalizer opens", eq, "");
    }
}
pub fn add_desktop_checks(result: &mut serde_json::Value, extra: &serde_json::Value, restored: &serde_json::Value) {
    let detail = |value: &serde_json::Value, pointer: &str| value.pointer(pointer).map_or_else(String::new, |v| v.as_str().map_or_else(|| v.to_string(), str::to_owned));
    add_check(result, "desktop audio graph built", extra.pointer("/audio/built").and_then(serde_json::Value::as_bool) == Some(true), detail(extra, "/audio/bins"));
    add_check(result, "desktop real audio playing", extra.get("playingPhase").and_then(serde_json::Value::as_str) == Some("playing"), detail(extra, "/playingPhase"));
    add_check(result, "desktop equalizer opens", extra.get("eqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
    let chat_ok = extra.get("chatMessages").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2 && !extra.get("lastAssistant").and_then(serde_json::Value::as_str).unwrap_or("").is_empty();
    add_check(result, "desktop self-heals on stream end", extra.get("toneReconnected").and_then(serde_json::Value::as_bool) == Some(true), "");
    add_check(result, "desktop chat replies", chat_ok, detail(extra, "/lastAssistant"));
    let volume = restored.get("restoredVolume").and_then(serde_json::Value::as_f64).is_some_and(|v| (v - 0.55).abs() < 0.02);
    add_check(result, "desktop volume persisted", volume, detail(restored, "/restoredVolume"));
    add_check(result, "desktop eq open persisted", restored.get("restoredEqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
    add_check(result, "desktop chat history persisted", restored.get("restoredChat").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2, detail(restored, "/restoredChat"));
    add_check(result, "desktop station restored", restored.get("restoredStation").and_then(serde_json::Value::as_str).is_some_and(|s| !s.is_empty()), detail(restored, "/restoredStation"));
    let keys = restored.get("storageKeys").and_then(serde_json::Value::as_array).is_some_and(|a| a.iter().any(|v| v.as_str() == Some("radioflow.v2.state")));
    add_check(result, "desktop storage keys present", keys, "");
}
