/* 🧊 CUBE: main | 📅 2026-12-21 | 🎯 composition root: initialize UI cubes once, expose read-only debug hooks */
import { on, emit } from './cubes/cube-events.js';
import { getState } from './cubes/cube-state.js';
import { audioDebug } from './cubes/cube-audio-engine.js';
import { initNotifications } from './cubes/cube-notifications.js';
import { initFps } from './cubes/cube-fps.js';
import { initPlayerUi } from './cubes/cube-player-ui.js';
import { initPlayer } from './cubes/cube-player.js';
import { initRecorder } from './cubes/cube-recorder.js';
import { initEqPanel } from './cubes/cube-eq-panel.js';
import { initVisualizer } from './cubes/cube-visualizer.js';
import { initVisualizerDock } from './cubes/cube-visualizer-dock.js';
import { initNowPlaying } from './cubes/cube-now-playing.js';
import { initHeader } from './cubes/cube-header.js';
import { initFixedControls } from './cubes/cube-fixed-controls.js';
import { initDialogs } from './cubes/cube-dialogs.js';
import { initSelectDialogs } from './cubes/cube-select-dialogs.js';
import { initSearchOverlay } from './cubes/cube-search-overlay.js';
import { initGuide } from './cubes/cube-guide.js';
import { initHome } from './cubes/cube-home.js';
import { initChat } from './cubes/cube-chat.js';
import { initRouter } from './cubes/cube-router.js';
import { initAudioCenter } from './cubes/cube-audio-center.js';
import { initScrollButtons } from './cubes/cube-scroll-buttons.js';
import { initViewFollow } from './cubes/cube-view-follow.js';

function boot() {
  initNotifications();
  initFps();
  initPlayerUi();
  initPlayer();
  initRecorder();
  initEqPanel();
  initVisualizer();
  initVisualizerDock();
  initNowPlaying();
  initHeader();
  initFixedControls();
  initDialogs();
  initSelectDialogs();
  initSearchOverlay();
  initGuide();
  initHome();
  initChat();
  initAudioCenter();
  initScrollButtons();
  initViewFollow();
  on('click', (event) => {
    const target = event.target.closest('[data-rf-action="search-open"]');
    if (target) { event.preventDefault(); emit('rf:open-search'); }
  });
  initRouter();
  window.__radioflow = { getState, audioDebug, version: '0.2.0' };
  if ('serviceWorker' in navigator) {
    window.addEventListener('load', () => { navigator.serviceWorker.register('/sw.js').catch(() => {}); }, { once: true });
  }
}
if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot, { once: true });
else boot();
