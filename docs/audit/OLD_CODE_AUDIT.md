# 🔍 Old RadioFlow Audit (summary)

Source of truth: `sanot-tech/RadioFlow` (`main`) and live `https://radio-flow.vercel.app/`.

## Critical
- `VITE_OPENROUTER_API_KEY` (and Qwen/Zhipu/entitlement keys) shipped in the client bundle.
- `api/audio-proxy.js` is an open proxy: any URL, `rejectUnauthorized: false`, CORS `*`,
  no SSRF filtering, 15 s timeout. Vercel serverless stream died at measured 302.96 s.
- `api/recognize.mjs` uses CommonJS `require` inside `.mjs`; unofficial Shazam endpoint.

## High
- Live bundle: 500 972 B JS raw / 168 086 B gzip; 107 867 B CSS raw / 18 357 B gzip.
- ~60 runtime dependencies (React, 25+ Radix packages, Supabase, axios, recharts, ...).
- 3 test files; tests mock `Audio` and React hooks; no real browser/audio verification.
- Fake visualizer fallback (`Date.now()` synthetic noise), CSS-only equalizer,
  per-frame `Uint8Array` copies and per-second logging.
- Player context uses multiple timers (25 s auto-skip) and permanent failure bans.

## Medium
- Global `user-select: none` with `input/textarea` exception; Ctrl+Shift+F FPS overlay;
  custom events, storage keys, keyboard/touch gestures, onboarding guide, notification
  auto-dismiss timer, heavy blur/backdrop-filter layers and many infinite keyframes.
- Capacitor iOS/Android + PWA in one repo; Google Fonts; `picsum.photos` placeholder.

Full nuanced inventory: `docs/audit/NUANCES.md`.

## Old player connection audit (`RadioPlayerContext.tsx`)

Reviewed for connection behavior before rewriting playback recovery:

| Situation | Old behavior | v2 resolution |
|---|---|---|
| `error` | Marks station failed, waits 900 ms timeout, moves to next unfailed station | Immediate reconnect on same station, then auto-skip after two failures |
| Loading stall | 25 s `setTimeout` pauses stream, marks failed, waits 900 ms, skips | normal buffering keeps the Playing phase (no premature reconnect); real error/end/pause reconnect without timers |
| `ended` | Clears loading, sets not playing; no reconnect | Immediate event-driven reconnect (also verified with 2 s test tone) |
| Unexpected `pause` | Sets not playing; no reconnect | Treated as stream failure and reconnected; user pause stays paused |
| Proxy/play rejection | Retries original URL if proxy failed, otherwise marks failed and skips | Signed relay errors follow reconnect → auto-skip path |
| Failed queue | Skips failed ids, gives up when all tried, dispatches random-shuffle event | Session failed set, queue picker skips them, Retry clears set, final error offers Try again |
| Offline/online | No handling | `offline` holds in Connecting; `online` resumes wanted playback |
| Reload | No player state persistence | Station, queue, volume, intent restored; resumes on first gesture |

v2 intentionally removes the timers and fixes the two missing cases (clean `ended`
and unexpected `pause`) while keeping the old auto-skip intent.
