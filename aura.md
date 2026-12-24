# 🛡️ Aura Matrix — 2026-12-21 · v0.3.0

Evidence: `cargo test --offline --all-targets` (497 tests, 19 binaries), `rf-cdp` local report
(`artifacts/screenshots/report.json`, 692 checks / 0 failed, 4 devices), file guards and remote CDP audit.

## Summary

| Area | Evidence | Runs | Date | Status |
|---|---|---|---|---|
| Rust laws | station/stream-url/query/SSRF/token/presets/intent/chat-validation/audio-format/taxonomy: property-style matrices | 3+ | 2026-12-21 | ✅ |
| Rust gates | radio-browser adapter + fetch/parse, taxonomy parse, HMAC token, station view, AI gateway adapter + parser | 3+ | 2026-12-21 | ✅ |
| Rust pumps | http router, health, stations/chat/taxonomy APIs, stream relay, image proxy, static manifest/UI, tone | 3+ | 2026-12-21 | ✅ |
| Root composition | AppState wiring, health counters, API and CDP integration | 3+ | 2026-12-21 | ✅ |
| UI core cubes | storage, state, events, format, api, router, fps, notifications, icons, categories | 3+ | 2026-12-21 | ✅ |
| UI classic layout | header logo + made-by Sanot, 7-tool bar, centered All Stations with random popular start and cursor-based endless scroll (24+ tiles per page, no duplicates), station cards with artwork background and compact actions, recent strip, scroll buttons | CDP desktop/tablet/mobile/car | 3+ | 2026-12-21 | ✅ |
| Unified audio cube | Now Playing + Equalizer in one block, station-only open, station name inside panel, full-bleed 10-column equalizer across the card width, artwork/visualizer backdrop, Record & Download lower row | CDP + UI contract + screenshots | 3+ | 2026-12-21 | ✅ |
| Audio engine | native Web Audio: 10-band EQ, 16 presets, exciter, bass, maximizer; real FFT visualizer | CDP real tone playback | 3+ | 2026-12-21 | ✅ |
| Visualizer | 8 styles (Blocks/Bars/Wave/Mirror/Rings/Dots/Spiral/Particles), 3 palettes, peaks, adaptive rAF | CDP mode cycle (8 modes) + contract tests | 3+ | 2026-12-21 | ✅ |
| Mirror dock | top visualizer off-screen docks in player bar; split at half scroll (measured 49.7% hidden), hidden at top | CDP scroll checks | 3+ | 2026-12-21 | ✅ |
| Audio Center | full-viewport station title, visualizer, transport, favorite, record, integrated equalizer; Escape/close; persisted | CDP desktop/mobile/car + reload | 3+ | 2026-12-21 | ✅ |
| Playback resilience | unexpected pause, stream end, error and silent post-start stall reconnect; rAF progress watchdog catches freezes without events (Firefox), `waiting` catches Chrome stalls, healthy `stalled` buffering ignored; startup buffering ignored; offline pause + online resume; 2 attempts then auto-skip failed stations | CDP stall/pause/end recovery + Chrome/Firefox stalling-stream probes + contract tests | 3+ | 2026-12-21 | ✅ |
| Genres & countries | two separate side-by-side panels (Genres and Countries) in one modal, each with its own search, count, list from all Radio Browser tags (12,000+) and countries cached in browser; display names hide a leading "The" (United States Of America, Netherlands, UK); lowercase tag normalization; empty result instead of false fallback | tablet CDP dialog + API tests | 3+ | 2026-12-21 | ✅ |
| Images | signed same-origin HTTPS `/img/{token}` proxy, SSRF/redirect guard, 2 MB cap, cache header; station card, bottom player and Now Playing artwork | CDP images loaded (11 on desktop) | 3+ | 2026-12-21 | ✅ |
| Persistence | station, queue, recent, favorites, chat/draft, EQ, enhancer, visualizer, taxonomy, recordings, settings, Audio Center, route, scroll | CDP reload checks | 3+ | 2026-12-21 | ✅ |
| YouTube adapter (`extension/youtube/`) | MV3 manifest, native enhancer graph, local toggle persistence, SPA events, no timers; 17 contract tests | 3+ | 2026-12-21 | ✅ |
| Guards | 300+ file invariants: passports/dates/purpose (any ISO date on the 📅 line), ≤100 lines, no timers, no panics/unsafe, embedded UI exists | 3+ | 2026-12-21 | ✅ |
| Stream delivery | relay follows up to 5 SSRF-checked redirects; gzip excluded from audio/image/tone so live frames are never buffered; HLS/playlist entries filtered out of stations | unit tests + live stream probes + CDP | 3+ | 2026-12-21 | ✅ |
| Deployment | Vercel production on native Rust runtime Beta (`@vercel/rust`, Fluid compute, `fra1`, encrypted env) — remote CDP 692/692 passed; same binary on private VPS fallback (`radioflow-v2.service`) | remote | 2026-12-21 | ✅ |

## Totals (measured)

- Rust tests: **497 passed** across 19 test binaries.
- Native CDP checks: **692 / 692 passed, 0 failed**:
  - desktop 1440×900: 184 checks
  - tablet 820×1180: 173 checks
  - mobile 390×844: 168 checks
  - car 1024×600: 167 checks
- File guards: **300+** invariants, 0 failures.
- Production timer calls: **0**; production panics/unsafe markers: **0**.
- Complete UI weight: **50,470 B gzip** (~49.3 KiB); old live React UI ~186,400 B gzip (~3.7× heavier).
- Recovery evidence: `stallRecovered=true`, `pauseRecovered=true`, `toneReconnected=true`, `infiniteScrollLoaded=true`, `miniDockVisible=true`, `mirrorSplitOk=true` (49.7% hidden), `modeCycleOk=true`, Audio Center opens/persists, 8 visualizer modes.
- Images: station artwork loaded via `/img/` proxy on every device.
