/* 🧊 CUBE: home-view | 📅 2026-12-21 | 🎯 centered title, recent strip, filters, station grid and scroll sentinel */
import { createStationTile } from './cube-station-tile.js';
import { cleanStationName, shortenCountryName } from './cube-format.js';

export function buildShell(root, route, handlers) {
  root.innerHTML = '';
  const recentSlot = document.createElement('div'); recentSlot.id = 'rf-recent-slot';
  const head = document.createElement('div'); head.className = 'rf-page-head';
  const title = document.createElement('h2'); title.className = 'rf-section-title'; title.id = 'rf-page-title'; title.textContent = route.title;
  head.appendChild(title);
  const chips = document.createElement('div'); chips.className = 'rf-filters'; chips.id = 'rf-filter-chips'; chips.hidden = true;
  const grid = document.createElement('div'); grid.className = 'rf-grid'; grid.id = 'rf-grid'; grid.setAttribute('aria-live', 'polite');
  const sentinel = document.createElement('div'); sentinel.className = 'rf-sentinel'; sentinel.id = 'rf-sentinel'; sentinel.setAttribute('aria-hidden', 'true'); sentinel.hidden = true;
  root.append(recentSlot, head, chips, grid, sentinel);
  return { title, chips, recentSlot, grid, sentinel, handlers };
}

export function paintChips(box, route, state, actions) {
  if (!box) return;
  box.innerHTML = '';
  const add = (text, clear) => {
    const pill = document.createElement('span'); pill.className = 'rf-pill';
    const label = document.createElement('span'); label.textContent = text; pill.appendChild(label);
    const x = document.createElement('button'); x.type = 'button'; x.setAttribute('aria-label', `Clear ${text}`); x.textContent = '×'; x.addEventListener('click', clear); pill.appendChild(x);
    box.appendChild(pill);
  };
  if (route.tag) add(`Genre: ${cleanStationName(route.tag)}`, () => actions.navigate('/'));
  if (route.country) add(`Country: ${shortenCountryName(route.country)}`, () => actions.navigate('/'));
  if (route.mode === 'top') add('Top Stations', () => actions.navigate('/'));
  if (route.mode === 'trending') add('Trending', () => actions.navigate('/'));
  box.hidden = box.children.length === 0;
}

export function paintGrid(grid, { items, loading, error, onRetry }) {
  if (!grid) return;
  grid.innerHTML = '';
  if (loading && !items.length) {
    for (let i = 0; i < 8; i += 1) { const sk = document.createElement('div'); sk.className = 'rf-skeleton'; sk.setAttribute('aria-hidden', 'true'); grid.appendChild(sk); }
    return;
  }
  if (error && !items.length) {
    const empty = document.createElement('div'); empty.className = 'rf-empty'; empty.style.gridColumn = '1 / -1';
    const h = document.createElement('h2'); h.textContent = 'No stations found';
    const p = document.createElement('p'); p.textContent = 'Radio Browser is not responding right now. Please try again.';
    const retry = document.createElement('button'); retry.type = 'button'; retry.className = 'rf-btn'; retry.textContent = 'Try again'; retry.addEventListener('click', onRetry);
    empty.append(h, p, retry); grid.appendChild(empty); return;
  }
  if (!items.length) {
    const empty = document.createElement('div'); empty.className = 'rf-empty'; empty.style.gridColumn = '1 / -1';
    const h = document.createElement('h2'); h.textContent = 'No stations found';
    const p = document.createElement('p'); p.textContent = 'Try adjusting your search or filter.';
    empty.append(h, p); grid.appendChild(empty); return;
  }
  for (const station of items) grid.appendChild(createStationTile(station, { queue: items }));
}
