/* 🧊 CUBE: fixed-controls | 📅 2026-12-21 | 🎯 classic seven-tool bar in cube tiles: random, genres, country, chat, search, favorites, volume */
import { emit } from './cube-events.js';
import { icon } from './cube-icons.js';

const TOOLS = [
  ['random', 'shuffle', 'Random'], ['genres', 'tag', 'Genres'], ['countries', 'globe', 'Country'],
  ['chat', 'bot', 'AI Chat'], ['search', 'search', 'Search'], ['favorites', 'star', 'Favorites'], ['volume', 'volume', 'Volume'],
];

export function initFixedControls() {
  const root = document.getElementById('rf-fixed-controls');
  if (!root) return;
  root.innerHTML = '';
  for (const [action, iconName, label] of TOOLS) {
    const btn = document.createElement('button');
    btn.type = 'button'; btn.className = 'rf-tool'; btn.dataset.fixedAction = action; btn.setAttribute('aria-label', label);
    if (action === 'favorites') btn.dataset.link = '/favorites';
    if (action === 'chat') btn.dataset.hot = 'true';
    btn.append(icon(iconName, 20), Object.assign(document.createElement('span'), { textContent: label }));
    root.appendChild(btn);
  }
  root.addEventListener('click', (event) => {
    const btn = event.target.closest('[data-fixed-action]');
    if (!btn) return;
    const action = btn.dataset.fixedAction;
    if (action === 'favorites') return;
    event.preventDefault();
    if (action === 'random') emit('rf:random-station');
    else if (action === 'genres' || action === 'countries') emit('rf:open-dialog', { name: action });
    else if (action === 'chat') emit('rf:chat-toggle');
    else if (action === 'search') emit('rf:open-search');
    else if (action === 'volume') emit('rf:open-dialog', { name: 'volume' });
  });
}
