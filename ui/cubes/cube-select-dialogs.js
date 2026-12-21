/* 🧊 CUBE: select-dialogs | 📅 2026-12-21 | 🎯 one mixed Genres & Countries picker backed by all Radio Browser lists, cached in browser */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getGenres, getCountries } from './cube-api.js';
import { createIncrementalList } from './cube-select-list.js';

let root = null; let current = ''; let list = null; let inputEl = null; let statusEl = null; let request = 0;
function close() { current = ''; if (root) root.innerHTML = ''; list = null; inputEl = null; statusEl = null; }
function merged(genres, countries) {
  const all = [...(genres || []).map((g) => ({ ...g, kind: 'genre' })), ...(countries || []).map((c) => ({ ...c, kind: 'country' }))];
  return all.sort((a, b) => (b.count || 0) - (a.count || 0) || String(a.name).localeCompare(String(b.name)));
}
function pick(item) {
  const isGenre = item.kind === 'genre';
  if (isGenre) dispatch({ filters: { genre: item.name, country: '' } }); else dispatch({ filters: { genre: '', country: item.name } });
  const path = isGenre ? `/genre/${encodeURIComponent(item.name)}` : `/country/${encodeURIComponent(item.name)}`;
  close(); emit('rf:navigate', { path });
}
async function load() {
  const ticket = ++request; const currentName = current;
  const tax = getState().taxonomy || { genres: [], countries: [] };
  const cachedG = tax.genres || []; const cachedC = tax.countries || [];
  if (cachedG.length && cachedC.length) { if (statusEl) statusEl.hidden = true; if (list && inputEl) list.setItems(merged(cachedG, cachedC), inputEl.value); return; }
  if (statusEl) { statusEl.hidden = false; statusEl.textContent = 'Loading…'; }
  try {
    const [g, c] = await Promise.all([
      cachedG.length ? Promise.resolve({ genres: cachedG }) : getGenres(),
      cachedC.length ? Promise.resolve({ countries: cachedC }) : getCountries(),
    ]);
    if (ticket !== request || current !== currentName) return;
    const genres = g.genres || []; const countries = c.countries || [];
    dispatch({ taxonomy: { genres, countries } });
    if (statusEl) statusEl.hidden = true;
    if (list && inputEl) list.setItems(merged(genres, countries), inputEl.value);
  } catch {
    if (ticket !== request) return;
    if (statusEl) { statusEl.hidden = false; statusEl.textContent = 'Could not load the list. Check your connection and try again.'; }
  }
}
function open(name) {
  if (!root) return;
  current = name; request += 1; root.innerHTML = '';
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = name;
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = 'Genres & Countries';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close dialog'); x.textContent = '×'; x.addEventListener('click', close);
  head.append(title, x);
  inputEl = document.createElement('input'); inputEl.className = 'rf-input'; inputEl.type = 'search'; inputEl.placeholder = 'Search genres and countries...'; inputEl.setAttribute('aria-label', 'Search genres and countries');
  statusEl = document.createElement('p'); statusEl.className = 'rf-section-sub'; statusEl.style.marginTop = '8px'; statusEl.hidden = true;
  const listEl = document.createElement('div'); listEl.className = 'rf-modal-list';
  list = createIncrementalList(listEl, pick);
  const tax = getState().taxonomy || { genres: [], countries: [] };
  if ((tax.genres || []).length || (tax.countries || []).length) list.setItems(merged(tax.genres, tax.countries), '');
  inputEl.addEventListener('input', () => { const t = getState().taxonomy || { genres: [], countries: [] }; list.setItems(merged(t.genres, t.countries), inputEl.value); });
  card.append(head, inputEl, statusEl, listEl); modal.appendChild(card);
  modal.addEventListener('click', (e) => { if (e.target === modal) close(); });
  root.appendChild(modal); load();
  queueMicrotask(() => { if (inputEl && inputEl.isConnected) inputEl.focus(); });
}
export function initSelectDialogs() {
  root = document.getElementById('rf-dialogs');
  on('rf:open-dialog', (event) => { const name = event.detail && event.detail.name; if (name === 'genres' || name === 'countries') open(name); });
  on('keydown', (event) => { if (event.key === 'Escape' && current) close(); });
}
