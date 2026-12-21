/* 🧊 CUBE: fixed-controls | 📅 2026-12-21 | 🎯 toolbar: random, genres, countries, chat, search, favorites, volume, sound */
import { emit } from './cube-events.js';

const TOOLS = [
  ['random', '⚡', 'Random'], ['genres', '♯', 'Genres'], ['countries', '◎', 'Countries'],
  ['chat', '✦', 'AI Chat'], ['search', '⌕', 'Search'], ['favorites', '★', 'Favorites'],
  ['sound', '≋', 'Sound Lab'], ['volume', '◉', 'Volume'],
];

export function initFixedControls() {
  const root = document.getElementById('rf-fixed-controls');
  if (!root) return;
  root.innerHTML = '';
  for (const [action, icon, label] of TOOLS) {
    const btn = document.createElement('button');
    btn.type = 'button'; btn.className = 'rf-tool'; btn.dataset.fixedAction = action;
    if (action === 'favorites') btn.dataset.link = '/favorites';
    if (action === 'chat') btn.dataset.hot = 'true';
    const ico = document.createElement('span'); ico.setAttribute('aria-hidden', 'true'); ico.textContent = icon;
    const text = document.createElement('span'); text.textContent = label;
    btn.append(ico, text); root.appendChild(btn);
  }
  root.addEventListener('click', (event) => {
    const btn = event.target.closest('[data-fixed-action]');
    if (!btn) return;
    const action = btn.dataset.fixedAction;
    if (action === 'favorites') return; // router handles data-link
    event.preventDefault();
    if (action === 'random') emit('rf:random-station');
    else if (action === 'genres' || action === 'countries') emit('rf:open-dialog', { name: action });
    else if (action === 'chat') emit('rf:chat-toggle');
    else if (action === 'search') emit('rf:open-search');
    else if (action === 'sound') emit('rf:eq-toggle');
    else if (action === 'volume') emit('rf:open-dialog', { name: 'volume' });
  });
}
