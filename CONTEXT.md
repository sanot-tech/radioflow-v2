# 🗺️ RadioFlow v2 — Context Map

Internet radio player: Rust relay + vanilla-JS cube UI with the classic RadioFlow
layout and gradient logo, unified Now Playing + Equalizer cube, full-screen Audio
Center, eight color-music styles, mirrored visualizer dock, browser persistence,
all Radio Browser genres/countries, resilient event-driven playback, image proxy,
optional server-side AI chat, and a lightweight YouTube enhancer extension.

## Where things live

| Path | Purpose |
|---|---|
| `src/main.rs` | Process entry (env + composition, `0.0.0.0:$PORT` for Vercel Rust standalone server / containers) |
| `src/lib.rs` | Library surface: `build_router`, `AppState` |
| `src/cubes/law/` | Pure rules: station, query, SSRF, taxonomy, presets, chat intent/words/types/validation, audio format |
| `src/cubes/gate/` | Boundaries: Radio Browser adapter + fetch/parse, taxonomy parse, HMAC token, station view, AI gateway adapter + parse |
| `src/cubes/pump/` | Transport: http router, health, stations/chat/taxonomy APIs, relay stream, image proxy, static manifest/UI, tone |
| `src/ports/` | `Catalogue` (search/genres/countries), `Assistant` contracts |
| `src/root/app.rs` | `AppState` injection, semaphore slots, in-flight counters |
| `src/cdp/` | Native CDP device runner, helpers, JS check/interaction scripts |
| `src/bin/rf-cdp.rs` | CLI: `--url`, `--out` → screenshots + `report.json` (4 devices) |
| `ui/index.html` | Shell: classic header/toolbar, Now Playing cube with equalizer slot, Audio Center, player, audio |
| `ui/styles/` | Dark cube tokens, header/logo, classic 4-column cards, phone/tablet/car layouts |
| `ui/cubes/` | UI cubes: player, queue, now-playing, station-tile, equalizer view/panel, Audio Center view/eq/canvas, visualizer + 5 extra modes + dock, select list/dialogs, chat, guide, dialogs, etc. |
| `ui/main.js` | Composition root |
| `extension/youtube/` | MV3 YouTube enhancer adapter (`audio.js`, `content.js`, `manifest.json`) |
| `tests/` | 493 Rust tests: laws, API/static, guards, UI contract, taxonomy, CDP report, extension, tone, stream URL |
| `artifacts/screenshots/` | Device screenshots + `report.json` (627 checks, 4 devices) |
| `artifacts/vps-screenshots/` | Screenshots captured from the private VPS fallback deployment |
| `artifacts/vercel-screenshots/` | Remote CDP audit of Vercel production (native Rust runtime Beta) |
| `docs/audit/` | Old-project audit, nuance registry, feature parity |
| `registry.md` / `aura.md` / `devlog.md` / `plan.md` | Cube registry, test evidence, living guide, delivery plan |

## Rules in one screen

- One cube = one file, ≤100 lines, passport `🧊 CUBE / 📅 DATE / 🎯 PURPOSE`.
- Event-driven, zero timers: no `sleep`, `timeout`, `setTimeout`, `setInterval`, polling.
- All repository text is English. No secrets in UI or git; server env only.
- Everything user-changeable persists in `localStorage` under `radioflow.v2.*`.
- Classic layout: header logo + made-by mark, 7-tool bar, centered All Stations, artwork-backed cards.
- Now Playing + Equalizer is one cube; equalizer opens only with an active station.
- No fake visualizer data; no client provider keys; no open proxy.

## Run / verify

```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline --all-targets
cargo build --offline --features cdp --bin rf-cdp
RF_PORT=8787 cargo run --release --bin radioflow-relay
./target/debug/rf-cdp --url http://127.0.0.1:8787 --out artifacts/screenshots
```
