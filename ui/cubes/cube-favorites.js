/* 🧊 CUBE: favorites | 📅 2026-12-21 | 🎯 local favorites page; no account, full persistence */
import { createStationTile } from './cube-station-tile.js';

export function renderFavoritesPage(container, state) {
  container.innerHTML = '';
  const head = document.createElement('div'); head.className = 'rf-section-head';
  const left = document.createElement('div');
  const title = document.createElement('h2'); title.className = 'rf-section-title'; title.textContent = 'Favorites';
  const sub = document.createElement('p'); sub.className = 'rf-section-sub'; sub.textContent = `${state.favorites.length} saved stations · stored in this browser forever`;
  left.append(title, sub); head.appendChild(left);
  const back = document.createElement('button'); back.type = 'button'; back.className = 'rf-btn'; back.dataset.route = '/'; back.textContent = 'Back to radio'; head.appendChild(back);
  container.appendChild(head);
  if (!state.favorites.length) {
    const empty = document.createElement('div'); empty.className = 'rf-empty';
    const p = document.createElement('p'); p.textContent = 'No favorites yet. Tap the star on any station cube and it will stay here, even after a reload.';
    empty.appendChild(p); container.appendChild(empty); return;
  }
  const grid = document.createElement('div'); grid.className = 'rf-grid'; grid.id = 'rf-grid';
  const queue = state.favorites;
  for (const station of state.favorites) grid.appendChild(createStationTile(station, { queue }));
  container.appendChild(grid);
}
