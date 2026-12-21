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
