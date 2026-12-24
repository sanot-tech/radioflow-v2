//! 🧪 UI cube contract tests: classic layout, one Now Playing + Equalizer cube, 8 visualizer modes, Audio Center, images, all genres.
#![allow(clippy::unwrap_used, clippy::expect_used)]
macro_rules! t { ($name:ident, $body:block) => { #[test] fn $name() $body }; }
const INDEX: &str = include_str!("../ui/index.html");
const BASE: &str = include_str!("../ui/styles/cube-base.css");
const TOKENS: &str = include_str!("../ui/styles/cube-tokens.css");
const HEADER_CSS: &str = include_str!("../ui/styles/cube-header.css");
const PLAYER_CSS: &str = include_str!("../ui/styles/cube-player.css");
const FORMAT: &str = include_str!("../ui/cubes/cube-format.js");
const HOME_PAGER: &str = include_str!("../ui/cubes/cube-home-pager.js");
const CAR_CSS: &str = include_str!("../ui/styles/cube-car.css");
const CENTER_CSS: &str = include_str!("../ui/styles/cube-audio-center.css");
const STORAGE: &str = include_str!("../ui/cubes/cube-storage.js");
const STATE: &str = include_str!("../ui/cubes/cube-state.js");
const API: &str = include_str!("../ui/cubes/cube-api.js");
const HEADER: &str = include_str!("../ui/cubes/cube-header.js");
const FIXED: &str = include_str!("../ui/cubes/cube-fixed-controls.js");
const HOME: &str = include_str!("../ui/cubes/cube-home.js");
const HOME_VIEW: &str = include_str!("../ui/cubes/cube-home-view.js");
const HOME_ROUTE: &str = include_str!("../ui/cubes/cube-home-route.js");
const TILE: &str = include_str!("../ui/cubes/cube-station-tile.js");
const NOW: &str = include_str!("../ui/cubes/cube-now-playing.js");
const PLAYER: &str = include_str!("../ui/cubes/cube-player.js");
const PLAYER_UI: &str = include_str!("../ui/cubes/cube-player-ui.js");
const PLAYER_QUEUE: &str = include_str!("../ui/cubes/cube-player-queue.js");
const PLAYER_TRANSPORT: &str = include_str!("../ui/cubes/cube-player-transport.js");
const PLAYER_WATCHDOG: &str = include_str!("../ui/cubes/cube-player-watchdog.js");
const EQ_VIEW: &str = include_str!("../ui/cubes/cube-eq-view.js");
const EQ_PANEL: &str = include_str!("../ui/cubes/cube-eq-panel.js");
const SELECT: &str = include_str!("../ui/cubes/cube-select-dialogs.js");
const SELECT_LIST: &str = include_str!("../ui/cubes/cube-select-list.js");
const VIS: &str = include_str!("../ui/cubes/cube-visualizer.js");
const VIS_DRAW: &str = include_str!("../ui/cubes/cube-visualizer-draw.js");
const VIS_EXTRA: &str = include_str!("../ui/cubes/cube-visualizer-extra.js");
const VIS_DOCK: &str = include_str!("../ui/cubes/cube-visualizer-dock.js");
const CENTER: &str = include_str!("../ui/cubes/cube-audio-center.js");
const CENTER_VIEW: &str = include_str!("../ui/cubes/cube-audio-center-view.js");
const CENTER_EQ: &str = include_str!("../ui/cubes/cube-audio-center-eq.js");
const CENTER_CANVAS: &str = include_str!("../ui/cubes/cube-center-canvas.js");
const SCROLL: &str = include_str!("../ui/cubes/cube-scroll-buttons.js");
const DIALOGS: &str = include_str!("../ui/cubes/cube-dialogs.js");
const GUIDE: &str = include_str!("../ui/cubes/cube-guide.js");
const CHAT: &str = include_str!("../ui/cubes/cube-chat.js");
const CHAT_PANEL: &str = include_str!("../ui/cubes/cube-chat-panel.js");
const CHAT_RENDER: &str = include_str!("../ui/cubes/cube-chat-render.js");
const CHIPS: &str = include_str!("../ui/cubes/cube-chat-chips.js");
const PRESETS_JS: &str = include_str!("../ui/cubes/cube-presets.js");
const GRAPH: &str = include_str!("../ui/cubes/cube-audio-graph.js");
const AUDIO_CSS: &str = include_str!("../ui/styles/cube-audio.css");
const RESPONSIVE_CSS: &str = include_str!("../ui/styles/cube-responsive.css");
const DIALOGS_CSS: &str = include_str!("../ui/styles/cube-dialogs.css");
const CONTROLS_CSS: &str = include_str!("../ui/styles/cube-controls.css");
t!(index_has_classic_shell, {
    for m in [
        "<html lang=\"en\">",
        "id=\"main\"",
        "class=\"rf-skip\"",
        "id=\"rf-now-playing\"",
        "id=\"rf-visualizer\"",
        "id=\"rf-eq-panel\"",
        "id=\"rf-audio-center\"",
        "id=\"rf-scroll-buttons\"",
        "id=\"rf-audio\"",
        "type=\"module\"",
    ] {
        assert!(INDEX.contains(m), "missing {m}");
    }
    assert!(!INDEX.contains("rf-hero"));
});
t!(index_equalizer_inside_now_playing_cube, {
    let now = INDEX.find("id=\"rf-now-playing\"").unwrap();
    let eq = INDEX.find("id=\"rf-eq-panel\"").unwrap();
    let center = INDEX.find("id=\"rf-audio-center\"").unwrap();
    assert!(now < eq && eq < center);
    assert_eq!(INDEX.matches("id=\"rf-eq-panel\"").count(), 1);
});
t!(index_links_all_css, {
    for n in [
        "cube-tokens",
        "cube-base",
        "cube-header",
        "cube-layout",
        "cube-tiles",
        "cube-controls",
        "cube-player",
        "cube-dialogs",
        "cube-chat",
        "cube-audio",
        "cube-audio-center",
        "cube-car",
        "cube-responsive",
    ] {
        assert!(INDEX.contains(&format!("/ui/styles/{n}.css")), "missing {n}");
    }
});
t!(tokens_dark_professional, {
    for m in ["--bg: #04060b", "--text: #eef3ff", "--brand:", "--play:", "--title-grad:"] {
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
});
t!(header_css_gradient_logo, {
    for m in [".rf-logo-text", "var(--brand)", ".rf-logo-made", "Segoe Script", ".rf-nav-link"] {
        assert!(HEADER_CSS.contains(m), "missing {m}");
    }
});
t!(header_js_logo_and_nav, {
    for m in ["RadioFlow", "MADE BY", "Sanot", "Guide", "Top Stations", "Trending", "/favorites", "settings"] {
        assert!(HEADER.contains(m), "missing {m}");
    }
    assert!(!HEADER.contains("Sign In"));
});
t!(fixed_controls_classic_seven, {
    for m in ["Random", "Genres", "Country", "AI Chat", "Search", "Favorites", "Volume"] {
        assert!(FIXED.contains(m), "missing {m}");
    }
    assert!(!FIXED.contains("Sound Lab"));
    assert_eq!(FIXED.matches("['random'").count(), 1);
});
t!(home_route_titles_human, {
    for m in ["All Stations", "Top Stations", "Trending"] {
        assert!(HOME_ROUTE.contains(m), "missing {m}");
    }
    assert!(!HOME_ROUTE.contains("Explore radio"));
});
t!(home_view_no_search_row_no_load_button, {
    assert!(HOME_VIEW.contains("rf-page-title"));
    assert!(HOME_VIEW.contains("rf-sentinel"));
    assert!(HOME_VIEW.contains("paintChips"));
    assert!(!HOME_VIEW.contains("rf-load-more"));
    assert!(!HOME_VIEW.contains("matching stations"));
});
t!(home_endless_scroll_observer, {
    assert!(HOME.contains("IntersectionObserver"));
    assert!(HOME.contains("rootMargin: '600px 0px'"));
    assert!(HOME.contains("load(true)"));
    assert!(HOME.contains("hasMore && !loading"));
    assert!(!HOME.contains("lastBatch"));
    assert!(!HOME.contains("setTimeout"));
    assert!(!HOME.contains("search"));
});
t!(tile_classic_card_structure, {
    for m in ["rf-tile-top", "rf-tile-body", "rf-tile-actions", "rf-tile-play", "rf-fav", "rf-tile-loc", "rf-bitrate"] {
        assert!(TILE.contains(m), "missing {m}");
    }
    assert!(TILE.contains("startsWith('/')"));
    assert!(TILE.contains("rf-tile-bg"));
    assert!(TILE.contains("'Play'") || TILE.contains("'Pause'"));
    assert!(TILE.contains("icon('star'"));
});
t!(now_playing_hidden_until_station, {
    assert!(NOW.contains("root.hidden = !station"));
    for m in ["Favorite", "Record", "Equalizer", "Audio Center", "/genre/", "/country/"] {
        assert!(NOW.contains(m), "missing {m}");
    }
    assert!(!NOW.contains("Now playing:") || NOW.contains("Now playing: ${name}"));
});
t!(player_ui_classic_bar, {
    for m in ["data-player=\"prev\"", "data-player=\"toggle\"", "data-player=\"next\"", "data-player=\"mute\"", "data-player=\"center\"", "rf-viz-mini", "rf-viz-mini-canvas"] {
        assert!(PLAYER_UI.contains(m), "missing {m}");
    }
    assert!(!PLAYER_UI.contains("rf-eq-bars"));
});
t!(player_reconnect_on_pause_end_error, {
    for m in ["function onStreamFailure", "function reconnectNow", "onPause()", "onEnded()", "onError()", "stream paused", "stream ended", "failures >= 2", "failed.add(station.id)"] {
        assert!(PLAYER.contains(m), "missing {m}");
    }
});
t!(player_recovers_from_silent_stream_stall, {
    assert!(PLAYER.contains("onWaiting()"));
    assert!(PLAYER.contains("currentPhase === 'playing'"));
    assert!(PLAYER.contains("stream stalled"));
    assert!(PLAYER.contains("const seq = ++playSeq"));
    assert!(PLAYER.contains("if (seq !== playSeq) return"));
    assert!(PLAYER.contains("createWatchdog(audio"));
    assert!(PLAYER_TRANSPORT.contains("addEventListener('waiting', hooks.onWaiting)"));
    assert!(!PLAYER_TRANSPORT.contains("'stalled'"));
    assert!(PLAYER_WATCHDOG.contains("requestAnimationFrame(tick)"));
    assert!(PLAYER_WATCHDOG.contains("cancelAnimationFrame(raf)"));
    assert!(PLAYER_WATCHDOG.contains("el.currentTime !== lastTime"));
    assert!(!PLAYER_WATCHDOG.contains("setTimeout"));
    assert!(!PLAYER.contains("stalls"));
});
t!(player_offline_online_resume, {
    assert!(PLAYER.contains("addEventListener('offline'"));
    assert!(PLAYER.contains("addEventListener('online'"));
    assert!(PLAYER.contains("navigator.onLine === false"));
    assert!(PLAYER.contains("offline = false; if (wantPlaying"));
});
t!(player_auto_skip_failed, {
    assert!(PLAYER.contains("function autoSkip"));
    assert!(PLAYER.contains("pickNext(list"));
    assert!(PLAYER.contains("[...failed]"));
    assert!(PLAYER.contains("if (autoSkip()) return"));
});
t!(player_user_pause_stays_paused, {
    assert!(PLAYER.contains("if (!wantPlaying) { dispatch({ wasPlaying: false }); setPhase('paused'); return; }"));
    assert!(PLAYER.contains("function pauseFromSystem"));
    assert!(PLAYER.contains("function playFromSystem"));
});
t!(player_queue_pure, {
    assert!(PLAYER_QUEUE.contains("export function addRecent"));
    assert!(PLAYER_QUEUE.contains("export function pickNext"));
    assert!(PLAYER_QUEUE.contains("failedIds"));
});
t!(eq_opens_only_with_station, {
    assert!(EQ_PANEL.contains("Choose a station first to open the equalizer"));
    assert!(EQ_PANEL.contains("root.hidden = !(state.eq.open && Boolean(state.currentStation))"));
    assert!(EQ_PANEL.contains("dom.stationEl.textContent"));
});
t!(eq_view_plain_labels, {
    for m in ["EQUALIZER", "Preset", "Reset curve", "Exciter", "Bass boost", "Loudness maximizer", "data-eq-station"] {
        assert!(EQ_VIEW.contains(m), "missing {m}");
    }
    assert!(!EQ_VIEW.contains("SOUND LAB"));
    assert!(!EQ_VIEW.contains("limiter"));
});
t!(select_all_genres_and_countries, {
    assert!(SELECT.contains("getGenres"));
    assert!(SELECT.contains("Genres & Countries"));
    assert!(SELECT.contains("getCountries"));
    assert!(SELECT.contains("Loading…"));
    assert!(SELECT.contains("taxonomy"));
    assert!(!SELECT.contains("approvedGenres"));
    assert!(SELECT_LIST.contains("IntersectionObserver"));
    assert!(SELECT_LIST.contains("CHUNK = 120"));
    assert!(SELECT_LIST.contains("toLocaleString"));
});
t!(visualizer_eight_modes, {
    for m in ["mirror", "rings", "dots", "spiral", "particles", "cubes", "bars", "wave"] {
        assert!(VIS_EXTRA.contains(m) || VIS_DRAW.contains(m), "missing mode {m}");
    }
    assert!(VIS_DRAW.contains("VISUALIZER_MODES = ['cubes', 'bars', 'wave', ...EXTRA_MODES]"));
    assert!(VIS_EXTRA.matches("export").count() >= 2);
});
t!(visualizer_lightweight_real_fft, {
    assert!(VIS.contains("readSpectrum(bytes)"));
    assert!(!VIS.contains("Date.now"));
    assert!(!VIS.contains("Math.random"));
    assert!(VIS_DRAW.contains("drawIdle"));
    assert!(VIS_EXTRA.contains("const TAU"));
    assert!(VIS.contains("hiddenByCenter"));
});
t!(visualizer_dock_mirror_split, {
    assert!(VIS_DOCK.contains("getBoundingClientRect"));
    assert!(VIS_DOCK.contains("ratio < 0.999"));
    assert!(VIS_DOCK.contains("--rf-dock-hide"));
    assert!(VIS_DOCK.contains("drawImage(main"));
    assert!(VIS.contains("function mirrorMini"));
    assert!(VIS.contains("mctx.drawImage(canvas"));
    assert!(PLAYER_CSS.contains(".rf-mini-viz[data-show=\"true\"]"));
    assert!(PLAYER_CSS.contains("clip-path: inset(0 0 var(--rf-dock-hide, 0%) 0)"));
});
t!(audio_center_full_screen_cube, {
    assert!(CENTER_CSS.contains("position: fixed; inset: 0"));
    for m in ["rf-ac-title", "rf-ac-stage", "rf-ac-eq", "rf-ac-controls", "data-ac-canvas", "Audio Center"] {
        assert!(CENTER_VIEW.contains(m) || CENTER.contains(m) || CENTER_CSS.contains(m), "missing {m}");
    }
    assert!(CENTER.contains("state.audioCenter.open && state.currentStation"));
    assert!(CENTER.contains("event.key === 'Escape'"));
    assert!(CENTER.contains("createCenterCanvas"));
});
t!(audio_center_equalizer_block, {
    for m in ["Preset", "Exciter", "Bass boost", "Loudness maximizer", "data-ac-bands", "data-ac-preset"] {
        assert!(CENTER_EQ.contains(m), "missing {m}");
    }
    assert!(CENTER_CANVAS.contains("readSpectrum(bytes)"));
    assert!(CENTER_CANVAS.contains("drawFrame"));
    assert!(CENTER_CANVAS.contains("ResizeObserver"));
});
t!(scroll_buttons_right_side, {
    assert!(SCROLL.contains("rf-scroll-buttons"));
    assert!(SCROLL.contains("rf-scroll-btn"));
    assert!(SCROLL.contains("dblclick"));
    assert!(SCROLL.contains("Scroll up"));
    assert!(SCROLL.contains("Scroll down"));
});
t!(chat_no_vibe_words_no_brand, {
    assert_eq!(CHIPS.matches("label: '").count(), 13);
    let brand = ["ki", "lo"].concat();
    assert!(!CHAT.to_lowercase().contains(&brand));
    assert!(!CHAT.contains("Qwen"));
    assert!(!CHAT.contains("Zhipu"));
    assert!(!CHAT.contains("OPENROUTER"));
    assert!(!CHAT_PANEL.to_lowercase().contains(&brand));
    assert!(!CHAT_PANEL.contains("verified tools"));
    assert!(!CHAT_RENDER.contains("rf-msg-meta"));
    assert!(!CHAT_RENDER.contains("LOCAL TOOL ROUTER"));
    assert!(CHAT.contains("await chat("));
    assert!(CHAT_RENDER.contains("textContent"));
    assert!(!CHAT_RENDER.contains("innerHTML"));
});
t!(guide_plain_language, {
    let body = GUIDE.split("const SECTIONS = [").nth(1).unwrap_or("").split("function openGuide").next().unwrap_or("").to_lowercase();
    let brand = ["ki", "lo"].concat();
    for bad in ["fft", "requestanimationframe", "localstorage", brand.as_str(), "tool router", "deterministic"] {
        assert!(!body.contains(bad), "guide contains {bad}");
    }
    assert!(GUIDE.contains("How to use RadioFlow"));
    assert!(GUIDE.contains("outside click does not close"));
});
t!(dialogs_human_labels, {
    for m in ["Show Now Playing Notifications", "Visualizer style", "Visualizer colors", "Audio quality", "Battery saver", "Reset all browser data", "Blocks", "Particles"] {
        assert!(DIALOGS.contains(m), "missing {m}");
    }
    assert!(!DIALOGS.contains("FPS overlay"));
    assert!(!DIALOGS.contains("Economy"));
});
t!(ui_modules_no_external_imports, {
    for src in [STORAGE, STATE, API, HEADER, FIXED, HOME, HOME_VIEW, TILE, NOW, PLAYER, PLAYER_UI, EQ_VIEW, EQ_PANEL, SELECT, VIS, CENTER, CHAT] {
        assert!(!src.contains("from 'http"));
        assert!(!src.contains("from \"http"));
    }
});
t!(preset_ids_match_rust, {
    for p in radioflow::cubes::law::cube_presets::PRESETS {
        assert!(PRESETS_JS.contains(&format!("id: '{}'", p.id)), "UI missing preset {}", p.id);
    }
});
t!(car_and_phone_layout_rules, {
    assert!(CAR_CSS.contains("max-height: 700px"));
    assert!(CAR_CSS.contains("pointer: coarse"));
    assert!(CAR_CSS.contains(".rf-mini-viz"));
    assert!(BASE.contains("user-select"));
});
t!(audio_graph_still_complete, {
    for m in ["createBiquadFilter", "createWaveShaper", "createDynamicsCompressor", "createAnalyser", "highpass", "lowshelf"] {
        assert!(GRAPH.contains(m), "missing {m}");
    }
});
t!(state_has_audio_center_and_taxonomy, {
    for m in ["audioCenter: { open: false }", "taxonomy: { genres: [], countries: [] }", "visualizerMode: 'cubes'"] {
        assert!(STATE.contains(m), "missing {m}");
    }
});
const VIEW_FOLLOW: &str = include_str!("../ui/cubes/cube-view-follow.js");
t!(view_follow_autoscroll, {
    assert!(VIEW_FOLLOW.contains("scrollIntoView"));
    assert!(VIEW_FOLLOW.contains("rf:view-follow"));
    assert!(VIEW_FOLLOW.contains("rf-scroll-lock"));
    assert!(PLAYER.contains("rf:view-follow"));
    assert!(EQ_PANEL.contains("rf:view-follow"));
    assert!(BASE.contains(".rf-scroll-lock"));
});
t!(now_playing_huge_background_equalizer, {
    assert!(PLAYER_CSS.contains(".rf-visualizer { position: absolute; inset: 0; z-index: 1; width: 100%; height: 100%"));
    assert!(PLAYER_CSS.contains("min-height: clamp(290px, 40dvh, 390px)"));
    assert!(PLAYER_CSS.contains(".rf-now-content { position: relative; z-index: 3"));
    assert!(PLAYER_CSS.contains("--card-pad: clamp(14px, 2vw, 20px)"));
    assert!(PLAYER_CSS.contains("data-eq-open=\"true\""));
    assert!(AUDIO_CSS.contains("height: clamp(168px, 27dvh, 248px)"));
    assert!(AUDIO_CSS.contains("margin-inline: calc(-1 * var(--card-pad, 16px))"));
});
t!(player_ui_shows_station_artwork, {
    assert!(PLAYER_UI.contains("els.art.innerHTML = ''"));
    assert!(PLAYER_UI.contains("const img = document.createElement('img')"));
    assert!(PLAYER_UI.contains("els.art.appendChild(img)"));
});
t!(equalizer_auto_scaling_rules, {
    assert!(AUDIO_CSS.contains("grid-template-columns: repeat(10, minmax(0, 1fr))"));
    assert!(AUDIO_CSS.contains(".rf-eq-controls { display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr))"));
    assert!(CENTER_CSS.contains("clamp(68px, 11dvh, 108px)"));
    assert!(RESPONSIVE_CSS.contains(".rf-now-eq-panel .rf-eq-bands { height: clamp(142px, 24dvh, 188px)"));
    assert!(CAR_CSS.contains(".rf-now-eq-panel .rf-eq-bands { height: clamp(104px, 20dvh, 148px)"));
});
t!(separate_genres_countries_panels, {
    assert!(SELECT.contains("rf-select-panels"));
    assert!(SELECT.contains("panelDom('genre', 'Genres'"));
    assert!(SELECT.contains("panelDom('country', 'Countries'"));
    assert!(SELECT.contains("missing[p.kind]"));
    assert!(SELECT.contains("initial.input.focus()"));
    assert!(SELECT_LIST.contains("btn.dataset.kind = item.kind"));
    assert!(DIALOGS_CSS.contains(".rf-select-panels"));
    assert!(DIALOGS_CSS.contains(".rf-select-panel[data-panel=\"genre\"]"));
    assert!(DIALOGS_CSS.contains(".rf-select-panel[data-panel=\"country\"]"));
    assert!(DIALOGS_CSS.contains(".rf-modal-item span"));
});
t!(quick_toolbar_gap_above_player, {
    assert!(CONTROLS_CSS.contains("margin: 10px auto clamp(12px, 1.8dvh, 18px)"));
    assert!(RESPONSIVE_CSS.contains("margin-bottom: 10px"));
    assert!(CAR_CSS.contains("margin-bottom: 8px"));
    assert!(BASE.contains("scroll-margin-top: calc(var(--header-h) + 96px)"));
});
t!(first_load_gzip_budget, {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(mut child) = Command::new("gzip").arg("-9").arg("-c").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn() else {
        return;
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut data = String::new();
    for rel in ["index.html", "main.js"] {
        data.push_str(&std::fs::read_to_string(root.join(rel)).unwrap());
    }
    for dir in ["styles", "cubes"] {
        for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
            if e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| x == "js" || x == "css") {
                data.push_str(&std::fs::read_to_string(e.path()).unwrap());
            }
        }
    }
    child.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.stdout.len() <= 56 * 1024, "first load gzip {} exceeds 56 KiB", out.stdout.len());
});

t!(country_names_hide_leading_the, {
    assert!(FORMAT.contains("export function stripLeadingThe"));
    assert!(FORMAT.contains("replace(/^the\\s+/i"));
    assert!(FORMAT.contains("'united states of america': 'USA'"));
    assert!(FORMAT.contains("'united kingdom of great britain and northern ireland': 'UK'"));
    assert!(SELECT_LIST.contains("item.kind === 'country' ? stripLeadingThe(item.name) : item.name"));
    assert!(SELECT_LIST.contains("displayName(item)"));
});

t!(home_endless_random_popular_paging, {
    assert!(HOME_PAGER.contains("export const PAGE_SIZE = 24"));
    assert!(HOME_PAGER.contains("POPULAR_SPAN = 4000"));
    assert!(HOME_PAGER.contains("randomPopularOffset"));
    assert!(HOME_PAGER.contains("next_offset"));
    assert!(HOME_PAGER.contains("has_more !== false"));
    assert!(HOME.contains("randomPopularOffset()"));
    assert!(HOME.contains("nextOffset = meta.nextOffset"));
    assert!(HOME.contains("if (hasMore) watchSentinel()"));
    assert!(HOME.contains("mergeStations(items, batch)"));
    assert!(HOME.contains("state.stationsCache.items"));
    assert!(!HOME.contains("fetched.has"));
});
