# 📖 RadioFlow v2 — Devlog (living book)

## Contents
1. [What this is](#1-what-this-is)
2. [Why it exists](#2-why-it-exists)
3. [How it is built](#3-how-it-is-built)
4. [Connection handling: old project vs v2](#4-connection-handling-old-project-vs-v2)
5. [How to use it](#5-how-to-use-it)
6. [How to verify it](#6-how-to-verify-it)
7. [How to change it](#7-how-to-change-it)
8. [Pitfalls and traps](#8-pitfalls-and-traps)
9. [History](#9-history)

## 1. What this is
RadioFlow v2 is a clean rewrite of the live RadioFlow site. It keeps the familiar
menu, gradient RadioFlow logo with "made by Sanot", seven-tool bar, centered
"All Stations" layout, artwork-backed station cards and endless scroll. It adds a
unified Now Playing + Equalizer cube, a full-screen Audio Center, eight color-music
styles, a mirror visualizer dock, complete browser persistence, all genres and
countries from Radio Browser, signed image streaming, resilient playback recovery
and a lightweight YouTube enhancer extension.

## 2. Why it exists
The old React app shipped ~186 KB gzip of JS+CSS, exposed provider keys in the
browser, used an open TLS-disabled proxy whose stream closed at 302.96 s on
Vercel, drew a CSS-only equalizer/synthetic visualizer, and forgot state on reload.
v2 removes those blockers while keeping the user-facing layout and small UX
nuances (see `docs/audit/NUANCES.md`).

## 3. How it is built
- **Layout and UI** — one dark theme, classic structure: sticky header (logo,
  Guide, copyright pill, Top Stations, Trending, Favorites star, Settings), seven
  cube tools (Random, Genres, Country, AI Chat, Search, Favorites, Volume),
  centered page title with gradient underline, 4/3/2/1-column station grid for
  desktop/car/tablet/phone, cards with station artwork as background, top genre
  badge, top-right star, artwork tile with hover play overlay, compact country and
  bitrate chips, Play pill, right-side scroll buttons, endless scroll via
  `IntersectionObserver`.
- **Images** — station artwork is signed by the server and served same-origin via
  `/img/{token}`: HTTPS-safe on Vercel, SSRF/redirect protected, image-only and
  capped at 2 MB. Station cards and the Now Playing cube use it as artwork and as a
  dimmed full-bleed background.
- **Now Playing + Equalizer cube** — a single block containing station artwork
  background, gradient station title, compact genre/country/bitrate badges, top
  actions (Favorite, Equalizer, Audio Center), a centered Record & Download row
  below, real FFT visualizer, and the inline 10-band equalizer (preset, custom
  curve, Exciter, Bass boost, Loudness maximizer) with the station name shown in
  the panel. Equalizer opens only while a station is active.
- **Audio engine** — native Web Audio graph: preamp → 10 biquads → high-pass and
  soft `WaveShaper` exciter → `DynamicsCompressor` maximizer → bass shelf → master
  gain → `AnalyserNode` → destination. No per-sample JS; parameters change on
  events only.
- **Color music and mirror dock** — 8 modes (Blocks, Bars, Wave, Mirror, Rings,
  Dots, Spiral, Particles), 3 palettes, peak markers, log-spaced bands, adaptive
  frame loop, reduced-motion support. The main visualizer draws into the Now
  Playing cube; copies are mirrored into a small canvas in the player bar. When
  the top cube is fully visible the dock is hidden. As it scrolls away, a scroll
  observer computes its visible ratio: the top shows the visible fraction and the
  dock reveals the hidden fraction from the top via CSS clipping. At half scroll
  the equalizer is literally split between both cubes (measured 49.7% hidden in
  the CDP audit).
- **Audio Center** — full-viewport cube with station title, badges, large real
  visualizer canvas, transport controls, favorite, recording, and an integrated
  equalizer (preset, 10 bands, enhancer toggles). Escape and Close exit; state is
  persisted. The main visualizer pauses while Audio Center is open to save CPU.
- **Genres and countries** — `/api/genres` and `/api/countries` proxy Radio
  Browser's complete tag list (12,000+ tags) and all countries. The UI caches them
  in browser state, shows instant search and loads 120-item chunks via an
  `IntersectionObserver` sentinel. Tags are lowercased for matching, so labels
  like "Drum'n'Bass" resolve to real stations; a valid empty response displays
  "No stations found" instead of falsely repeating fallback stations.
- **Playback resilience** — see the connection table below. Reconnect is
  immediate and event-driven (no timers), with offline pause, online resume,
  two reconnects then automatic skip to the next unfailed station, and the Retry
  button when the queue is exhausted.
- **Persistence** — `cube-state.js` merges a deep patch, writes synchronously to
  `localStorage` key `radioflow.v2.state`, and emits to subscribers. Scroll
  positions go to `radioflow.v2.scroll`. Reload restores station, queue, volume,
  playback intent, favorites, recent, chat/draft, equalizer, enhancer, visualizer
  style/palette, taxonomy cache, recordings metadata, settings, Audio Center and
  route; playback resumes on the first user gesture.
- **AI assistant** — optional server-side OpenAI-compatible gateway configured
  only through `RF_AI_BASE_URL`, `RF_AI_MODEL`, `RF_AI_API_KEY`. Candidate stations
  come from the Catalogue port; model output is validated against real station
  ids, known presets and allowlisted paths. Without configuration or on failure, a
  deterministic local router handles search, play, EQ and navigation. Keys never
  reach the browser.
- **YouTube extension** — `extension/youtube/` MV3 adapter using native Web Audio
  nodes, local toggle persistence and YouTube SPA events; no network, no tracking.
- **Deployment** — public production is `https://radioflow-v2.vercel.app` on the
  native Vercel Rust runtime Beta: Vercel builds the standalone `radioflow-relay`
  binary from source with `@vercel/rust` (Fluid compute, region `fra1`) and proxies
  every path to it; `RF_TOKEN_SECRET`, `RF_MAX_STREAMS=64` and `RUST_LOG=info` live
  in encrypted Vercel project env. The same release binary also runs on a private VPS
  (host unpublished) as `radioflow-v2.service` with `radioflow` user, 64 stream
  slots, 256 MB memory cap and 50% CPU quota. `Dockerfile.vercel` remains a fallback.

## 4. Connection handling: old project vs v2

Old project source: `sanot-tech/RadioFlow` `src/context/RadioPlayerContext.tsx`.
v2 source: `ui/cubes/cube-player.js`, `cube-player-queue.js`, `cube-player-transport.js`.

| Situation | Old React player | RadioFlow v2 |
|---|---|---|
| Normal play | `play`/`playing` set flags | `playing` resets failures, persists `wasPlaying`, phase Playing |
| Loading | `loadstart`/`waiting`/`stalled`/`suspend` set loading; 25-second timer pauses and marks station failed, then skips after 900 ms | normal `waiting`/`stalled` buffering keeps the Playing phase; only unexpected pause, `ended` or `error` triggers reconnect; no timers |
| Stream error | `error` marks station failed, waits 900 ms, then plays next unfailed station | Immediate reconnect on same station; after 2 failed reconnects adds station to session failed set and auto-skips to next unfailed station |
| Stream ends cleanly (`ended`) | Clears loading, sets not playing — **no reconnect** | Reconnects immediately (test tone end verified in CDP); after failures auto-skips |
| Unexpected `pause` (browser/network, user did not press pause) | Sets not playing — **no reconnect** | Treated as stream failure and reconnected immediately (verified by CDP `pauseRecovered`) |
| User presses Pause | Pause stays paused | `wantPlaying=false`; stays paused; no reconnect |
| User presses Play after pause/error | Resumes same station or reloads | Resumes; clears failed set on manual retry; gesture resume after reload |
| Offline / back online | No special handling | `offline` holds in Connecting without burning attempts; `online` resets failures and reconnects if playback was wanted |
| All stations fail | Error "All stations in this list have been tried"; random shuffle event | Error with Try again; manual Retry clears failed set; queue picker skips failed stations |
| Stream proxy fallback | Retries original URL if proxy `play()` rejected | Signed same-origin relay always; errors follow the reconnect/auto-skip path |
| Reload | No persisted station/queue | Station, queue, volume and intent restored; playback arms on first gesture |

## 5. How to use it
```bash
RF_HOST=127.0.0.1 RF_PORT=8787 cargo run --release --bin radioflow-relay
# open http://127.0.0.1:8787
```
- Browse home cards; scroll down to load more automatically. Use the right-side
  two cube buttons (single click page, double click top/bottom).
- Press Genres or Country for two separate searchable panels (Genres / Countries) with complete Radio Browser lists; each panel has its own search and count. Country labels hide a leading article: "The Netherlands" shows as "Netherlands", "The United States Of America" as "USA", "The United Kingdom…" as "UK".
- Press Play on a card or Pause on the active card. The bottom bar controls
  playback, volume, mute and Audio Center.
- When a station is active, the Now Playing cube appears with Favorite, Equalizer,
  Audio Center and a centered Record & Download button. Equalizer expands inside
  the same cube and shows the station name.
- Click the visualizer to cycle its eight styles; Settings also selects style,
  colors and quality. Scroll down to see the mirrored dock appear in the player
  bar; scroll back to hide it.
- Press Audio Center on the Now Playing cube or the expand icon in the player bar
  for the full-screen station + visualizer + equalizer view.
- AI assistant: toolbar AI Chat or floating button; ask in plain words. History
  and draft persist.
- YouTube: load `extension/youtube` unpacked from `chrome://extensions`, open
  YouTube, play a video, click the bottom-left RF button.

## 6. How to verify it
```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline --all-targets        # 497 tests
cargo build --offline --features cdp --bin rf-cdp
./target/debug/rf-cdp --url http://127.0.0.1:8787 --out artifacts/screenshots
```
Expected: 497 Rust tests pass; CDP prints `TOTAL checks=692 failed=0` for desktop,
tablet, mobile and car (local relay); screenshots and `report.json` update; guards verify
passports, ≤100 lines, no timers and embedded files. See `aura.md`.

## 7. How to change it
1. Find the cube in `registry.md` or `grep -rn "🧊 CUBE:" src ui extension`.
2. Keep one cube = one file, ≤100 lines, passport accurate; split rather than grow.
3. Never introduce `sleep`/`timeout`/`setTimeout`/`setInterval`/polling; use events,
   channels, `AbortController`, rAF frame events or `try_acquire`.
4. New persisted field: add to `DEFAULTS` in `cube-state.js`; saving is automatic.
5. UI change: update `tests/test-ui-contract.rs`, rebuild relay, rerun `rf-cdp`,
   inspect screenshots/report, update `aura.md`, `registry.md`, `devlog.md`.
6. New Radio Browser data shape: extend law/gate/parse cubes and add tests.
7. Commit in English Conventional Commits; branch + PR for changes.

## 8. Pitfalls and traps
- Do not trust model-proposed actions: validate ids, presets and paths in law cube.
- Do not add client-side provider keys; AI config is server environment only.
- Do not bypass SSRF/redirect/content-type/size guards on relay or image proxy.
- Do not return fallback stations for a valid empty search result; keep fallback
  only for total mirror failure.
- Do not lowercase only in the UI: tag matching is normalized in the query law.
- Do not add fake visualizer fallback or per-frame allocations.
- Do not add JS timers; playback recovery is event-driven. A user Pause must stay
  paused, while unexpected Pause/ended/error reconnect. After `playing`, a
  `waiting` event reconnects the same station; ignore `stalled` (Firefox fires it
  during healthy buffering) and ignore startup buffering (phase `loading`). The
  rAF progress watchdog reconnects when currentTime freezes with no event.
- Do not grow files past 100 lines; guards fail. Do not move the equalizer out of
  the Now Playing cube or let it open without a station.
- Vercel Hobby functions (native Rust runtime included) have a 300 s invocation
  limit; stream end is handled by automatic reconnect. For zero-gap unlimited
  streaming, run the relay on a persistent host. Keep live audio out of gzip and
  re-validate every redirect hop for SSRF.
- `rf-cdp` uses fresh browser profiles per device; check `report.json` for actual
  measurements rather than relying on screenshots alone.

## 9. History
- 2026-12-21 — bootstrap and audit baseline; v0.2.0 cube relay/UI with audio
  enhancer, real visualizer, assistant, persistence, YouTube extension, Vercel
  Container deployment and native CDP audit.
- 2026-12-21 — v0.3.0: restored classic RadioFlow layout and logo, unified Now
  Playing + Equalizer cube, full-screen Audio Center, 5 extra visualizer modes,
  mirror dock split transition, endless scroll, right-side scroll buttons,
  artwork-backed stylized cards and player backdrop, Record & Download row, all
  Radio Browser genres/countries, signed image proxy, genre normalization/empty
  results fix, event-driven reconnect on pause/end/error + offline/online
  resume + auto-skip, car/phone/tablet layouts, 692 CDP checks.
- **Streaming reliability fix** — the global gzip middleware was compressing
  `audio/mpeg` streams, which buffered frames and produced microgaps; audio/image/
  tone routes now bypass compression. Relay follows up to 5 SSRF-checked redirects.
  HLS/playlist catalogue entries are filtered out. Vercel production was moved to
  the native Rust runtime Beta (standalone server, Fluid compute, `fra1`).
- 2026-12-24 — silent freeze fix: after ~2 minutes a live stream can be cut
  without `error`/`ended`. Chrome emits `waiting`/`stalled` at the cutoff;
  Firefox emits `stalled` even during healthy buffering and emits nothing at
  freeze. Player now reconnects on `waiting` while playing (ignoring `stalled`
  and startup buffering) and runs an rAF progress watchdog
  (`cube-player-watchdog.js`) that reconnects when `currentTime` stops advancing
  (Firefox caught after ~2.5 s of frozen time). play() AbortError is guarded by a
  sequence token. Verified with local stalling-server probes in Chrome and
  Firefox (repeated automatic recoveries, no false reconnect every 4 s in
  Firefox), a desktop CDP `stallRecovered=true` check, and a live Vercel probe
  where a stream cut at ~76 s resumed automatically.
