/* 🧊 CUBE: guide | 📅 2026-12-21 | 🎯 onboarding modal from old ProjectGuide, English, no outside-click close */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { safeText } from './cube-format.js';

let root = null;
const SECTIONS = [
  ['Explore radio', ['Use the station cubes on Home. Click a card to play, or press Enter on a focused cube.', 'Genres and Countries open searchable pickers. Top Vote and Trending live in the header.', 'Search filters by station name; chips show active filters and let you clear them.']],
  ['Favorites & recent', ['The star on any cube saves a station locally. Favorites survive reloads and restarts.', 'The Recent strip keeps the last 8 stations you played.', 'Open /favorites from the header or toolbar.']],
  ['Player & recording', ['The bottom bar always shows the current station, play/pause, previous/next, retry and volume.', 'Press the red ● button to record the live stream to a WebM file. Press it again to stop and download.', 'Recording is local and user-initiated; metadata appears in Settings.']],
  ['Sound Lab', ['Hero button or EQ button opens 10 bands: 31 Hz to 16 kHz, curated presets and custom curve.', 'Exciter adds harmonic air; Bass Boost lifts low shelf; Maximizer evens loudness.', 'Every sound tweak is saved in this browser and restored on reload.']],
  ['Color music', ['The hero canvas uses real FFT data from the playing stream — never fake animation.', 'Click the canvas to cycle Cubes, Bars and Wave modes. Change palette in Settings.', 'Idle shows a calm grid; playing shows real bands and peak markers.']],
  ['Smart AI chat', ['Click AI Chat or the floating ✦ robot. Ask for a station, genre, mood or sound preset.', 'The server uses free Kilo models with station tools and falls back to a deterministic router when offline.', 'Chat history, draft and quick topic chips persist in this browser.']],
  ['Search & keyboard', ['Search overlay: type, use ↑/↓ to move, Enter to play, Esc to close.', 'Ctrl+Shift+F toggles the FPS overlay. Tab focuses visible controls with clear outlines.', 'Text selection is disabled everywhere except inputs and textareas, like the original site.']],
  ['Persistence', ['Everything you change is stored under radioflow.v2.* in localStorage on every event.', 'Reload restores station, queue, volume, EQ, enhancer, chat, favorites, recent, filters and settings.', 'Reset all browser data is available in Settings.']],
];
function openGuide() {
  if (!root) return;
  root.innerHTML = '';
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = 'guide';
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true'); card.setAttribute('aria-label', 'RadioFlow guide');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = 'Radial guide to RadioFlow';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close guide'); x.textContent = '×'; x.addEventListener('click', closeGuide);
  head.append(title, x); card.appendChild(head);
  for (const [sectionTitle, lines] of SECTIONS) {
    const sec = document.createElement('section'); sec.className = 'rf-guide-section';
    const h = document.createElement('h3'); h.textContent = sectionTitle;
    const ul = document.createElement('ul');
    for (const line of lines) { const li = document.createElement('li'); li.textContent = safeText(line, 400); ul.appendChild(li); }
    sec.append(h, ul); card.appendChild(sec);
  }
  const close = document.createElement('button'); close.type = 'button'; close.className = 'rf-btn rf-btn-accent'; close.textContent = 'Start exploring'; close.style.marginTop = '12px'; close.addEventListener('click', closeGuide); card.appendChild(close);
  modal.appendChild(card);
  modal.addEventListener('click', (event) => { if (event.target === modal) event.preventDefault(); /* N013: outside click must not close */ });
  root.appendChild(modal);
  dispatch({ settings: { guideSeen: true } });
}
function closeGuide() {
  if (root) root.innerHTML = '';
  if (location.pathname === '/guide') emit('rf:navigate', { path: '/' });
}
export function initGuide() {
  root = document.getElementById('rf-guide-root');
  on('rf:open-guide', openGuide);
  on('rf:route', (event) => { if (event.detail && event.detail.path === '/guide') openGuide(); });
  on('keydown', (event) => { if (event.key === 'Escape' && root && root.querySelector('[data-modal="guide"]')) closeGuide(); });
}
