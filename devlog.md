# 📖 RadioFlow v2 — Devlog (living book)

## Contents
1. [What this is](#1-what-this-is)
2. [Why it exists](#2-why-it-exists)
3. [How it is built](#3-how-it-is-built)
4. [How to use it](#4-how-to-use-it)
5. [How to verify it](#5-how-to-verify-it)
6. [How to change it](#6-how-to-change-it)
7. [Pitfalls and traps](#7-pitfalls-and-traps)
8. [History](#8-history)

## 1. What this is
RadioFlow v2 is a clean rewrite of the live RadioFlow site. It keeps the familiar
menu and features, swaps React for a vanilla-JS cube interface, adds a real Web
Audio equalizer/exciter/color-music visualizer, upgrades AI chat with a server-side
free Kilo model and station tools, adds a tiny YouTube enhancer extension, and
persists everything the user changes in their browser.

## 2. Why it exists
The old React app shipped ~186 KB gzip of JS+CSS, exposed provider keys in the
browser, used an open TLS-disabled proxy whose stream died at 302.96 s on Vercel,
drew a fake CSS equalizer/synthetic visualizer, and forgot user state on reload.
This rewrite removes those blockers while preserving small UX nuances from the old
site (see `docs/audit/NUANCES.md`).

## 3. How it is built
- **Cubes:** Law (pure rules) → Gate (boundaries) → Pump (transport) → Root, plus
  Face cubes in `ui/cubes`. Neighbours talk only through ports or DOM events.
- **Relay:** `radioflow-relay` serves embedded UI, catalogue API, chat API, health,
  test tone, and `/s/<hmac-token>` audio streaming. The relay client disables
  redirects; SSRF guard blocks private/loopback/metadata targets; stream slots are
  admitted atomically and released on drop. No internal HTTP calls: catalogue cache
  is an in-process `HashMap`.
- **UI persistence:** `cube-state.js` dispatches deep patches, writes the whole
  state synchronously to `localStorage` key `radioflow.v2.state` on every event;
  scroll positions live in `radioflow.v2.scroll`; legacy chat messages migrate from
  `radioflow_chat_messages`. Reload restores station, queue, volume, EQ, enhancer,
  chat, favorites, recent, filters, settings and panel state; playback resumes on
  the first user gesture.
- **Audio:** native Web Audio graph: preamp → 10 biquads → high-pass/`WaveShaper`
  exciter wet+dry → `DynamicsCompressor` maximizer → bass shelf → master gain →
  `AnalyserNode` → destination. No per-sample JS; params update on events only.
- **Color music:** `AnalyserNode` FFT 1024 → log band map (40 bars) → smoothing and
  peak decay → Canvas cube grid / bars / wave, three palettes. rAF runs only while
  playing and visible; reduced motion draws every third frame; no synthetic data.
- **AI chat:** server-side Kilo Gateway (OpenAI-compatible, free models from
  OpenCode setup) with candidate stations from the Catalogue port; model output is
  strict JSON parsed and validated against real station ids, known presets and
  allowlisted paths. Without a key/error, deterministic intent routing answers.
- **YouTube extension:** `extension/youtube` MV3 content script with a floating
  RF toggle, `chrome.storage.local` persistence, SPA navigation events, and the same
  native exciter/maximizer/EQ idea; no timers, no tracking, no network.

## 4. How to use it
```bash
# run relay + UI
RF_HOST=127.0.0.1 RF_PORT=8787 cargo run --release --bin radioflow-relay
# open http://127.0.0.1:8787
```
- Use header/toolbar for Genres, Countries, Top Vote, Trending, Favorites, Search,
  Sound Lab, Volume, AI Chat, Guide, Settings.
- Click a station cube to play; star it to favorite; use the bottom bar for
  prev/play/next/record/EQ/volume; click the hero visualizer to cycle modes.
- Sound Lab: pick a preset or drag 10 bands, toggle Exciter / Bass boost /
  Maximizer and their amounts. Everything saves instantly.
- AI chat: click the floating ✦ robot or toolbar AI Chat; try `play jazz`,
  `bass boost`, `open favorites`, or one of 13 topic chips.
- YouTube: load `extension/youtube` unpacked at `chrome://extensions`, open
  YouTube, press play, click the bottom-left **RF +** button.

## 5. How to verify it
```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline --all-targets        # 415 tests
cargo build --offline --features cdp --bin rf-cdp
./target/debug/rf-cdp --url http://127.0.0.1:8787 --out artifacts/screenshots
```
Expected: 415 Rust tests pass; CDP prints `TOTAL checks=489 failed=0` and writes
desktop/tablet/mobile screenshots plus `report.json`. Guard test verifies passports,
≤100 lines, no timers, no panics/unsafe and embedded UI files. See `aura.md`.

## 6. How to change it
1. Search `registry.md` or `grep -rn "🧊 CUBE:" src ui extension`.
2. Keep one cube per file, passport accurate, ≤100 lines; split instead of growing.
3. Never add `sleep`/`timeout`/`setTimeout`/`setInterval`/polling. Use events,
   channels, `AbortController`, rAF frame waits, or `try_acquire`.
4. New persisted field: add to `DEFAULTS` in `cube-state.js`; it saves automatically.
5. Change a UI cube: update `tests/test-ui-contract.rs`, rebuild relay, rerun
   `rf-cdp`, inspect screenshots and `report.json`, update `aura.md`/`registry.md`.
6. Commit in English, Conventional Commits, one cube per commit, branch + PR.

## 7. Pitfalls and traps
- **Do not trust model actions:** always validate station ids/presets/paths through
  `cube-chat-action-validate.rs`.
- **Do not add client-side keys:** chat provider key is server env only.
- **Do not bypass SSRF guard:** relay must reject loopback/private/metadata and
  redirects; tests cover this.
- **Do not add fake visualizer fallback:** if analyser is missing show idle grid.
- **Do not add JS timers:** tests fail; old project timers were a root bug.
- **Do not grow files past 100 lines:** guards fail; split into sibling cubes.
- **Vercel serverless streaming:** old stream died at 302.96 s with HTTP 200; use a
  runtime that supports long-lived streams or a persistent relay host.
- **Screenshots:** `rf-cdp` uses fresh Chrome profiles per device, so persistence
  checks are isolated; screenshots auto-update in `artifacts/screenshots/`.

## 8. History
- 2026-12-21 — bootstrap workspace + audit baseline; implemented cube backend,
  dark vanilla UI, real EQ/exciter/visualizer, smart chat, persistence, YouTube
  extension; verified 415 Rust tests + 489 CDP checks across 3 devices (0 failed);
  first-load UI ~37.9 KB gzip; audit docs and open-source metadata added.
