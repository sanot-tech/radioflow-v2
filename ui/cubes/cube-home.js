/* 🧊 CUBE: home | 📅 2026-12-21 | 🎯 explorer controller: random popular home, cursor paging, endless scroll via events */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getStations } from './cube-api.js';
import { parseRoute } from './cube-home-route.js';
import { buildShell, paintChips, paintGrid } from './cube-home-view.js';
import { renderRecentStrip } from './cube-recent.js';
import { renderFavoritesPage } from './cube-favorites.js';
import { baseQuery, cacheKey, isRandomHome, mergeStations, randomPopularOffset, readPageMeta } from './cube-home-pager.js';

const el = { root: null, title: null, chips: null, recent: null, grid: null, sentinel: null };
let route = null; let items = []; let loading = false; let error = '';
let abort = null; let gridSig = ''; let observer = null;
let nextOffset = 0; let hasMore = true;

const queryFor = (offset) => ({ ...baseQuery(route), offset });
function paintSentinel() { if (el.sentinel) el.sentinel.hidden = !(route && route.kind === 'home' && hasMore && !loading); }
function paintAll() {
  const state = getState();
  paintChips(el.chips, route, state, { navigate: (path) => emit('rf:navigate', { path }) });
  if (el.recent) renderRecentStrip(el.recent, state);
  paintSentinel();
  const sig = state.route + '|' + cacheKey(baseQuery(route)) + '|' + items.map((s) => s.id).join(',') + '|' + (state.currentStation ? state.currentStation.id : '') + '|' + state.favorites.map((s) => s.id).join(',');
  if (sig !== gridSig) { paintGrid(el.grid, { items, loading, error, onRetry: () => load(false) }); gridSig = sig; }
}
function closeObserver() { if (observer) { observer.disconnect(); observer = null; } }
function watchSentinel() {
  closeObserver();
  if (!el.sentinel || typeof IntersectionObserver !== 'function') return;
  observer = new IntersectionObserver((entries) => { for (const entry of entries) if (entry.isIntersecting) load(true); }, { rootMargin: '600px 0px' });
  observer.observe(el.sentinel);
}
async function load(append) {
  if (!route || route.kind !== 'home' || loading || (append && !hasMore)) return;
  const offset = append ? nextOffset : route.startOffset;
  const key = cacheKey(baseQuery(route));
  if (!append) { items = []; error = ''; nextOffset = offset; hasMore = true; }
  loading = true; paintAll();
  if (abort) abort.abort();
  const controller = new AbortController(); abort = controller;
  try {
    const data = await getStations(queryFor(offset), controller.signal);
    if (controller !== abort || route === null) return;
    const batch = data.stations || [];
    items = append ? mergeStations(items, batch) : mergeStations([], batch);
    const meta = readPageMeta(data, offset, batch.length);
    nextOffset = meta.nextOffset; hasMore = meta.hasMore; loading = false; error = '';
    dispatch({ stationsCache: { key, items, offset: nextOffset, nextOffset, hasMore } });
    paintAll();
    if (hasMore) watchSentinel();
  } catch (err) {
    if ((err && err.name === 'AbortError') || controller !== abort) return;
    loading = false; error = err.message || 'network error';
    emit('rf:toast', { message: 'Could not load stations. Please try again.', kind: 'error' });
    paintAll();
  }
}
function renderRoute(path) {
  if (!el.root) return;
  route = parseRoute(path); items = []; loading = false; error = ''; gridSig = ''; hasMore = true;
  route.startOffset = isRandomHome(route) ? randomPopularOffset() : 0; nextOffset = route.startOffset;
  if (abort) { abort.abort(); abort = null; }
  closeObserver();
  if (route.kind === 'favorites') { renderFavoritesPage(el.root, getState()); return; }
  if (route.kind === 'notfound') {
    el.root.innerHTML = '';
    const empty = document.createElement('div'); empty.className = 'rf-empty';
    const h = document.createElement('h2'); h.textContent = 'Page not found';
    const p = document.createElement('p'); p.textContent = 'The page you requested does not exist.';
    const back = document.createElement('button'); back.type = 'button'; back.className = 'rf-btn'; back.dataset.route = '/'; back.textContent = 'Back to radio';
    empty.append(h, p, back); el.root.appendChild(empty); return;
  }
  Object.assign(el, buildShell(el.root, route, {})); watchSentinel(); load(false);
}
export function initHome() {
  el.root = document.getElementById('rf-home-root'); if (!el.root) return;
  on('rf:route', (event) => {
    el.title = null; el.chips = null; el.recent = null; el.grid = null; el.sentinel = null;
    renderRoute((event.detail && event.detail.path) || '/');
  });
  on('rf:random-station', async () => {
    const state = getState();
    const pool = state.stationsCache.items && state.stationsCache.items.length ? state.stationsCache.items : state.queue;
    if (pool && pool.length) { emit('rf:play-station', { station: pool[Math.floor(Math.random() * pool.length)], queue: pool }); return; }
    try {
      const data = await getStations({ mode: 'random', limit: 12 }); const list = data.stations || [];
      if (!list.length) { emit('rf:toast', { message: 'No stations available right now.', kind: 'error' }); return; }
      emit('rf:play-station', { station: list[0], queue: list });
    } catch { emit('rf:toast', { message: 'Could not find a random station. Please try again.', kind: 'error' }); }
  });
  subscribe(() => {
    if (!route) return;
    if (route.kind === 'favorites') { renderFavoritesPage(el.root, getState()); return; }
    if (route.kind !== 'home') return;
    paintAll();
  });
}
