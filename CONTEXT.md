# 🗺️ RadioFlow v2 — Context Map

Dark, event-driven internet radio: Rust relay + vanilla-JS cube UI, real 10-band
EQ + exciter/maximizer, real FFT color music, smart server-side Kilo AI chat,
MMORPG-style browser persistence, and a lightweight YouTube enhancer extension.

## Where things live

| Path | Purpose |
|---|---|
| `src/main.rs` | Process entry point (env + composition only) |
| `src/lib.rs` | Library surface: `build_router`, `AppState` |
| `src/cubes/law/` | Pure laws: station, query, SSRF, presets, chat intent/words/types/validation, audio format |
| `src/cubes/gate/` | Boundaries: radio-browser + parser, HMAC token, station view, Kilo adapter + parse |
| `src/cubes/pump/` | Transport: http router, stations/chat API, relay stream, static UI, tone, health |
| `src/ports/` | `Catalogue`, `Assistant` contracts (stubs implement them in tests) |
| `src/root/app.rs` | `AppState` injection, semaphore slots, in-flight counters |
| `src/cdp/` | Native CDP device runner, helpers, JS checks/interactions |
| `src/bin/rf-cdp.rs` | CLI: `--url`, `--out` → screenshots + `report.json` |
| `ui/index.html` | Shell: landmarks, skip-link, hero, player, script module |
| `ui/styles/` | Dark cube tokens + responsive CSS cubes |
| `ui/cubes/` | One UI cube per file (state/storage, audio graph/engine, player, EQ, visualizer, chat, dialogs, home, ...) |
| `ui/main.js` | Composition root |
| `extension/youtube/` | MV3 YouTube enhancer adapter (`audio.js`, `content.js`, `manifest.json`) |
| `tests/` | 415 Rust tests: laws, API/static, guards, UI contract, extension, CDP report, tone |
| `artifacts/screenshots/` | Device screenshots + `report.json` (489 checks) |
| `docs/audit/` | Old-code audit, nuance registry, feature parity |
| `registry.md` | Every cube: name, path, date, status |
| `aura.md` | Test evidence matrix, totals, replacement proofs |
| `devlog.md` | Human-readable living book: what/why/how/verify/change/pitfalls/history |
| `plan.md` | Delivery plan and completed phases |

## Rules in one screen

- One cube = one file, ≤100 lines, passport `🧊 CUBE / 📅 DATE / 🎯 PURPOSE`.
- Event-driven, zero timers: no `sleep`, `timeout`, `setTimeout`, `setInterval`, polling.
- All repository text is English. No secrets in UI or git; server env only.
- Everything user-changeable persists in `localStorage` under `radioflow.v2.*`.
- No fake visualizer data; no client provider keys; no open proxy.

## Run / verify

```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline --all-targets
RF_PORT=8787 cargo run --release --bin radioflow-relay
cargo build --offline --features cdp --bin rf-cdp
./target/debug/rf-cdp --url http://127.0.0.1:8787 --out artifacts/screenshots
```
