# ✅ Feature Parity Matrix (live reference → v2)

All rows are implemented and covered by 497 Rust tests and 692 native CDP checks
(4 devices, 0 failed). Production Vercel report: `artifacts/vercel-screenshots/report.json`.

| Feature | Reference source | v2 cube(s) | Verified by |
|---|---|---|---|
| Classic header: gradient RadioFlow logo, made-by Sanot, Guide, © pill, Top Stations, Trending, star, settings | `RadioHeader.tsx` | `cube-header.js`, `cube-header.css` | CDP logo/nav checks |
| Seven-tool bar: Random, Genres, Country, AI Chat, Search, Favorites, Volume | `FixedControls.tsx` | `cube-fixed-controls.js` | CDP 7-tool check |
| Centered gradient page title + underline | `StationListSection.tsx` | `cube-home-view.js` | CDP title/contrast checks |
| Stylized station cards with artwork background, top genre, top-right star, hover overlay, compact country/bitrate, Play pill | `StationCard.tsx` | `cube-station-tile.js`, `cube-tiles.css` | CDP tiles + images |
| Endless scroll without Load More button, random popular start | `InfiniteScrollTrigger.tsx` | `cube-home.js`, `cube-home-pager.js`, `cube-radio-browser-page.rs` | CDP `infiniteScrollLoaded` + 24+ first page + API paging tests |
| Right-side up/down scroll cube buttons (double-click top/bottom) | `ScrollToButtons.tsx` | `cube-scroll-buttons.js`, layout CSS | CDP scroll buttons |
| Genres panel with independent search and all Radio Browser genres | old `GenreSelectionDialog` / Radio Browser tags | taxonomy API, `cube-select-dialogs.js`, `cube-select-list.js` | tablet CDP separate-panel checks + API tests |
| Country names shown without leading "The" (routing keeps the real Radio Browser value) | requested polish | `cube-format.js` (`stripLeadingThe`, `shortenCountryName`), `cube-select-list.js` | tablet CDP `countryNamesNoThe` + UI contract |
| Countries panel with independent search and all countries | `CountrySelectionDialog.tsx` / Radio Browser countries | taxonomy API, `cube-select-dialogs.js` | API tests + tablet CDP focused-panel check |
| Station artwork visible | old images / `StationImagePlaceholder` | signed `img` proxy + gradient fallback | CDP `images loaded` on all devices |
| Now Playing cube with artwork backdrop, gradient title, compact genre/country/bitrate badges, Record & Download lower row | `NowPlayingCard.tsx` | `cube-now-playing.js`, `cube-player.css`, `index.html` | desktop/mobile CDP + screenshots |
| Huge full-bleed equalizer across Now Playing card background, only with active station, station name inside | requested extension | `cube-eq-view.js`, `cube-eq-panel.js`, `cube-eq-panel` slot in index, `cube-audio.css` | CDP eqOpen/eqStation + full-bleed checks |
| Full-screen Audio Center with station title, large visualizer, controls, equalizer | requested extension | `cube-audio-center*.js`, `cube-center-canvas.js`, `cube-audio-center.css` | CDP desktop/mobile/car + reload |
| Color-music visualizer, 8 styles, real FFT | real analyzer + requested 5 extra presets | `cube-visualizer*.js`, `cube-visualizer-extra.js` | CDP `modeCycleOk`, contract tests |
| Mirror visualizer dock in player bar with split scroll transition | requested extension | `cube-visualizer-dock.js`, `cube-visualizer.js`, `cube-player-ui.js` | CDP dock visible/split 49.7%/hidden |
| Favorites page + stars, local favorites | `FavoritesPage.tsx`, `FavoritesSection.tsx` | `cube-favorites.js`, station tile, state | UI contract + persistence |
| Recent stations strip (max 8) | `RecentStationsStrip.tsx` | `cube-recent.js` | UI contract + persistence |
| Player bar: prev/play/next, volume, mute, Audio Center expand | `RadioPlayerBar.tsx` | `cube-player-ui.js`, `cube-player.js` | CDP playback + screenshots |
| Record & Download WebM | `NowPlayingCard.tsx` | `cube-recorder.js`, Now Playing record row | CDP/contract |
| Search overlay keyboard navigation | `SearchOverlay.tsx` | `cube-search-overlay.js` | contract tests |
| AI assistant with quick chips, station cards, persisted history | `LLMChatPanel.tsx` rewritten | `cube-chat*.js`, server AI gateway adapter + local fallback | CDP chat reply |
| AI station descriptions, Shazam recognition, Supabase auth, Capacitor, news scraping, client provider keys | old extras | removed by decision | audit docs |
| Guide modal, settings, notifications, FPS overlay | `ProjectGuide.tsx`, `SettingsDialog.tsx` | `cube-guide.js`, `cube-dialogs.js`, `cube-notifications.js`, `cube-fps.js` | CDP/contract |
| Responsive mobile/tablet/car layout | old mobile behaviour + requested | `cube-responsive.css`, `cube-car.css` | CDP 4 devices |
| Event-driven reconnect on pause/end/error and silent post-start stall (waiting/stalled), offline/online resume, auto-skip | old error/25 s skip behaviour improved; Vercel/proxy cut leaves audio frozen with waiting/stalled and no error | `cube-player.js`, `cube-player-transport.js`, `cube-player-queue.js` | CDP stall/pause/end recovery + tests |
| Stream relay: SSRF-checked redirect hops, no gzip on live audio, HLS/playlist entries filtered | streaming reliability fix | `cube-relay-open.rs`, `cube-http.rs`, `cube-stream-url.rs`, `cube-radio-browser-parse.rs` | unit tests + live stream probes |
