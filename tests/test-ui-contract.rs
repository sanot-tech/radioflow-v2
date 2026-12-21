//! 🧪 UI cube contract tests: persistence, no-fake visualizer, real audio graph, dark design, weight.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
const INDEX: &str = include_str!("../ui/index.html");
const BASE: &str = include_str!("../ui/styles/cube-base.css");
const TOKENS: &str = include_str!("../ui/styles/cube-tokens.css");
const STORAGE: &str = include_str!("../ui/cubes/cube-storage.js");
const STATE: &str = include_str!("../ui/cubes/cube-state.js");
const ENGINE: &str = include_str!("../ui/cubes/cube-audio-engine.js");
const GRAPH: &str = include_str!("../ui/cubes/cube-audio-graph.js");
const VIS: &str = include_str!("../ui/cubes/cube-visualizer.js");
const VISDRAW: &str = include_str!("../ui/cubes/cube-visualizer-draw.js");
const MAP: &str = include_str!("../ui/cubes/cube-spectrum-map.js");
const CHAT: &str = include_str!("../ui/cubes/cube-chat.js");
const CHIPS: &str = include_str!("../ui/cubes/cube-chat-chips.js");
const CHATRENDER: &str = include_str!("../ui/cubes/cube-chat-render.js");
const PLAYER: &str = include_str!("../ui/cubes/cube-player.js");
const RECORDER: &str = include_str!("../ui/cubes/cube-recorder.js");
const HOME: &str = include_str!("../ui/cubes/cube-home.js");
const EQ: &str = include_str!("../ui/cubes/cube-eq-panel.js");
const SEARCH: &str = include_str!("../ui/cubes/cube-search-overlay.js");
const FIXED: &str = include_str!("../ui/cubes/cube-fixed-controls.js");
const DIALOGS: &str = include_str!("../ui/cubes/cube-dialogs.js");
const GUIDEMOD: &str = include_str!("../ui/cubes/cube-guide.js");
const ROUTER: &str = include_str!("../ui/cubes/cube-router.js");
const PRESETS_JS: &str = include_str!("../ui/cubes/cube-presets.js");

t!(index_has_markers, {
    for m in ["<html lang=\"en\">", "id=\"main\"", "id=\"rf-home-root\"", "class=\"rf-skip\"", "type=\"module\"", "id=\"rf-audio\"", "aria-live"] {
        assert!(INDEX.contains(m), "missing {m}");
    }
});
t!(index_links_all_css, {
    for n in ["cube-tokens", "cube-base", "cube-layout", "cube-tiles", "cube-controls", "cube-player", "cube-dialogs", "cube-chat", "cube-audio", "cube-responsive"] {
        assert!(INDEX.contains(&format!("/ui/styles/{n}.css")), "missing {n}");
    }
});
t!(tokens_dark_palette, {
    for m in ["--bg: #04060b", "--text: #eef3ff", "--accent: #7c9cff", "--cyan: #55e6ff"] {
        assert!(TOKENS.contains(m), "missing {m}");
    }
});
t!(base_selection_lock, {
    assert!(BASE.contains("user-select: none"));
    assert!(BASE.contains("input, textarea, [contenteditable=\"true\"]"));
    assert!(BASE.contains("user-select: text"));
});
t!(base_reduced_motion, {
    assert!(BASE.contains("prefers-reduced-motion: reduce"));
    assert!(BASE.contains("animation-duration: 0.01ms"));
});
t!(base_focus_visible, {
    assert!(BASE.contains(":focus-visible"));
    assert!(BASE.contains("outline: 2px solid var(--cyan)"));
});
t!(storage_prefix, {
    assert!(STORAGE.contains("radioflow.v2."));
    assert!(STORAGE.contains("legacyRead"));
    assert!(STORAGE.contains("legacyRemove"));
});
t!(storage_handles_corruption, {
    assert!(STORAGE.contains("catch { return fallback; }"));
    assert!(STORAGE.contains("catch { return false; }"));
});
t!(state_has_all_persistent_fields, {
    for k in ["currentStation", "queue", "recent", "favorites", "search", "stationsCache", "chat", "settings", "eq", "enhancer", "recordings", "searchOverlay"] {
        assert!(STATE.contains(&format!("{k}:")), "missing state {k}");
    }
});
t!(state_defaults_dark_ui_fields, {
    for m in ["notifications: true", "guideSeen: false", "showFps: false", "visualizerMode: 'cubes'", "palette: 'aurora'", "quality: 'auto'"] {
        assert!(STATE.contains(m), "missing default {m}");
    }
});
t!(state_persists_every_dispatch, {
    assert!(STATE.contains("write(KEY, state)"));
    assert!(STATE.contains("export function dispatch"));
});
t!(state_legacy_chat_migrates, {
    assert!(STATE.contains("radioflow_chat_messages"));
    assert!(STATE.contains("slice(-60)"));
});
t!(state_reset_supported, {
    assert!(STATE.contains("export function resetState"));
    assert!(STATE.contains("remove(KEY)"));
});
t!(engine_sets_volume_before_graph, {
    assert!(ENGINE.contains("audioEl.volume = Math.max"));
});
t!(engine_applies_persisted_state, {
    assert!(ENGINE.contains("subscribe((state) => apply(state))"));
});
t!(graph_has_ten_band_eq, {
    assert!(GRAPH.contains("BAND_CENTERS.map"));
    assert!(GRAPH.contains("createBiquadFilter"));
});
t!(graph_has_exciter, {
    assert!(GRAPH.contains("createWaveShaper"));
    assert!(GRAPH.contains("highpass"));
    assert!(GRAPH.contains("makeCurve"));
});
t!(graph_has_maximizer, {
    assert!(GRAPH.contains("createDynamicsCompressor"));
});
t!(graph_has_bass_and_analyser, {
    assert!(GRAPH.contains("lowshelf"));
    assert!(GRAPH.contains("createAnalyser"));
    assert!(GRAPH.contains("fftSize = 1024"));
});
t!(visualizer_uses_real_fft, {
    assert!(VIS.contains("readSpectrum(bytes)"));
    assert!(VIS.contains("requestAnimationFrame"));
    assert!(!VIS.contains("Date.now"));
    assert!(!VIS.contains("Math.random"));
});
t!(visualizer_no_fake_when_no_signal, {
    assert!(VIS.contains("drawIdle"));
    assert!(MAP.contains("levelsFromBytes"));
    assert!(MAP.contains("smoothLevels"));
});
t!(visualizer_pauses_when_hidden, {
    assert!(VIS.contains("document.hidden"));
    assert!(VIS.contains("visibilitychange"));
});
t!(visualizer_respects_reduced_motion, {
    assert!(VIS.contains("prefers-reduced-motion: reduce"));
});
t!(visualizer_cube_modes_and_palettes, {
    assert!(VISDRAW.contains("aurora"));
    assert!(VISDRAW.contains("ember"));
    assert!(VISDRAW.contains("ocean"));
    assert!(VISDRAW.contains("roundRect"));
});
t!(eq_has_preset_and_10_bands, {
    assert!(PRESETS_JS.contains("BAND_LABELS"));
    assert!(EQ.contains("rf:eq-toggle"));
    assert!(PRESETS_JS.matches("id: '").count() >= 16);
});
t!(eq_has_exciter_bass_maximizer, {
    let dom = include_str!("../ui/cubes/cube-eq-view.js");
    for m in ["Exciter", "Bass boost", "Maximizer"] {
        assert!(dom.contains(m), "missing {m}");
    }
});
t!(chat_has_13_chips, {
    assert_eq!(CHIPS.matches("label: '").count(), 13);
});
t!(chat_uses_server_api, {
    assert!(CHAT.contains("await chat("));
    assert!(!CHAT.contains("OPENROUTER"));
    assert!(!CHAT.contains("Qwen"));
    assert!(!CHAT.contains("Zhipu"));
});
t!(chat_renders_safe_text, {
    assert!(CHATRENDER.contains("textContent"));
    assert!(!CHATRENDER.contains("innerHTML"));
});
t!(chat_handles_actions, {
    for m in ["action.type === 'play'", "action.type === 'eq'", "action.type === 'navigate'"] {
        assert!(CHAT.contains(m), "missing {m}");
    }
});
t!(chat_respects_enter_shift, {
    let panel = include_str!("../ui/cubes/cube-chat-panel.js");
    assert!(panel.contains("!event.shiftKey"));
});
t!(player_events_only, {
    for m in ["bindAudioEvents", "load()", "play()", "wasPlaying", "armGestureResume"] {
        assert!(PLAYER.contains(m), "missing {m}");
    }
});
t!(player_transport_no_timers, {
    let t = include_str!("../ui/cubes/cube-player-transport.js");
    assert!(t.contains("bindAudioEvents"));
    assert!(!t.contains("setTimeout"));
});
t!(recorder_webm_local, {
    assert!(RECORDER.contains("captureStream"));
    assert!(RECORDER.contains("MediaRecorder"));
    assert!(RECORDER.contains("audio/webm"));
    assert!(RECORDER.contains("radioflow.webm"));
});
t!(home_route_cache_persistence, {
    assert!(HOME.contains("stationsCache"));
    assert!(HOME.contains("requestAnimationFrame"));
    assert!(HOME.contains("rf:play-station"));
});
t!(search_overlay_keyboard, {
    for m in ["ArrowDown", "ArrowUp", "Enter", "Escape", "queueMicrotask"] {
        assert!(SEARCH.contains(m), "missing {m}");
    }
});
t!(fixed_controls_all_tools, {
    for m in ["random", "genres", "countries", "chat", "search", "favorites", "sound", "volume"] {
        assert!(FIXED.contains(m), "missing tool {m}");
    }
});
t!(dialogs_persist_settings, {
    for m in ["notifications", "showFps", "visualizerMode", "palette", "quality", "Reset all browser data"] {
        assert!(DIALOGS.contains(m), "missing setting {m}");
    }
});
t!(guide_blocks_outside_click, {
    assert!(GUIDEMOD.contains("outside click must not close"));
    assert!(GUIDEMOD.contains("Start exploring"));
});
t!(router_persists_scroll_and_route, {
    assert!(ROUTER.contains("SCROLL_KEY"));
    assert!(ROUTER.contains("history.pushState"));
});
t!(ui_modules_no_external_imports, {
    for src in [STORAGE, STATE, ENGINE, GRAPH, VIS, CHAT, PLAYER, HOME, EQ, SEARCH, FIXED, DIALOGS, ROUTER] {
        assert!(!src.contains("from 'http"));
        assert!(!src.contains("from \"http"));
    }
});
t!(preset_ids_match_rust, {
    for p in radioflow::cubes::law::cube_presets::PRESETS {
        assert!(PRESETS_JS.contains(&format!("id: '{}'", p.id)), "UI missing preset {}", p.id);
    }
});
t!(first_load_gzip_budget, {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("gzip").arg("-9").arg("-c").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn() else {
        return;
    };
    let mut data = String::new();
    data.push_str(INDEX);
    data.push_str(BASE);
    data.push_str(TOKENS);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut files = vec![root.join("main.js")];
    for dir in ["cubes", "styles"] {
        let Ok(rd) = std::fs::read_dir(root.join(dir)) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().and_then(|x| x.to_str());
            if (dir == "cubes" && ext == Some("js")) || (dir == "styles" && ext == Some("css")) {
                files.push(p);
            }
        }
    }
    for p in files {
        if let Ok(s) = std::fs::read_to_string(p) {
            data.push_str(&s);
        }
    }
    child.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.stdout.len() <= 48 * 1024, "first load gzip {} exceeds 48 KiB", out.stdout.len());
});
