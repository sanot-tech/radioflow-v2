# Changelog

## [Unreleased]
### Fixed
- Radio no longer freezes forever after a stream drops silently: `waiting` after
  playback started reconnects the same station immediately; an rAF progress
  watchdog (`cube-player-watchdog.js`) reconnects when `currentTime` stops
  advancing without any event (Firefox behaviour), while healthy `stalled`
  buffering events and startup buffering are ignored. play() `AbortError` races
  are ignored only for stale attempts (sequence token) and retried when current,
  so a reconnect can no longer leave phase stuck.

### Changed
- Initial home feed now starts at a random rank inside the popular (clickcount)
  pool and fills a full 24+ station page even when HLS/playlist entries are
  skipped; cursor-based `next_offset`/`has_more` keeps infinite scroll endless
  with no gaps or duplicates.
- Country labels hide a leading article ("The Netherlands" → "Netherlands",
  "The United States Of America" → "USA", "The United Kingdom…" → "UK") in
  the Countries panel, station cards, Now Playing, Audio Center and search.
  Routing and filters keep the real Radio Browser country value.
- Stream relay no longer gzip-compresses live audio, images or the test tone —
  gzip framing buffered radio frames and caused audible microgaps.
- Relay follows up to 5 redirects, re-validating every hop for SSRF, so stations
  behind HTTP→HTTPS or CDN redirects (for example SWR3) now play.
- HLS and playlist entries (`.m3u8`, `.m3u`, `.pls`, `.xspf`, …) are filtered from
  station results because browser audio elements cannot play them.
- Player keeps playing through normal buffering; only unexpected pause, stream end
  or error triggers a reconnect.
- Vercel production now runs on the native Rust runtime Beta (`@vercel/rust`,
  standalone server on Fluid compute, region `fra1`, encrypted env vars).
- Now Playing equalizer is now a huge full-bleed 10-column fader bank across the
  card background width, with compact controls underneath.
- Genres and Countries open in one modal as two separate side-by-side panels with
  independent search, counts and lists (the selected toolbar tool focuses its panel).
- Fixed quick-toolbar spacing above the player card and moved toasts above the
  bottom player so they do not cover the top controls or player header.
- Slightly larger Audio Center bottom equalizer sliders on desktop/mobile/car.
- Remote CDP audit timeout raised to 120 seconds for slow production hosts.

## [0.3.0] — 2026-12-21
### Added
- Classic RadioFlow layout: gradient logo with made-by mark, header nav, seven-tool
  bar, centered page title, endless scroll, right-side scroll buttons.
- Stylized station cards with artwork backgrounds, compact badges, hover overlay,
  Play pill, active state and favorite control.
- Stylized Now Playing cube with artwork backdrop, gradient title, compact
  genre/country/bitrate badges, centered Record & Download row.
- Full-screen Audio Center with station title, large visualizer, transport and
  integrated equalizer.
- Five additional lightweight visualizer styles: Mirror, Rings, Dots, Spiral,
  Particles (eight total).
- Mirror visualizer dock in player bar with split scroll transition.
- Complete Radio Browser genres and countries endpoints, cached browser lists with
  progressive search.
- Signed same-origin HTTPS image proxy for station artwork.
- Resilient event-driven playback: reconnect on unexpected pause/end/stall/error,
  offline hold and online resume, auto-skip failed stations, preserved user pause.
- Car head-unit responsive layout; tablet/phone refinements; 4-device CDP audit.
- Searchable genre/country dialogs, updated guide, cleaner settings labels.

### Fixed
- Genre search now normalizes tags to lowercase, so labels such as Drum'n'Bass
  return matching stations.
- Empty catalogue results show "No stations found" instead of repeating fallback
  stations.
- Radio stream stops without reconnect no longer leave playback paused.

### Removed
- All client provider names/keys, marketing copy, hero promo block, developer
  jargon labels, hardcoded genre list, and prior open proxy behavior.

## [0.2.0] — 2026-12-21
### Added
- Rust cube relay (`radioflow-relay`) with signed stream tokens, SSRF guard,
  slot admission, gzip static UI, catalogue/chat APIs, health, test tone.
- Vanilla-JS dark UI, real Web Audio 10-band EQ, presets, exciter, maximizer,
  bass boost, real FFT color-music visualizer, browser persistence.
- Optional server-side AI gateway + local fallback router.
- YouTube enhancer extension adapter (`extension/youtube/`).
- Native CDP audit runner (`rf-cdp`), screenshots, audit docs, Vercel Container
  deployment.
