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
fn text<'a>(value: &'a serde_json::Value, key: &str) -> &'a str {
    value.get(key).and_then(serde_json::Value::as_str).unwrap_or("")
}
fn bool_of(value: &serde_json::Value, key: &str) -> bool {
    value.get(key).and_then(serde_json::Value::as_bool) == Some(true)
}
pub fn add_device_checks(result: &mut serde_json::Value, name: &str, extra: &serde_json::Value) {
    if name == "tablet" {
        add_check(result, "tablet genres dialog opens", extra.get("genreDialogOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(result, "tablet genres loaded", extra.get("genreItems").and_then(serde_json::Value::as_u64).unwrap_or(0) > 0, text(extra, "genreFirst"));
        add_check(result, "tablet countries loaded", extra.get("countryItems").and_then(serde_json::Value::as_u64).unwrap_or(0) > 0, "");
        add_check(result, "tablet genre name visible", !text(extra, "genreFirst").is_empty(), text(extra, "genreFirst"));
        add_check(
            result,
            "tablet genres and countries are separate panels",
            bool_of(extra, "separatePanels") && bool_of(extra, "genrePanelOnlyGenres") && bool_of(extra, "countryPanelOnlyCountries"),
            text(extra, "panelHeadings"),
        );
        add_check(result, "tablet separate panel headings", text(extra, "panelHeadings") == "Genres,Countries", text(extra, "panelHeadings"));
        add_check(result, "tablet dialog title is Genres & Countries", text(extra, "dialogTitle") == "Genres & Countries", text(extra, "dialogTitle"));
        add_check(result, "tablet countries tool opens countries panel", bool_of(extra, "countryDialogOpen") && bool_of(extra, "countryFocused"), "");
        add_check(result, "tablet country names hide leading The", bool_of(extra, "countryNamesNoThe"), text(extra, "countryFirst"));
    } else if name == "mobile" {
        add_check(result, "mobile menu opens", extra.get("menuOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(result, "mobile audio center opens", extra.get("audioCenterOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(result, "mobile station title in audio center", !text(extra, "acTitle").is_empty(), text(extra, "acTitle"));
        add_check(result, "mobile audio center equalizer fits", bool_of(extra, "acEqFits"), "");
    } else if name == "car" {
        add_check(result, "car audio center opens", extra.get("audioCenterOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(result, "car station title in audio center", !text(extra, "acTitle").is_empty(), text(extra, "acTitle"));
        add_check(result, "car audio center equalizer fits", bool_of(extra, "acEqFits"), "");
    }
}
pub fn add_desktop_checks(result: &mut serde_json::Value, extra: &serde_json::Value, center: &serde_json::Value, restored: &serde_json::Value) {
    add_check(result, "desktop audio graph built", extra.pointer("/audio/built").and_then(serde_json::Value::as_bool) == Some(true), "");
    add_check(result, "desktop station playing", text(extra, "playingPhase") == "Playing", text(extra, "playingPhase"));
    add_check(result, "desktop recovers silent stream stall", bool_of(extra, "stallRecovered"), "");
    add_check(result, "desktop recovers unexpected pause", bool_of(extra, "pauseRecovered"), "");
    add_check(result, "desktop recovers stream end", bool_of(extra, "toneReconnected"), "");
    add_check(result, "desktop eight visualizer modes", bool_of(extra, "modeCycleOk"), "");
    add_check(result, "desktop now playing visible", bool_of(extra, "nowPlayingVisible"), "");
    add_check(result, "desktop visualizer sized", bool_of(extra, "visualizerSized"), "");
    add_check(result, "desktop equalizer opens with station", bool_of(extra, "eqOpen") && !text(extra, "eqStation").is_empty(), text(extra, "eqStation"));
    add_check(result, "desktop equalizer shows station name", text(extra, "eqStation").contains("Test Tone"), text(extra, "eqStation"));
    add_check(result, "desktop equalizer huge full-width", bool_of(extra, "eqHugeFullWidth"), "");
    add_check(
        result,
        "desktop quick toolbar gap above player",
        extra.get("toolbarPlayerGap").and_then(serde_json::Value::as_f64).unwrap_or(0.0) > 6.0,
        extra.get("toolbarPlayerGap").map(|v| v.to_string()).unwrap_or_default(),
    );
    add_check(
        result,
        "desktop chat replies",
        extra.get("chatMessages").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2 && !text(extra, "lastAssistant").is_empty(),
        text(extra, "lastAssistant"),
    );
    add_check(result, "desktop audio center opens", bool_of(center, "open") && !text(center, "title").is_empty(), text(center, "title"));
    add_check(result, "desktop audio center equalizer fits", bool_of(center, "acEqFits"), "");
    let volume = restored.get("restoredVolume").and_then(serde_json::Value::as_f64).is_some_and(|v| (v - 0.55).abs() < 0.02);
    add_check(result, "desktop volume persisted", volume, restored.get("restoredVolume").cloned().unwrap_or_default().to_string());
    add_check(result, "desktop audio center persisted", bool_of(restored, "restoredAudioCenter"), "");
    add_check(result, "desktop chat history persisted", restored.get("restoredChat").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2, "");
    add_check(result, "desktop station restored", !text(restored, "restoredStation").is_empty(), text(restored, "restoredStation"));
    let keys = restored.get("storageKeys").and_then(serde_json::Value::as_array).is_some_and(|a| a.iter().any(|v| v.as_str() == Some("radioflow.v2.state")));
    add_check(result, "desktop storage keys present", keys, "");
}
