# 🧩 Nuance Registry (old → v2)

Every old behavior found during the line-by-line pass gets a row. Status values:
`keep` (same behavior, tested), `improve` (same intent, event-driven/darker/light),
`drop` (explicit decision).

| ID | Old location | Behavior | Decision | New cube | Test |
|---|---|---|---|---|---|
| N001 | `src/globals.css:5-19` | Global `user-select: none`; inputs/textareas re-enable selection | keep | `ui/styles/cube-base.css` | CDP user-select check |
| N002 | `src/App.tsx` | Ctrl+Shift+F toggles FPS/min-FPS overlay | keep | `ui/cubes/cube-fps.js` | CDP keyboard check |
| N003 | `src/App.tsx` | Routes `/`, `/country/:name`, `/genre/:name`, `/favorites`, `/genre/top-vote`, `/genre/trending`, 404; audio persists across routes | keep | `ui/cubes/cube-router.js` | CDP route checks |
| N004 | `src/services/recentStationsService.ts` | `radioflow_recent_stations`, max 8 | keep | `ui/cubes/cube-storage.js` + state | unit/storage |
| N005 | `src/components/LLMChatPanel.tsx:292` | `radioflow_chat_messages` history | improve | `ui/cubes/cube-chat.js` | CDP chat persistence |
| N006 | `src/lib/stationFormatter.tsx` | `cleanStationName`, title-case, font-size tiers by length | keep | `ui/cubes/cube-format.js` | unit tests |
| N007 | `src/lib/utils.ts:19` | `isGlowStation(name)` neon glow special case | improve | `ui/cubes/cube-station-tile.js` | CDP visual class |
| N008 | `src/lib/stationFormatter.tsx` | `GENERIC_IMAGE_URL` picsum fallback | improve | local gradient placeholder | no-external-requests check |
| N009 | `src/components/RadioHeader.tsx` | `radioflow:scroll-to-player` event + smooth scroll | keep | `ui/cubes/cube-events.js` | CDP click check |
| N010 | `src/components/SearchOverlay.tsx` | Focus on open, Esc/arrows/Enter, top 10, empty message | improve | `ui/cubes/cube-search-overlay.js` | CDP keyboard check |
| N011 | `src/components/VolumeControlCircle.tsx` | Circular vertical drag + preventDefault | keep | `ui/cubes/cube-volume.js` | pointer events test |
| N012 | `src/components/FixedControls.tsx` | Tap vs scroll touch detection; ring-worm | keep | `ui/cubes/cube-fixed-controls.js` | CDP pointer check |
| N013 | `src/components/ProjectGuide.tsx` | Guide modal, outside click blocked, sections | keep | `ui/cubes/cube-guide.js` | CDP modal check |
| N014 | `src/components/NowPlayingNotification.tsx` | 5 s auto dismiss | improve | CSS animation + `animationend` | CDP notification check |
| N015 | `src/index.css`, `globals.css` | Heavy blur/backdrop-filter/infinite animations | improve | darker, economy tier | perf/visual checks |
| N016 | `src/context/RadioPlayerContext.tsx` | Multiple timers, 25 s auto-skip, failure ban | improve | `ui/cubes/cube-player.js` | event-driven tests |
| N017 | `src/components/NowPlayingCard.tsx` | Record & Download WebM, favorite star, genre/country badges | keep | `ui/cubes/cube-player-ui.js` | CDP check |
| N018 | `src/components/LLMChatPanel.tsx` | 13 quick topic chips, station cards, robot minimize/close | keep | `ui/cubes/cube-chat.js` | CDP check |
| N019 | `src/hooks/useFpsMonitor.ts` | FPS count over 1 s window, min FPS | keep | `ui/cubes/cube-fps.js` | rAF logic |
| N020 | `src/components/NowPlayingCard.tsx` | AI description typing panel | drop | — | feature parity |
| N021 | `src/services/aiDescriptionService.ts` | OpenRouter key in client | drop | server-only AI chat | security check |
| N022 | `src/services/recognizeService.ts` | Shazam recognition client call | drop | — | feature parity |
| N023 | `src/context/AuthContext.tsx` | Supabase/Google auth and cloud favorites | drop | local favorites | feature parity |
| N024 | `src/services/newsService.ts` | Client news feed for trends | improve | catalogue top/trending + AI chat | feature parity |
| N025 | `capacitor.config.ts`, `android/`, `ios/` | Native wrappers | drop | PWA only | feature parity |
| N026 | `src/App.tsx` | Player audio persists across route change | keep | `ui/cubes/cube-player.js` | CDP route check |
| N027 | `src/components/LLMChatPanel.tsx` | Saved recordings/tracks cache | keep local | `ui/cubes/cube-recorder.js` | CDP check |
| N028 | `src/pages/RadioFlow.tsx` | Random station button, filters, search scope | keep | `ui/cubes/cube-home.js` | CDP check |
| N029 | `src/components/SettingsDialog.tsx` | Notifications switch | keep | `ui/cubes/cube-dialogs.js` | storage check |
| N030 | `src/components/NowPlayingBackgroundEffect.tsx` | Blurred animated blobs behind now playing | improve | CSS light layers | visual check |

## Implementation notes (2026-12-21)
- N001 verified by CDP `global text selection disabled` + `input selection enabled`.
- N002 Ctrl+Shift+F toggles persisted `settings.showFps`; rAF frame counter, no timers.
- N004/N005/N029 persistence verified by desktop reload: station, volume 0.55, EQ open,
  2 chat messages restored; extra `radioflow.v2.state` key; `radioflow.v2.scroll` for scroll.
- N010 search overlay focus uses `queueMicrotask` (no 100 ms timer), arrows/Enter/Esc tested.
- N014 notifications dismiss via `rf-toast-out` CSS animation + `animationend`.
- N017 Record & Download uses `audio.captureStream()` + `MediaRecorder` WebM, metadata persisted.
- N027 saved recording metadata list shown in Settings; files download locally.
- N031 New: full state tree saved synchronously on every `dispatch`.
- N032 New: 10-band EQ + 16 presets + custom curve persisted (`eq.preset/gains/customGains/open`).
- N033 New: exciter/Bass/Maximizer toggles + amounts persisted (`enhancer.*`).
- N034 New: visualizer mode/palette/quality persisted; click canvas cycles modes.
- N035 New: AI chat quick chips, draft, history, source and safe station cards persisted.
- N036 New: YouTube enhancer extension (MV3) with local toggle persistence.

## v0.3.0 request audit additions (2026-12-21)

| ID | Request / old reference | Decision | New cube | Test |
|---|---|---|---|---|
| N037 | Use the live Vercel project's structure and menu | keep classic header/toolbar/title/grid layout | `cube-header.js`, `cube-fixed-controls.js`, `cube-home-view.js` | CDP structure checks |
| N038 | Gradient RadioFlow logo, "MADE BY Sanot", copyright pill | restored stylized identity | `cube-header.js`, `cube-header.css` | CDP logo checks |
| N039 | Equalizer block and station are one UI cube | inline equalizer inside Now Playing, station name inside panel, opens only with station | `index.html`, `cube-now-playing.js`, `cube-eq-panel.js` | CDP eqOpen/eqStation |
| N040 | Remove hero and promotional/developer copy | hero and promo removed; plain labels in UI | UI cubes | UI contract |
| N041 | Infinite scroll without pressing Load More | `IntersectionObserver` sentinel loading more batches | `cube-home.js`, `cube-home-view.js` | CDP infiniteScrollLoaded |
| N042 | Right-side up/down buttons from mockup | cube buttons, click page, double-click ends | `cube-scroll-buttons.js` | CDP buttons |
| N043 | 5 extra animation presets | Mirror, Rings, Dots, Spiral, Particles (8 total) | `cube-visualizer-extra.js`, `cube-visualizer-draw.js` | CDP 8-mode cycle |
| N044 | Audio Center full-screen mode | station, visualizer, transport, favorite, record, integrated EQ | `cube-audio-center*.js`, `cube-center-canvas.js` | CDP desktop/mobile/car, reload |
| N045 | Works on phones and car head units | 1/2/3/4 column grids, 7-column compact bar, short-height car layout, touch targets | `cube-responsive.css`, `cube-car.css` | CDP mobile + car |
| N046 | Station cards with background image, stylized buttons | artwork background + dark shade, top genre/star, hover overlay, compact country/bitrate, Play pill | `cube-station-tile.js`, `cube-tiles.css` | CDP cards + images |
| N047 | Main player with background image, compact badges, Record & Download lower | artwork backdrop, gradient title, compact chips, action row, centered Record & Download | `index.html`, `cube-now-playing.js`, `cube-player.css` | CDP + screenshots |
| N048 | Mirror equalizer trick when top scrolls away | dock in player bar, split clip based on visible ratio (49.7% measured), hidden at top | `cube-visualizer-dock.js`, `cube-visualizer.js` | CDP dock/split/hidden checks |
| N049 | All genres from Radio Browser | `/api/genres` returns all tags, browser cache, chunked search | taxonomy law/gate/pump, `cube-select-list.js`, `cube-select-dialogs.js` | tablet CDP + API tests |
| N050 | Genre sometimes shows same radios | tag lowercase normalization; empty valid result returns empty instead of fallback; genre parsed lowercase | `cube-query.rs`, `cube-radio-browser*.rs` | API manual + unit tests |
| N051 | Station images not visible | signed same-origin HTTPS image proxy with SSRF/redirect/size/content checks | `cube-image-proxy.rs`, `cube-station-view.rs` | CDP images loaded |
| N052 | Radio stops with pause and no reconnect | old project audited; immediate event-driven reconnect on unexpected pause/end/stall/error + auto-skip + offline/online resume | `cube-player.js`, `cube-player-queue.js` | CDP pauseRecovered/toneReconnected |
| N053 | Deploy to a fast public host so listening does not lag | Vercel production on native Rust runtime Beta (`fra1`) — remote CDP 692/692; same release binary kept on private VPS fallback | deployment config | `artifacts/vercel-screenshots/report.json` |
| N056 | Country labels such as "The Netherlands" look awkward | UI display strips a leading "The" (`Netherlands`, `United States Of America`, `UK`), while navigation/search keep the actual Radio Browser country value | `cube-format.js`, `cube-select-list.js` | tablet CDP + UI contract |
| N057 | Radio froze forever after a stream dropped; only reload resumed it | Chrome fires only `waiting`/`stalled` at a silent cutoff; Firefox fires `stalled` even during healthy buffering and nothing at freeze. Player reconnects on `waiting` while playing, ignores `stalled`, and runs an rAF progress watchdog (`cube-player-watchdog.js`) that reconnects when `currentTime` stops advancing; play() AbortError guarded by sequence token | `cube-player.js`, `cube-player-transport.js`, `cube-player-watchdog.js` | desktop CDP stallRecovered + Chrome/Firefox stalling-server probes + live Vercel probe |
| N055 | Live audio had constant microgaps | compression excluded from audio/image/tone; relay follows SSRF-checked redirects; HLS/playlist stations filtered; buffering never triggers reconnect | `cube-http.rs`, `cube-relay-open.rs`, `cube-player.js`, `cube-stream-url.rs` | unit tests + live stream probes |
| N054 | Keep GitHub active and open project professionally | English professional compact README, screenshots refreshed, public repo, verified commit email | docs | manual/GitHub |
