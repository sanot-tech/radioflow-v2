/* 🧊 CUBE: search-overlay | 📅 2026-12-21 | 🎯 instant search modal: focus on event, arrows/Enter/Esc, top 10, persisted query */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getStations } from './cube-api.js';
import { cleanStationName, shortenCountryName, safeText } from './cube-format.js';

let root = null;
let open = false;
let results = [];
let active = 0;
let abort = null;
let raf = 0;
let card = null;
let input = null;
let list = null;
let hint = null;

function paintResults() {
  if (!list) return;
  list.innerHTML = '';
  if (!open) return;
  if (!getState().searchOverlay.query.trim()) {
    hint.textContent = 'Type to search stations by name';
    const hist = getState().searchOverlay.history || [];
    for (const term of hist.slice(0, 8)) {
      const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-search-item'; btn.textContent = term;
      btn.addEventListener('click', () => { input.value = term; dispatch({ searchOverlay: { query: term } }); schedule(); });
      list.appendChild(btn);
    }
    return;
  }
  if (!results.length) { hint.textContent = 'No stations found. Try a different search.'; return; }
  hint.textContent = results.length >= 10 ? 'Showing top 10 results' : `${results.length} results`;
  results.forEach((station, i) => {
    const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-search-item'; btn.dataset.active = String(i === active);
    const left = document.createElement('span'); left.textContent = cleanStationName(station.name);
    const right = document.createElement('span'); right.className = 'rf-muted'; right.style.fontSize = '11px'; right.textContent = `${safeText(station.genre, 24)} · ${shortenCountryName(station.country)}`;
    btn.append(left, right);
    btn.addEventListener('click', () => choose(station));
    list.appendChild(btn);
  });
}
function choose(station) {
  const term = getState().searchOverlay.query.trim();
  const history = term ? [term, ...(getState().searchOverlay.history || []).filter((t) => t !== term)].slice(0, 10) : getState().searchOverlay.history;
  dispatch({ searchOverlay: { history } });
  close();
  if (station) emit('rf:play-station', { station, queue: results.length ? results : [station] });
}
function close() { open = false; if (abort) abort.abort(); if (root) root.innerHTML = ''; }
async function runSearch(query) {
  if (abort) abort.abort();
  const controller = new AbortController(); abort = controller;
  try {
    const data = await getStations({ q: query, limit: 10 }, controller.signal);
    if (!open || query !== getState().searchOverlay.query.trim()) return;
    results = data.stations || []; active = 0; paintResults();
  } catch (err) { if (err && err.name === 'AbortError') return; results = []; if (open) paintResults(); }
}
function schedule() {
  if (raf) return;
  raf = requestAnimationFrame(() => {
    raf = 0;
    const query = getState().searchOverlay.query.trim();
    results = []; active = 0; paintResults();
    if (query) runSearch(query);
  });
}
function renderOpen() {
  if (!root) return;
  open = true;
  root.innerHTML = '';
  const overlay = document.createElement('div'); overlay.className = 'rf-overlay'; overlay.setAttribute('role', 'dialog'); overlay.setAttribute('aria-modal', 'true'); overlay.setAttribute('aria-label', 'Search stations');
  card = document.createElement('div'); card.className = 'rf-overlay-card';
  input = document.createElement('input'); input.className = 'rf-input'; input.type = 'search'; input.placeholder = 'Search for radio stations...'; input.setAttribute('aria-label', 'Search stations'); input.value = getState().searchOverlay.query || '';
  hint = document.createElement('p'); hint.className = 'rf-section-sub'; hint.style.marginTop = '8px';
  list = document.createElement('div'); list.className = 'rf-search-results';
  card.append(input, hint, list); overlay.appendChild(card);
  overlay.addEventListener('click', (e) => { if (e.target === overlay) close(); });
  input.addEventListener('input', () => { dispatch({ searchOverlay: { query: input.value } }); schedule(); });
  input.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') { e.preventDefault(); close(); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); active = Math.min(results.length - 1, active + 1); paintResults(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); active = Math.max(0, active - 1); paintResults(); }
    else if (e.key === 'Enter') { e.preventDefault(); if (results[active]) choose(results[active]); }
  });
  root.appendChild(overlay);
  queueMicrotask(() => input && input.focus());
  paintResults();
  const query = getState().searchOverlay.query.trim();
  if (query) runSearch(query);
}
export function initSearchOverlay() {
  root = document.getElementById('rf-search-root');
  on('rf:open-search', () => renderOpen());
  on('click', (event) => { const btn = event.target.closest('[data-rf-action="search-open"]'); if (btn) { event.preventDefault(); renderOpen(); } });
  on('keydown', (event) => { if (event.key === 'Escape' && open) close(); });
}
