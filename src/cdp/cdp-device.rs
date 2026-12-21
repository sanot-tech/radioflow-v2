//! 🧊 CUBE: cdp-device | 📅 2026-12-21 | 🎯 native CDP device pass: launch Chrome, collect checks, screenshots, interactions
//! 🔲 FACES: input → url/out/viewport | output → JSON report + PNG files | errors → String
//! 🧬 KIND: Pump (audit) | REPLACE: same checks run on any origin; no timers, only CDP events + rAF
//! 🧩 NEIGHBORS: rf-checks.js, cdp-extra.js, rf-cdp bin | ⚡ PATH: native CDP via chromiumoxide, no Playwright
use std::path::{Path, PathBuf};
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::handler::viewport::Viewport;
use chromiumoxide::page::ScreenshotParams;
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotFormat;
use futures_util::StreamExt;

const CHECKS: &str = include_str!("rf-checks.js");
const EXTRA: &str = include_str!("cdp-extra.js");

/// Run one device pass. `mode` is desktop/tablet/mobile; returns measurements + saved files.
pub async fn audit_device(url: &str, out_dir: &Path, name: &str, width: u32, height: u32, mobile: bool) -> Result<serde_json::Value, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let viewport = Viewport { width, height, device_scale_factor: Some(1.0), emulating_mobile: mobile, is_landscape: true, has_touch: mobile };
    let profile = std::env::temp_dir().join(format!("rf-cdp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&profile);
    let config = BrowserConfig::builder()
        .chrome_executable("/usr/bin/google-chrome")
        .no_sandbox()
        .user_data_dir(&profile)
        .viewport(viewport)
        .arg("--disable-gpu")
        .arg("--disable-dev-shm-usage")
        .arg("--autoplay-policy=no-user-gesture-required")
        .arg("--force-color-profile=srgb")
        .arg("--no-first-run")
        .build()
        .map_err(|e| e.to_string())?;
    let (mut browser, mut handler) = Browser::launch(config).await.map_err(|e| e.to_string())?;
    let handle = tokio::task::spawn(async move { while handler.next().await.is_some() {} });
    let page = browser.new_page("about:blank").await.map_err(|e| e.to_string())?;
    page.evaluate_on_new_document("window.__rfErrors=[];window.addEventListener('error',function(e){window.__rfErrors.push(String(e.message||e.error));});window.addEventListener('unhandledrejection',function(e){window.__rfErrors.push(String(e.reason));});").await.map_err(|e| e.to_string())?;
    page.goto(url).await.map_err(|e| e.to_string())?;
    let result = page.evaluate(CHECKS).await.map_err(|e| e.to_string())?.into_value::<serde_json::Value>().map_err(|e| e.to_string())?;
    let shot = |suffix: &str| -> PathBuf { out_dir.join(format!("{name}{suffix}")) };
    let base = screenshot(&page, &shot("-home.png")).await?;
    let mut shots = vec![base];
    if name == "desktop" {
        page.evaluate("(async()=>{const raf=()=>new Promise(r=>requestAnimationFrame(r));const b=document.querySelector('[data-player=\"eq\"]');if(b)b.click();await raf();await raf();return true;})()").await.map_err(|e| e.to_string())?;
        shots.push(screenshot(&page, &shot("-equalizer.png")).await?);
    }
    let extra_script = format!("({EXTRA})({})", serde_json::to_string(name).map_err(|e| e.to_string())?);
    let extra = page.evaluate(extra_script.as_str()).await.map_err(|e| e.to_string())?.into_value::<serde_json::Value>().map_err(|e| e.to_string())?;
    match name {
        "desktop" => {
            shots.push(screenshot(&page, &shot("-chat.png")).await?);
            page.evaluate("(async()=>{const raf=()=>new Promise(r=>requestAnimationFrame(r));const s=document.querySelector('.rf-tool[data-fixed-action=\"sound\"]');if(s)s.click();await raf();await raf();return true;})()").await.map_err(|e| e.to_string())?;
            page.goto(url).await.map_err(|e| e.to_string())?;
            let restored = page.evaluate("(async()=>{const raf=()=>new Promise(r=>requestAnimationFrame(r));for(let i=0;i<240;i++){if(window.__radioflow){const s=window.__radioflow.getState();if(s.currentStation&&s.currentStation.id==='rf-test-tone')break;}await raf();}const s=window.__radioflow.getState();return {restoredStation:s.currentStation?s.currentStation.id:null,restoredVolume:s.volume,restoredEqOpen:s.eq.open,restoredChat:s.chat.messages.length,restoredDraft:typeof s.chat.draft==='string',storageKeys:Object.keys(localStorage).filter(k=>k.startsWith('radioflow.v2.')).sort()};})()").await.map_err(|e| e.to_string())?.into_value::<serde_json::Value>().map_err(|e| e.to_string())?;
            let mut merged = result.clone();
            add_check(&mut merged, "desktop audio graph built", extra.pointer("/audio/built").and_then(serde_json::Value::as_bool) == Some(true), extra.pointer("/audio/bins").map_or("0".to_owned(), |v| v.to_string()));
            add_check(&mut merged, "desktop real audio playing", extra.get("playingPhase").and_then(serde_json::Value::as_str) == Some("playing"), extra.get("playingPhase").cloned().unwrap_or_default().to_string());
            add_check(&mut merged, "desktop equalizer opens", extra.get("eqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
            add_check(&mut merged, "desktop chat replies", extra.get("chatMessages").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2 && !extra.get("lastAssistant").and_then(serde_json::Value::as_str).unwrap_or("").is_empty(), extra.get("lastAssistant").cloned().unwrap_or_default().to_string());
            add_check(&mut merged, "desktop volume persisted", restored.get("restoredVolume").and_then(serde_json::Value::as_f64).map(|v| (v - 0.55).abs() < 0.02).unwrap_or(false), restored.get("restoredVolume").cloned().unwrap_or_default().to_string());
            add_check(&mut merged, "desktop eq open persisted", restored.get("restoredEqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
            add_check(&mut merged, "desktop chat history persisted", restored.get("restoredChat").and_then(serde_json::Value::as_u64).unwrap_or(0) >= 2, restored.get("restoredChat").cloned().unwrap_or_default().to_string());
            add_check(&mut merged, "desktop station restored", restored.get("restoredStation").and_then(serde_json::Value::as_str).map(|s| !s.is_empty()).unwrap_or(false), restored.get("restoredStation").cloned().unwrap_or_default().to_string());
            add_check(&mut merged, "desktop storage keys present", restored.get("storageKeys").and_then(serde_json::Value::as_array).map(|a| a.iter().any(|v| v.as_str() == Some("radioflow.v2.state"))).unwrap_or(false), "");
            if let Some(obj) = merged.as_object_mut() { obj.insert("extra".into(), extra); obj.insert("restored".into(), restored); obj.insert("screenshots".into(), serde_json::json!(shots_to_strings(&shots))); }
            let _ = browser.close().await; let _ = handle.await; let _ = std::fs::remove_dir_all(&profile);
            return Ok(merged);
        }
        "tablet" => shots.push(screenshot(&page, &shot("-sound.png")).await?),
        "mobile" => shots.push(screenshot(&page, &shot("-menu-sound.png")).await?),
        _ => {}
    }
    let mut merged = result;
    if name == "mobile" {
        add_check(&mut merged, "mobile menu opens", extra.get("menuOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
        add_check(&mut merged, "mobile equalizer opens", extra.get("eqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
    } else if name == "tablet" {
        add_check(&mut merged, "tablet equalizer opens", extra.get("eqOpen").and_then(serde_json::Value::as_bool) == Some(true), "");
    }
    if let Some(obj) = merged.as_object_mut() {
        obj.insert("extra".into(), extra);
        obj.insert("screenshots".into(), serde_json::json!(shots_to_strings(&shots)));
    }
    let _ = browser.close().await; let _ = handle.await; let _ = std::fs::remove_dir_all(&profile);
    Ok(merged)
}

async fn screenshot(page: &chromiumoxide::page::Page, path: &Path) -> Result<String, String> {
    let params = ScreenshotParams::builder().format(CaptureScreenshotFormat::Png).build();
    page.save_screenshot(params, path).await.map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
fn shots_to_strings(shots: &[String]) -> Vec<String> { shots.to_vec() }
fn add_check(result: &mut serde_json::Value, name: &str, pass: bool, detail: impl Into<String>) {
    let detail = detail.into();
    if let Some(list) = result.get_mut("checks").and_then(serde_json::Value::as_array_mut) {
        list.push(serde_json::json!({ "name": name, "pass": pass, "detail": detail }));
    }
}
