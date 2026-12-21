# 🧊 RadioFlow v2 Delivery Plan

## Decisions (confirmed)
- Live site `https://radio-flow.vercel.app/` is the feature/menu reference.
- Keep all user-facing features (menu, routes, dialogs, favorites, recent,
  notifications, guide, FPS overlay, recording, PWA) except explicit drops.
- Drop: React/UI libraries, client-side API keys, AI station descriptions,
  Shazam recognition, Supabase auth/entitlement, Capacitor wrappers, news scraping.
- Keep AI chat, make it smart via server-side Kilo free models + catalogue tools.
- Add real-time exciter + enhancer usable on RadioFlow and YouTube adapter.
- Darker cube design; screenshots and checks on desktop/tablet/mobile.
- Event-driven 0 ms: no sleep/timeout/setTimeout/setInterval/polling.
- Persist everything in browser under `radioflow.v2.*` (MMORPG-style).
- All repository artifacts in English; open-source later (MIT).

## Phases
1. Line-by-line audit + feature parity (this commit).
2. Rust laws/gates/pumps + unit/contract tests.
3. Vanilla UI cubes + dark design + persistence store.
4. Audio engine: 10-band EQ, exciter, enhancer, color-music visualizer.
5. Smart AI chat (Kilo gateway + deterministic fallback).
6. Native CDP screenshots/audits across devices; visual fixes.
7. 500+ test cases, 300 guards, weights, README, release tag, deploy preview.
