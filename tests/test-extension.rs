//! 🧪 YouTube enhancer extension contract: MV3, lightweight graph, persistence, no timers.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
const MANIFEST: &str = include_str!("../extension/youtube/manifest.json");
const AUDIO: &str = include_str!("../extension/youtube/audio.js");
const CONTENT: &str = include_str!("../extension/youtube/content.js");
t!(manifest_is_mv3, {
    let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    assert_eq!(v["manifest_version"], 3);
});
t!(manifest_matches_youtube, {
    let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    assert!(v["content_scripts"][0]["matches"].as_array().unwrap().iter().any(|m| m == "https://www.youtube.com/*"));
});
t!(manifest_scripts_order, {
    let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    let js = v["content_scripts"][0]["js"].as_array().unwrap();
    assert_eq!(js[0], "audio.js");
    assert_eq!(js[1], "content.js");
});
t!(manifest_minimal_permissions, {
    let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
    let perms = v["permissions"].as_array().unwrap();
    assert_eq!(perms.len(), 1);
    assert_eq!(perms[0], "storage");
});
t!(audio_has_ten_bands, {
    assert!(AUDIO.contains("const BANDS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]"));
});
t!(audio_has_biquad, {
    assert!(AUDIO.contains("createBiquadFilter"));
});
t!(audio_has_exciter, {
    assert!(AUDIO.contains("createWaveShaper"));
    assert!(AUDIO.contains("highpass"));
});
t!(audio_has_maximizer, {
    assert!(AUDIO.contains("createDynamicsCompressor"));
});
t!(audio_has_bypass, {
    assert!(AUDIO.contains("bypass.gain.value"));
    assert!(AUDIO.contains("master.gain.value"));
});
t!(audio_no_oversample_cpu_waste, {
    assert!(AUDIO.contains("oversample = 'none'"));
});
t!(audio_no_timers, {
    assert!(!AUDIO.contains("setTimeout"));
    assert!(!AUDIO.contains("setInterval"));
    assert!(!AUDIO.contains("requestAnimationFrame"));
});
t!(content_no_timers, {
    assert!(!CONTENT.contains("setTimeout"));
    assert!(!CONTENT.contains("setInterval"));
    assert!(!CONTENT.contains("requestAnimationFrame"));
});
t!(content_persists_toggle, {
    assert!(CONTENT.contains("chrome.storage.local.set"));
    assert!(CONTENT.contains("chrome.storage.local.get"));
});
t!(content_handles_spa_navigation, {
    assert!(CONTENT.contains("yt-navigate-finish"));
});
t!(content_gesture_resume, {
    assert!(CONTENT.contains("pointerdown"));
    assert!(CONTENT.contains("armGesture"));
});
t!(content_accessible_button, {
    assert!(CONTENT.contains("aria-label"));
    assert!(CONTENT.contains("aria-pressed"));
});
t!(extension_files_small, {
    assert!(AUDIO.lines().count() <= 100);
    assert!(CONTENT.lines().count() <= 100);
});
