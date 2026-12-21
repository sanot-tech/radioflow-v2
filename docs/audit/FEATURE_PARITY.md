# ✅ Feature Parity Matrix (live site → v2)

| Feature | Old source | New cube | Check |
|---|---|---|---|
| Header menu: logo, Genres, Countries, Top Vote, Trending, Favorites, Settings | `RadioHeader.tsx` | `cube-header.js` | CDP |
| Station grid + skeletons + infinite scroll | `StationListSection.tsx`, `InfiniteScrollTrigger.tsx` | `cube-home.js` | CDP |
| Search input + filter by query | `RadioFlow.tsx` | `cube-home.js` | CDP |
| Search overlay (Esc/arrows/Enter) | `SearchOverlay.tsx` | `cube-search-overlay.js` | CDP |
| Genre dialog with search | `GenreSelectionDialog.tsx` | `cube-dialogs.js` | CDP |
| Country dialog with search | `CountrySelectionDialog.tsx` | `cube-dialogs.js` | CDP |
| Favorites page + stars | `FavoritesPage.tsx`, `FavoritesSection.tsx` | `cube-favorites.js` | CDP |
| Recent stations strip (max 8) | `RecentStationsStrip.tsx` | `cube-recent.js` | CDP |
| Player bar + play/pause/next/prev/volume | `RadioPlayerBar.tsx` | `cube-player-ui.js` | CDP |
| Record & Download WebM | `NowPlayingCard.tsx` | `cube-recorder.js` | CDP |
| Project guide modal | `ProjectGuide.tsx` | `cube-guide.js` | CDP |
| Now Playing toast + setting | `NowPlayingNotification.tsx`, `SettingsDialog.tsx` | `cube-notifications.js` | CDP |
| FPS overlay Ctrl+Shift+F | `App.tsx`, `useFpsMonitor.ts` | `cube-fps.js` | CDP |
| Floating AI robot + chat panel + 13 topic chips | `FloatingRobot.tsx`, `LLMChatPanel.tsx` | `cube-chat.js` | CDP |
| Country/genre/top/trending/404 routes | pages | `cube-router.js`, `cube-home.js` | CDP |
| New: real 10-band EQ + presets | — | `cube-eq-panel.js`, `cube-audio-engine.js` | CDP + audio |
| New: exciter/enhancer realtime | — | `cube-exciter.js` in audio engine | unit + CDP |
| New: real color-music visualizer cube grid | — | `cube-visualizer.js` | CDP + audio |
| New: smart server-side AI chat (Kilo free models) | — | `cube-chat.js`, `cube-ai-kilo.rs` | mock + CDP |
| New: full browser persistence (`radioflow.v2.*`) | partial | `cube-storage.js`, `cube-state.js` | CDP reload tests |

## Verification status (2026-12-21)

All rows above implemented and covered by 415 Rust tests + 489 native CDP checks
(0 failed). Screenshots on desktop/tablet/mobile committed in `artifacts/screenshots/`.
Persistence proven across reload: current station, volume, EQ panel, chat history,
drafts and settings; `localStorage` keys `radioflow.v2.state` (+ `radioflow.v2.scroll`).
YouTube enhancer adapter delivered under `extension/youtube/` with 17 contract tests.
