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

## Phases — status
- [x] 1. Line-by-line audit + feature parity (`docs/audit/`).
- [x] 2. Rust laws/gates/pumps + unit/contract tests.
- [x] 3. Vanilla UI cubes + dark design + persistence store.
- [x] 4. Audio engine: 10-band EQ, exciter, enhancer, color-music visualizer.
- [x] 5. Smart AI chat (Kilo gateway + deterministic fallback).
- [x] 6. Native CDP screenshots/audits across devices; visual fixes; 489 checks.
- [x] 7. 415 tests, 300+ guards, weight budget, README/devlog/aura, license.
- [x] 8. Vercel Container deployment live at https://radioflow-v2.vercel.app;
      remote native CDP 489/489 checks passed; stream HTTP 200 chunked audio/mpeg.
      Optional: 330 s long-stream soak and v1.0.0 release tag after review.
