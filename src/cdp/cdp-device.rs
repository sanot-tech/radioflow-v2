//! 🧊 CUBE: cdp-device | 📅 2026-12-21 | 🎯 native CDP device pass: screenshots, checks, audio recovery and persistence.
//! 🔲 FACES: input → url/out/viewport | output → JSON report + PNG files | errors → String
//! 🧬 KIND: Pump (audit) | REPLACE: same checks run on any origin; no timers, only CDP events + rAF
//! 🧩 NEIGHBORS: cdp-helpers, JS check scripts, rf-cdp bin | ⚡ PATH: native CDP via chromiumoxide
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::handler::viewport::Viewport;
use futures_util::StreamExt;
use std::path::{Path, PathBuf};

#[path = "cdp-helpers.rs"]
mod cdp_helpers;
use cdp_helpers::{add_desktop_checks, add_device_checks, screenshot, shots_to_strings};

const CHECKS: &str = include_str!("rf-checks.js");
const EXTRA: &str = include_str!("cdp-extra.js");
const PLAY_EQ: &str = include_str!("cdp-play-eq.js");
const OPEN_CENTER: &str = include_str!("cdp-open-center.js");
const RESTORE: &str = include_str!("cdp-restore.js");

/// Run one device pass. Returns measurements, added checks and saved screenshot paths.
pub async fn audit_device(url: &str, out_dir: &Path, name: &str, width: u32, height: u32, mobile: bool) -> Result<serde_json::Value, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let viewport = Viewport { width, height, device_scale_factor: Some(1.0), emulating_mobile: mobile, is_landscape: width >= height, has_touch: mobile };
    let profile = std::env::temp_dir().join(format!("rf-cdp-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&profile);
    let config = BrowserConfig::builder()
        .chrome_executable("/usr/bin/google-chrome")
        .no_sandbox()
        .user_data_dir(&profile)
        .request_timeout(std::time::Duration::from_secs(120))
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
    let eval = |script: &'static str| {
        let page = &page;
        async move { page.evaluate(script).await.map_err(|e| e.to_string())?.into_value::<serde_json::Value>().map_err(|e| e.to_string()) }
    };
    let result = eval(CHECKS).await?;
    let shot = |suffix: &str| -> PathBuf { out_dir.join(format!("{name}{suffix}")) };
    let mut shots = vec![screenshot(&page, &shot("-home.png")).await?];
    if name == "desktop" {
        eval(PLAY_EQ).await?;
        shots.push(screenshot(&page, &shot("-equalizer.png")).await?);
    }
    let extra_script = format!("({EXTRA})({})", serde_json::to_string(name).map_err(|e| e.to_string())?);
    let extra = page.evaluate(extra_script.as_str()).await.map_err(|e| e.to_string())?.into_value::<serde_json::Value>().map_err(|e| e.to_string())?;
    if name == "desktop" {
        shots.push(screenshot(&page, &shot("-chat.png")).await?);
        let center = eval(OPEN_CENTER).await?;
        shots.push(screenshot(&page, &shot("-audio-center.png")).await?);
        page.goto(url).await.map_err(|e| e.to_string())?;
        let restored = eval(RESTORE).await?;
        let mut merged = result.clone();
        add_desktop_checks(&mut merged, &extra, &center, &restored);
        if let Some(obj) = merged.as_object_mut() {
            obj.insert("extra".into(), extra);
            obj.insert("center".into(), center);
            obj.insert("restored".into(), restored);
            obj.insert("screenshots".into(), serde_json::json!(shots_to_strings(&shots)));
        }
        let _ = browser.close().await;
        let _ = handle.await;
        let _ = std::fs::remove_dir_all(&profile);
        return Ok(merged);
    }
    match name {
        "tablet" => shots.push(screenshot(&page, &shot("-genres.png")).await?),
        "mobile" => shots.push(screenshot(&page, &shot("-audio-center.png")).await?),
        "car" => shots.push(screenshot(&page, &shot("-audio-center.png")).await?),
        _ => {}
    }
    let mut merged = result;
    add_device_checks(&mut merged, name, &extra);
    if let Some(obj) = merged.as_object_mut() {
        obj.insert("extra".into(), extra);
        obj.insert("screenshots".into(), serde_json::json!(shots_to_strings(&shots)));
    }
    let _ = browser.close().await;
    let _ = handle.await;
    let _ = std::fs::remove_dir_all(&profile);
    Ok(merged)
}
