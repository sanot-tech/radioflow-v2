# RadioFlow v2

A focused internet radio player: classic station grid, live search and filters, persistent favorites, a unified **Now Playing + Equalizer** block, a full-screen **Audio Center**, and complete browser-side persistence.

[Live on Vercel](https://radioflow-v2.vercel.app) · [Architecture](#architecture) · [Verification](#verification) · [Audit notes](docs/audit/NUANCES.md)

---

## Overview

RadioFlow v2 is a clean rewrite of the original React application. It serves a small vanilla-JS interface from a single Rust binary, keeps the familiar RadioFlow menu and station layout, and adds real audio processing with native Web Audio nodes.

- **Stations** — the initial page opens on a random rank inside the clickcount-sorted popular pool and keeps loading playable pages endlessly as you scroll (cursor-based `next_offset` skips filtered rows with no gaps or duplicates). All genres and countries come from the Radio Browser API, are cached in the browser, and load progressively in searchable cube lists. Station artwork is served through a signed same-origin HTTPS image proxy.
- **Playback** — signed same-origin stream relay with SSRF-checked redirects and zero audio compression, immediate event-driven recovery on unexpected pause, stream end, error, or a silent stall after playback started (the `waiting`/`stalled` events fired when a live connection drops without an error), offline/online resume, and automatic skip to the next playable station. Startup buffering is ignored until the stream is playing. No timers or polling. HLS/playlist entries are filtered out because browser audio cannot play them.
- **Now Playing + Equalizer** — one cube containing station identity, real FFT color music, 10-band equalizer, presets, Exciter, Bass boost and Loudness maximizer. The equalizer opens only while a station is active and is saved on every change.
- **Color music** — eight lightweight visual styles: Blocks, Bars, Wave, Mirror, Rings, Dots, Spiral, Particles; three palettes; peak markers; adaptive frame loop that pauses off-screen and while Audio Center is open.
- **Audio Center** — full-viewport mode with the station title, large visualizer, transport controls, favorite, recording and the complete equalizer in one layout.
- **Mirror dock** — when the top visualizer scrolls out of view, a mirrored copy docks into the bottom player bar. At half visibility the top block shows the visible half and the player bar reveals the hidden half from the top, producing a split transition during scroll.
- **Persistence** — station, queue, recent, favorites, filters, cached stations/taxonomy, chat history and draft, equalizer, enhancer, visualizer, recordings metadata, settings, Audio Center state, route and scroll positions persist in `localStorage` under `radioflow.v2.*`.
- **AI assistant** — optional server-side OpenAI-compatible gateway, configured only through server environment variables; when it is not configured or unavailable, a deterministic local router handles station search, playback, navigation and sound presets.
- **YouTube adapter** — a small Manifest V3 extension in `extension/youtube/` applies the same exciter/maximizer concept to YouTube audio with local persistence and no background work when off.

## Screenshots

Native CDP captures from the local relay, also available in [`artifacts/screenshots/`](artifacts/screenshots/).

| Desktop — All Stations | Desktop — Now Playing & Equalizer | Desktop — Audio Center |
| --- | --- | --- |
| ![Desktop home](artifacts/screenshots/desktop-home.png) | ![Desktop equalizer](artifacts/screenshots/desktop-equalizer.png) | ![Desktop audio center](artifacts/screenshots/desktop-audio-center.png) |
| **Tablet — All Stations** | **Tablet — All Genres** | **Desktop — Assistant** |
| ![Tablet home](artifacts/screenshots/tablet-home.png) | ![Tablet genres](artifacts/screenshots/tablet-genres.png) | ![Desktop chat](artifacts/screenshots/desktop-chat.png) |
| **Mobile — All Stations** | **Mobile — Audio Center** | **Car — All Stations** |
| ![Mobile home](artifacts/screenshots/mobile-home.png) | ![Mobile audio center](artifacts/screenshots/mobile-audio-center.png) | ![Car home](artifacts/screenshots/car-home.png) |

## Architecture

RadioFlow is organized as four cube kinds. Each cube is one small file with a passport (`🧊 CUBE / 📅 DATE / 🎯 PURPOSE`), a single responsibility and an explicit port.

| Kind | Responsibility | Location |
| --- | --- | --- |
| Law | Pure rules: station/query models, SSRF guard, HMAC, presets, taxonomy, chat intent and validation, audio format | `src/cubes/law/` |
| Gate | Outside-world boundaries: Radio Browser adapter and parsers, signed tokens, public station view, AI gateway adapter | `src/cubes/gate/` |
| Pump | Transport and delivery: HTTP router, station/chat/taxonomy APIs, stream relay, image proxy, embedded UI, test tone, CDP runner | `src/cubes/pump/`, `src/cdp/` |
| Face | Browser UI and audio cubes: shell, state, persistence, layout, station cards, Now Playing + Equalizer, Audio Center, visualizer, player, assistant, dialogs | `ui/cubes/`, `ui/styles/` |

```
radioflow-v2/
├── src/
│   ├── cubes/law/       pure rules
│   ├── cubes/gate/      boundaries and adapters
│   ├── cubes/pump/      APIs, relay, image proxy, static UI
│   ├── ports/           Catalogue / Assistant contracts
│   ├── root/            AppState composition
│   ├── cdp/             native CDP device runner and check scripts
│   └── bin/rf-cdp.rs    screenshot and audit CLI
├── ui/
│   ├── index.html       application shell
│   ├── styles/          dark cube tokens and responsive layouts (desktop, tablet, phone, car)
│   ├── cubes/           UI cubes (one cube = one file)
│   └── main.js          composition root
├── extension/youtube/   lightweight MV3 YouTube enhancer
├── tests/               laws, API, static, guards, UI contract, taxonomy, CDP report, extension, tone
├── artifacts/screenshots/ committed CDP screenshots and report.json
└── docs/audit/          old-project audit, nuances, feature parity
```

Key routes: `GET /`, `GET /api/stations`, `GET /api/genres`, `GET /api/countries`, `POST /api/chat`, `GET /s/{signed-token}`, `GET /img/{signed-token}`, `GET /api/health`, `GET /test/tone.wav`.

More detail: [`CONTEXT.md`](CONTEXT.md), [`registry.md`](registry.md), [`aura.md`](aura.md), [`devlog.md`](devlog.md).

## Quick start

```bash
RF_HOST=127.0.0.1 RF_PORT=8787 cargo run --release --bin radioflow-relay
# open http://127.0.0.1:8787
```

Server environment (see `.env.example`):

| Variable | Default | Purpose |
| --- | --- | --- |
| `RF_HOST` | `127.0.0.1` (or `0.0.0.0` when `PORT` is injected) | Bind address |
| `RF_PORT` | `8787` (or `PORT`) | Bind port |
| `RF_MAX_STREAMS` | `200` | Concurrent relay stream limit |
| `RF_TOKEN_SECRET` | development fallback | HMAC key for stream and image tokens |
| `RF_AI_BASE_URL` | empty | Optional OpenAI-compatible chat completions base URL |
| `RF_AI_MODEL` | empty | Optional model identifier |
| `RF_AI_API_KEY` | empty | Server-only API key; never sent to the browser |

## Deployment

- **Vercel production (Rust runtime Beta)** — `https://radioflow-v2.vercel.app` runs the native Rust standalone server through Vercel Functions (`@vercel/rust`, Fluid compute, region `fra1`). Vercel builds `radioflow-relay` from source and proxies every route to it; `RF_TOKEN_SECRET`, `RF_MAX_STREAMS` and `RUST_LOG` are set as encrypted project env vars. Deploy with `vercel deploy --prod`; the `Dockerfile.vercel` container definition remains as a fallback.
- **Private VPS fallback** — the same release binary also runs privately as the isolated `radioflow-v2.service` systemd unit (user `radioflow`, 256 MB memory cap, 50% CPU quota, 64 stream slots, port 8787). The host address is intentionally not published. All UI assets are embedded in the binary.
- **Streaming duration** — Vercel Hobby functions have a 300-second invocation limit. The client handles a clean stream end by reconnecting immediately (and skips to the next station if a station stays unavailable), so playback continues automatically with a short pause at each boundary. For zero-gap unlimited streaming, run the same Rust binary on a persistent host (or a plan with longer function duration).
- **YouTube extension** — load `extension/youtube` unpacked in Chrome; see [`extension/youtube/README.md`](extension/youtube/README.md).

## Verification

```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets --all-features -- -D warnings
cargo test --offline --all-targets
cargo build --offline --features cdp --bin rf-cdp

RF_PORT=8787 cargo run --release --bin radioflow-relay
./target/debug/rf-cdp --url http://127.0.0.1:8787 --out artifacts/screenshots
```

Verified on 2026-12-21:

| Check | Result |
| --- | --- |
| Rust test suite | **497 passed** across 19 test binaries |
| Native CDP audit | **692 checks passed, 0 failed** on desktop 1440×900, tablet 820×1180, mobile 390×844, car 1024×600 |
| File and architecture guards | **300+ invariants**: passports, dates, purpose, ≤100 lines, no timers, no panics/unsafe in production sources, embedded UI presence |
| Playback recovery | Unexpected pause recovery, stream-end reconnect, silent stream-stall reconnect (`waiting` while playing plus an rAF progress watchdog for browsers that emit no stop event, tested in Chrome and Firefox; `stalled` during healthy buffering is ignored), offline/online resume, failed-station auto-skip, 8-mode visualizer cycle, infinite scroll, mirror dock split at 49.7% scroll, Audio Center open and reload persistence |
| Frontend weight | **50,470 B gzip** complete UI (old live React bundle: ~186,400 B gzip, ~3.7× heavier) |
| Security checks | signed relay/image tokens, SSRF and redirect validation, audio/image content-type allowlists, size limits, server-only AI key |

The Vercel production deployment (native Rust runtime) was verified with the same CDP runner (692/692 checks, 0 failed); results are stored in `artifacts/vercel-screenshots/`. The same binary is deployed to the private VPS fallback (screenshots in `artifacts/vps-screenshots/`).

## Audit and design notes

- [`docs/audit/OLD_CODE_AUDIT.md`](docs/audit/OLD_CODE_AUDIT.md) — findings from the original React project, including its player connection behavior.
- [`docs/audit/NUANCES.md`](docs/audit/NUANCES.md) — preserved UX details and decisions: selection lock, FPS overlay, keyboard search, guide behavior, recent history, notification dismiss, classic layout, logo, scroll buttons, endless scroll, unified equalizer cube, Audio Center, mirror visualizer dock, all-genre lists, image proxy and genre normalization.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md) — contribution rules and security policy.

## License

MIT © 2026 Sanot. See [LICENSE](LICENSE).
