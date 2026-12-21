/* 🧊 CUBE: home | 📅 2026-12-21 | 🎯 explorer controller: classic layout, cached API, endless scroll via events */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getStations } from './cube-api.js';
import { parseRoute } from './cube-home-route.js';
import { buildShell, paintChips, paintGrid } from './cube-home-view.js';
import { renderRecentStrip } from './cube-recent.js';
import { renderFavoritesPage } from './cube-favorites.js';
const LIMIT = 24;
const el = { root: null, title: null, chips: null, recent: null, grid: null, sentinel: null };
let route = null; let items = []; let lastBatch = 0; let loading = false; let error = '';
let abort = null; let fetched = new Set(); let gridSig = ''; let observer = null;
function baseQuery() {
  return { tag: route.tag || undefined, country: route.country || undefined, mode: route.mode !== 'default' ? route.mode : undefined, limit: LIMIT };
}
const cacheKey = () => JSON.stringify(baseQuery());
function paintSentinel() { if (el.sentinel) el.sentinel.hidden = !(route && route.kind === 'home' && lastBatch >= LIMIT && !loading); }
function paintAll() {
  const state = getState();
  paintChips(el.chips, route, state, { navigate: (path) => emit('rf:navigate', { path }) });
  if (el.recent) renderRecentStrip(el.recent, state);
  paintSentinel();
  const sig = state.route + '|' + cacheKey() + '|' + items.map((s) => s.id).join(',') + '|' + (state.currentStation ? state.currentStation.id : '') + '|' + state.favorites.map((s) => s.id).join(',');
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
  if (!route || route.kind !== 'home') return;
  if (append && (loading || lastBatch < LIMIT)) return;
  const key = cacheKey();
  if (!append) {
    const state = getState();
    items = state.stationsCache && state.stationsCache.key === key && Array.isArray(state.stationsCache.items) ? state.stationsCache.items : [];
    lastBatch = items.length >= LIMIT ? LIMIT : items.length;
    error = '';
    if (fetched.has(key)) { loading = false; paintAll(); return; }
    loading = true; paintAll();
  } else { loading = true; paintSentinel(); }
  if (abort) abort.abort();
  const controller = new AbortController(); abort = controller;
  try {
    const data = await getStations({ ...baseQuery(), offset: append ? items.length : 0 }, controller.signal);
    if (controller !== abort || cacheKey() !== key) return;
    const batch = data.stations || [];
    items = append ? [...items, ...batch] : batch;
    lastBatch = batch.length; loading = false; error = ''; fetched.add(key);
    if (cacheKey() === key) dispatch({ stationsCache: { key, items, offset: items.length } });
    paintAll();
  } catch (err) {
    if ((err && err.name === 'AbortError') || controller !== abort) return;
    loading = false; error = err.message || 'network error';
    emit('rf:toast', { message: 'Could not load stations. Please try again.', kind: 'error' });
    paintAll();
  }
}
function renderRoute(path) {
  if (!el.root) return;
  route = parseRoute(path); items = []; lastBatch = 0; loading = false; error = ''; gridSig = '';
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
