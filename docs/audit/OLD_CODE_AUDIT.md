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
