# 🗺️ RadioFlow v2 — Context Map

A cube-first, event-driven internet radio player: Rust relay, vanilla-JS interface,
real-time 10-band equalizer + exciter/enhancer, real color-music visualizer,
smart server-side AI chat, and MMORPG-style browser persistence.

## Where things live

| Path | Purpose |
|---|---|
| `src/main.rs` | Process entry point (composition only) |
| `src/lib.rs` | Router and public library surface |
| `src/cubes/law/` | Pure laws: URL, SSRF, station, tokens, presets, chat intent |
| `src/cubes/gate/` | Boundaries: radio-browser, Kilo AI, signed stream tokens |
| `src/cubes/pump/` | Transport and UI delivery: relay, chat, static assets |
| `src/ports/` | Contracts for replaceable neighbours |
| `ui/cubes/` | One UI cube per file (vanilla ES modules) |
| `ui/styles/` | One style cube per file |
| `tests/` | Rust test suite (aura, guards, contracts) |
| `src/bin/rf-cdp.rs` | Native CDP screenshot + UI audit runner (chromiumoxide) |
| `docs/audit/` | Old-code line-by-line audit and feature parity |
| `artifacts/screenshots/` | Device screenshots produced by `rf-cdp` |
| `registry.md` | Cube registry: cube, path, date, status |
| `aura.md` | Test matrix per cube |
| `devlog.md` | Human-readable living book |
| `plan.md` | Delivery plan and decisions |

## Rules in one screen

- One cube = one file, small files, passport header with 🧊 / 📅 / 🎯.
- Event-driven, zero timers: no `sleep`, `timeout`, `setTimeout`, `setInterval`, polling.
- All repository text is English (code, commits, docs, UI).
- Everything the user can change persists in the browser, keyed by `radioflow.v2.*`.
- External keys live only on the Rust server; never in UI or git.
