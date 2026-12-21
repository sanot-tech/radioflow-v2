# Changelog

## [0.2.0] — 2026-12-21
### Added
- Rust cube relay (`radioflow-relay`) with signed stream tokens, SSRF guard,
  slot admission, gzip static UI, catalogue API, chat API, health, test tone.
- Vanilla-JS dark cube UI: header, fixed toolbar, hero, station grid, search,
  genre/country dialogs, favorites, recent strip, player bar, volume, guide,
  settings, search overlay, toasts, FPS overlay (Ctrl+Shift+F), 404 route.
- Full browser persistence under `radioflow.v2.*` with legacy chat migration and
  reload/gesture playback restore.
- Real Web Audio 10-band EQ, 16 presets + custom, exciter, maximizer, bass boost.
- Real FFT color-music visualizer: cube grid, bars, wave, 3 palettes, peaks.
- Smart server-side Kilo AI chat with validated actions and local fallback router.
- YouTube enhancer extension adapter (`extension/youtube/`).
- Native CDP audit runner (`rf-cdp`) with 489 checks and device screenshots.
- 415 Rust tests, 300+ file guards, contract tests and audit docs.

### Removed (from old React project)
- React/Radix/Tailwind and ~60 dependencies, client-side provider keys,
  AI station descriptions, Shazam recognition, Supabase auth/entitlements,
  Capacitor wrappers, news scraping, open proxy, timers.
