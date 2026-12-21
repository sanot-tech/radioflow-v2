/* 🧊 CUBE: select-dialogs | 📅 2026-12-21 | 🎯 genre and country pickers backed by all Radio Browser lists and cached in browser */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getGenres, getCountries } from './cube-api.js';
import { createIncrementalList } from './cube-select-list.js';

let root = null; let current = ''; let list = null; let inputEl = null; let statusEl = null; let request = 0;

function close() { current = ''; if (root) root.innerHTML = ''; list = null; inputEl = null; statusEl = null; }
function pick(item) {
  const isGenre = current === 'genres';
  if (isGenre) dispatch({ filters: { genre: item.name, country: '' } }); else dispatch({ filters: { genre: '', country: item.name } });
  const path = isGenre ? `/genre/${encodeURIComponent(item.name)}` : `/country/${encodeURIComponent(item.name)}`;
  close(); emit('rf:navigate', { path });
}
async function load(name) {
  const ticket = ++request;
  const cached = getState().taxonomy ? getState().taxonomy[name] || [] : [];
  if (cached.length) { if (statusEl) statusEl.hidden = true; list.setItems(cached, inputEl ? inputEl.value : ''); return; }
  if (statusEl) { statusEl.hidden = false; statusEl.textContent = 'Loading…'; }
  try {
    const data = name === 'genres' ? await getGenres() : await getCountries();
    if (ticket !== request || current !== name) return;
    const items = (name === 'genres' ? data.genres : data.countries) || [];
    dispatch({ taxonomy: { [name]: items } });
    if (statusEl) statusEl.hidden = true;
    if (list && inputEl) list.setItems(items, inputEl.value);
  } catch {
    if (ticket !== request) return;
    if (statusEl) { statusEl.hidden = false; statusEl.textContent = 'Could not load the list. Check your connection and try again.'; }
  }
}
function open(name) {
  if (!root) return;
  current = name; request += 1;
  root.innerHTML = '';
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = name;
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = name === 'genres' ? 'Choose a genre' : 'Choose a country';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close dialog'); x.textContent = '×'; x.addEventListener('click', close);
  head.append(title, x);
  inputEl = document.createElement('input'); inputEl.className = 'rf-input'; inputEl.type = 'search'; inputEl.placeholder = name === 'genres' ? 'Search genres...' : 'Search countries...'; inputEl.setAttribute('aria-label', inputEl.placeholder);
  statusEl = document.createElement('p'); statusEl.className = 'rf-section-sub'; statusEl.style.marginTop = '8px'; statusEl.hidden = true;
  const listEl = document.createElement('div'); listEl.className = 'rf-modal-list';
  list = createIncrementalList(listEl, pick);
  const cached = getState().taxonomy ? getState().taxonomy[name] || [] : [];
  if (cached.length) list.setItems(cached, '');
  inputEl.addEventListener('input', () => { list.setItems(getState().taxonomy ? getState().taxonomy[name] || [] : [], inputEl.value); });
  card.append(head, inputEl, statusEl, listEl); modal.appendChild(card);
  modal.addEventListener('click', (e) => { if (e.target === modal) close(); });
  root.appendChild(modal);
  load(name);
  queueMicrotask(() => { if (inputEl && inputEl.isConnected) inputEl.focus(); });
}
export function initSelectDialogs() {
  root = document.getElementById('rf-dialogs');
  on('rf:open-dialog', (event) => { const name = event.detail && event.detail.name; if (name === 'genres' || name === 'countries') open(name); });
  on('keydown', (event) => { if (event.key === 'Escape' && current) close(); });
}
