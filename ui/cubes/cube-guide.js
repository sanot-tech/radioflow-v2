/* 🧊 CUBE: guide | 📅 2026-12-21 | 🎯 simple user guide; polished cards, no marketing blocks, outside click blocked */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { safeText } from './cube-format.js';

let root = null;
const SECTIONS = [
  ['Finding stations', ['Use the cards on the home page to browse live radio. Scroll down and more stations load automatically.', 'Genres and Country open complete lists from Radio Browser with instant search.', 'Top Stations and Trending are in the top bar; Favorites is the star button.']],
  ['Playing radio', ['Press Play on any station card. The bottom bar shows what is playing and lets you pause, skip and change volume.', 'Use the up and down buttons on the right side to move quickly through the page.', 'If a stream drops, RadioFlow reconnects automatically. If a station stays unavailable, it moves on to the next one.']],
  ['Now Playing and Equalizer', ['When a station is playing, the Now Playing block appears with its artwork, details and live color music.', 'Press Equalizer to open the 10-band equalizer, presets, Exciter, Bass boost and Loudness maximizer inside the same block.', 'Every sound change is saved on this device.']],
  ['Audio Center', ['Press Audio Center for a full-screen view with the station name, a large color visualizer and the equalizer together.', 'Change visualizer styles and colors in Settings. There are eight styles, from blocks to particles and rings.', 'When the top visualizer scrolls out of view, a mirror copy appears in the bottom player bar.']],
  ['Favorites and recent', ['Press the star on a station card to save it. Favorites stay on this device across reloads.', 'The Recently played strip keeps the last eight stations you opened.']],
  ['AI assistant', ['Press AI Chat or the floating button to ask for a station, genre or mood in plain words.', 'You can also ask it to change the equalizer preset or open Favorites.', 'Your chat history and draft are saved on this device.']],
  ['Search and recording', ['Search opens instant results. Use the arrow keys to pick a station and Enter to play it.', 'Record starts a WebM recording of the current station and downloads it when you press it again.']],
  ['Your data', ['Everything you change — station, volume, equalizer, favorites, chat, settings and scroll positions — stays in this browser.', 'Use Settings to reset all saved data whenever you want.']],
];
function openGuide() {
  if (!root) return;
  root.innerHTML = '';
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = 'guide';
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true'); card.setAttribute('aria-label', 'How to use RadioFlow');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = 'How to use RadioFlow';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close guide'); x.textContent = '×'; x.addEventListener('click', closeGuide);
  head.append(title, x); card.appendChild(head);
  for (const [sectionTitle, lines] of SECTIONS) {
    const sec = document.createElement('section'); sec.className = 'rf-guide-section';
    sec.appendChild(Object.assign(document.createElement('h3'), { textContent: sectionTitle }));
    const ul = document.createElement('ul');
    for (const line of lines) ul.appendChild(Object.assign(document.createElement('li'), { textContent: safeText(line, 400) }));
    sec.appendChild(ul); card.appendChild(sec);
  }
  const close = document.createElement('button'); close.type = 'button'; close.className = 'rf-btn rf-btn-accent'; close.textContent = 'Start listening'; close.style.marginTop = '12px'; close.addEventListener('click', closeGuide); card.appendChild(close);
  modal.appendChild(card);
  modal.addEventListener('click', (event) => { if (event.target === modal) event.preventDefault(); /* outside click does not close */ });
  root.appendChild(modal);
  dispatch({ settings: { guideSeen: true } });
}
function closeGuide() { if (root) root.innerHTML = ''; if (location.pathname === '/guide') emit('rf:navigate', { path: '/' }); }
export function initGuide() {
  root = document.getElementById('rf-guide-root');
  on('rf:open-guide', openGuide);
  on('rf:route', (event) => { if (event.detail && event.detail.path === '/guide') openGuide(); });
  on('keydown', (event) => { if (event.key === 'Escape' && root && root.querySelector('[data-modal="guide"]')) closeGuide(); });
}
