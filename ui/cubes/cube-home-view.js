/* 🧊 CUBE: home-view | 📅 2026-12-21 | 🎯 DOM for explorer shell, filter chips, station grid and load-more */
import { createStationTile } from './cube-station-tile.js';
import { cleanStationName, shortenCountryName } from './cube-format.js';

export function buildShell(root, route, handlers) {
  root.innerHTML = '';
  const head = document.createElement('div'); head.className = 'rf-section-head';
  const left = document.createElement('div');
  const title = document.createElement('h2'); title.className = 'rf-section-title'; title.textContent = route.title;
  const sub = document.createElement('p'); sub.className = 'rf-section-sub'; sub.textContent = route.sub;
  left.append(title, sub);
  const actions = document.createElement('div'); actions.className = 'rf-filters';
  for (const [name, label] of [['genres', 'Genres'], ['countries', 'Countries']]) {
    const b = document.createElement('button'); b.type = 'button'; b.className = 'rf-btn'; b.textContent = label;
    b.addEventListener('click', () => handlers.onDialog(name)); actions.appendChild(b);
  }
  head.append(left, actions);
  const searchRow = document.createElement('div'); searchRow.className = 'rf-search-row';
  const field = document.createElement('div'); field.className = 'rf-search-field';
  const ico = document.createElement('span'); ico.className = 'rf-search-icon'; ico.setAttribute('aria-hidden', 'true'); ico.textContent = '⌕';
  const input = document.createElement('input'); input.className = 'rf-input'; input.id = 'rf-search-input'; input.type = 'search'; input.placeholder = 'Search stations by name…'; input.setAttribute('aria-label', 'Search stations');
  input.addEventListener('input', () => handlers.onSearch(input.value));
  field.append(ico, input); searchRow.appendChild(field);
  const chips = document.createElement('div'); chips.className = 'rf-filters'; chips.id = 'rf-filter-chips';
  const recentSlot = document.createElement('div'); recentSlot.id = 'rf-recent-slot';
  const grid = document.createElement('div'); grid.className = 'rf-grid'; grid.id = 'rf-grid'; grid.setAttribute('aria-live', 'polite');
  const more = document.createElement('button'); more.type = 'button'; more.className = 'rf-btn rf-load-more'; more.id = 'rf-load-more'; more.hidden = true; more.textContent = 'Load more stations';
  more.addEventListener('click', () => handlers.onLoadMore());
  root.append(head, searchRow, chips, recentSlot, grid, more);
  return { input, chips, recentSlot, grid, more };
}

export function paintChips(box, route, state, actions) {
  if (!box) return;
  box.innerHTML = '';
  const add = (text, clear) => {
    const pill = document.createElement('span'); pill.className = 'rf-pill';
    const label = document.createElement('span'); label.textContent = text; pill.appendChild(label);
    if (clear) { const x = document.createElement('button'); x.type = 'button'; x.setAttribute('aria-label', `Clear ${text}`); x.textContent = '×'; x.addEventListener('click', clear); pill.appendChild(x); }
    box.appendChild(pill);
  };
  if (route.tag) add(`Genre: ${cleanStationName(route.tag)}`, () => actions.navigate('/'));
  if (route.country) add(`Country: ${shortenCountryName(route.country)}`, () => actions.navigate('/'));
  if (route.mode && route.mode !== 'default') add(route.mode === 'top' ? 'Mode: Top Vote' : 'Mode: Trending', () => actions.navigate('/'));
  if (state.search && state.search.trim()) add(`Search: ${state.search.trim()}`, actions.clearSearch);
  if (!box.children.length) { const hint = document.createElement('span'); hint.className = 'rf-muted'; hint.style.fontSize = '12px'; hint.textContent = 'No filters — showing live radio from all over the world.'; box.appendChild(hint); }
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
    const p = document.createElement('p'); p.textContent = `Could not load stations: ${error}`;
    const retry = document.createElement('button'); retry.type = 'button'; retry.className = 'rf-btn'; retry.style.marginTop = '10px'; retry.textContent = 'Retry'; retry.addEventListener('click', onRetry);
    empty.append(p, retry); grid.appendChild(empty); return;
  }
  if (!items.length) {
    const empty = document.createElement('div'); empty.className = 'rf-empty'; empty.style.gridColumn = '1 / -1';
    const p = document.createElement('p'); p.textContent = 'No stations match these filters. Try another search or clear the filter.';
    empty.appendChild(p); grid.appendChild(empty); return;
  }
  for (const station of items) grid.appendChild(createStationTile(station, { queue: items }));
}

export function paintLoadMore(more, loading, lastBatch, limit) {
  if (!more) return;
  more.hidden = lastBatch < limit;
  more.disabled = loading;
  more.textContent = loading ? 'Loading more…' : 'Load more stations';
}
