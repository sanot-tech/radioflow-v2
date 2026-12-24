# 🧊 RadioFlow v2 Delivery Plan

## Decisions (confirmed)
- Live site `https://radio-flow.vercel.app/` is the visual and feature reference.
- Restore its layout and identity: gradient RadioFlow logo with "made by Sanot",
  Guide/copyright/Top Stations/Trending header, seven-tool bar, centered page
  title, artwork-backed station cards, right-side scroll buttons, endless scroll.
- Keep all user-facing features except explicit drops: client-side provider keys,
  AI station descriptions, Shazam recognition, Supabase auth/entitlements,
  Capacitor wrappers, news scraping and promotional blocks.
- AI chat stays: optional server-side OpenAI-compatible gateway via env plus a
  deterministic local fallback router; no provider names or keys in the browser.
- Added sound: 10-band EQ, presets, Exciter, Bass boost, Loudness maximizer,
  unified with Now Playing; 8 visualizer styles; full-screen Audio Center.
- Added behavior: mirror visualizer dock with split scroll transition; all Radio
  Browser genres and countries; signed image proxy; robust event-driven playback
  recovery with offline/online handling and failed-station auto-skip.
- Design: darker palette, cube cards, compact corporate layout, desktop/tablet/
  phone/car responsive rules. All repository artifacts and UI text in English,
  plain wording without marketing or developer jargon.
- Event-driven 0 ms: no sleep/timeout/setTimeout/setInterval/polling.
- Persist everything browser-side under `radioflow.v2.*`.
- Open-source MIT; repository public with professional, compact README.
- Commits authored with verified GitHub noreply email for contribution activity.

## Phases — status
- [x] 1. Line-by-line audit + feature parity (`docs/audit/`).
- [x] 2. Rust laws/gates/pumps + tests.
- [x] 3. Classic layout, dark cube styling, persistence, all-genre lists, image proxy, random popular start + endless cursor paging.
- [x] 4. Audio engine, unified Now Playing + Equalizer, 8 visualizer modes, Audio Center.
- [x] 5. Mirror dock, scroll buttons, endless scroll, stylized cards/player backdrop.
- [x] 6. Event-driven reconnect on pause/end/error (normal buffering never reconnects), offline/online resume, auto-skip, SSRF redirect hops, no audio compression, HLS filtering.
- [x] 7. Optional AI gateway + local fallback; YouTube enhancer extension.
- [x] 8. 497 Rust tests, 692 CDP checks (4 devices), 300+ guards, Vercel production on the native Rust runtime Beta (Fluid compute, `fra1`) + private VPS fallback.
- [x] 9. Public GitHub repository, compact professional README, refreshed screenshots, v0.3.0 tag.
