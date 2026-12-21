/* 🧊 CUBE: home | 📅 2026-12-21 | 🎯 explorer controller: route render, cached fetch, coalesced search, random, events */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getStations } from './cube-api.js';
import { parseRoute } from './cube-home-route.js';
import { buildShell, paintChips, paintGrid, paintLoadMore } from './cube-home-view.js';
import { renderRecentStrip } from './cube-recent.js';
import { renderFavoritesPage } from './cube-favorites.js';

const LIMIT = 24;
const el = { root: null, input: null, chips: null, recent: null, grid: null, more: null };
let route = null; let items = []; let lastBatch = 0; let loading = false; let error = '';
let abort = null; let reloadRaf = 0; let fetched = new Set(); let gridSig = '';

function baseQuery() {
  const state = getState();
  return { q: (state.search || '').trim() || undefined, tag: route.tag || undefined, country: route.country || undefined, mode: route.mode !== 'default' ? route.mode : undefined, limit: LIMIT };
}
const cacheKey = () => JSON.stringify(baseQuery());
function paintAll() {
  const state = getState();
  if (el.input && document.activeElement !== el.input) el.input.value = state.search || '';
  paintChips(el.chips, route, state, { navigate: (path) => emit('rf:navigate', { path }), clearSearch: () => { dispatch({ search: '' }); if (el.input) el.input.value = ''; scheduleReload(); } });
  if (el.recent) renderRecentStrip(el.recent, state);
  paintLoadMore(el.more, loading, lastBatch, LIMIT);
  const sig = state.route + '|' + cacheKey() + '|' + items.map((s) => s.id).join(',') + '|' + (state.currentStation ? state.currentStation.id : '') + '|' + state.favorites.map((s) => s.id).join(',');
  if (sig !== gridSig) { paintGrid(el.grid, { items, loading, error, onRetry: () => load(false) }); gridSig = sig; }
}
function scheduleReload() {
  if (reloadRaf) return;
  reloadRaf = requestAnimationFrame(() => { reloadRaf = 0; load(false); });
}
async function load(append) {
  if (!route || route.kind !== 'home') return;
  const key = cacheKey();
  if (!append) {
    const state = getState();
    items = state.stationsCache && state.stationsCache.key === key && Array.isArray(state.stationsCache.items) ? state.stationsCache.items : [];
    lastBatch = items.length >= LIMIT ? LIMIT : 0;
    error = '';
    if (fetched.has(key)) { loading = false; paintAll(); return; }
    loading = true; paintAll();
  } else { loading = true; paintAll(); }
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
    emit('rf:toast', { message: `Catalogue error: ${error}`, kind: 'error' });
    paintAll();
  }
}
function renderRoute(path) {
  if (!el.root) return;
  route = parseRoute(path); items = []; lastBatch = 0; loading = false; error = ''; gridSig = '';
  if (abort) { abort.abort(); abort = null; }
  if (route.kind === 'favorites') { renderFavoritesPage(el.root, getState()); return; }
  if (route.kind === 'notfound') {
    el.root.innerHTML = ''; const empty = document.createElement('div'); empty.className = 'rf-empty';
    const h = document.createElement('h2'); h.textContent = '404 — this cube does not exist';
    const p = document.createElement('p'); p.textContent = 'The page you requested was not found.';
    const back = document.createElement('button'); back.type = 'button'; back.className = 'rf-btn'; back.dataset.route = '/'; back.textContent = 'Back to radio';
    empty.append(h, p, back); el.root.appendChild(empty); return;
  }
  const refs = buildShell(el.root, route, { onDialog: (name) => emit('rf:open-dialog', { name }), onSearch: (value) => { dispatch({ search: value }); scheduleReload(); }, onLoadMore: () => load(true) });
  Object.assign(el, refs);
  load(false);
}
export function initHome() {
  el.root = document.getElementById('rf-home-root'); if (!el.root) return;
  on('rf:route', (event) => { el.input = null; el.grid = null; el.more = null; renderRoute((event.detail && event.detail.path) || '/'); });
  on('rf:random-station', async () => {
    const state = getState();
    const pool = state.stationsCache.items && state.stationsCache.items.length ? state.stationsCache.items : state.queue;
    if (pool && pool.length) { emit('rf:play-station', { station: pool[Math.floor(Math.random() * pool.length)], queue: pool }); return; }
    try {
      const data = await getStations({ mode: 'random', limit: 12 }); const list = data.stations || [];
      if (!list.length) { emit('rf:toast', { message: 'No stations available for random play', kind: 'error' }); return; }
      emit('rf:play-station', { station: list[0], queue: list });
    } catch (err) { emit('rf:toast', { message: `Random station failed: ${err.message}`, kind: 'error' }); }
  });
  subscribe(() => {
    if (!route) return;
    if (route.kind === 'favorites') { renderFavoritesPage(el.root, getState()); return; }
    if (route.kind !== 'home') return;
    paintAll();
  });
}
