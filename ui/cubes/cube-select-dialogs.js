/* 🧊 CUBE: select-dialogs | 📅 2026-12-21 | 🎯 genre and country pickers with instant filter and persisted query */
import { getState, dispatch } from './cube-state.js';
import { on } from './cube-events.js';
import { GENRES, COUNTRIES } from './cube-catalog-data.js';
import { cleanStationName, safeText } from './cube-format.js';

let root = null;
let current = '';
let query = '';
let listEl = null;
let inputEl = null;

function items() { return current === 'genres' ? GENRES : COUNTRIES; }
function close() { current = ''; if (root) root.innerHTML = ''; }
function paintList() {
  if (!listEl) return;
  listEl.innerHTML = '';
  const q = query.trim().toLowerCase();
  const filtered = items().filter((item) => item.toLowerCase().includes(q));
  if (!filtered.length) { const empty = document.createElement('div'); empty.className = 'rf-empty'; empty.textContent = 'Nothing found.'; listEl.appendChild(empty); return; }
  for (const item of filtered) {
    const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-modal-item'; btn.textContent = cleanStationName(safeText(item, 60));
    btn.addEventListener('click', () => {
      const path = current === 'genres' ? `/genre/${encodeURIComponent(item)}` : `/country/${encodeURIComponent(item)}`;
      if (current === 'genres') dispatch({ filters: { genre: item, country: '' } }); else dispatch({ filters: { genre: '', country: item } });
      close();
      document.dispatchEvent(new CustomEvent('rf:navigate', { detail: { path } }));
    });
    listEl.appendChild(btn);
  }
}
function open(name) {
  if (!root) return;
  current = name; query = '';
  root.innerHTML = '';
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = name;
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = name === 'genres' ? 'Choose a genre' : 'Choose a country';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close dialog'); x.textContent = '×'; x.addEventListener('click', close);
  head.append(title, x);
  inputEl = document.createElement('input'); inputEl.className = 'rf-input'; inputEl.type = 'search'; inputEl.placeholder = name === 'genres' ? 'Search genres…' : 'Search countries…'; inputEl.setAttribute('aria-label', inputEl.placeholder);
  inputEl.addEventListener('input', () => { query = inputEl.value; paintList(); });
  listEl = document.createElement('div'); listEl.className = 'rf-modal-list';
  card.append(head, inputEl, listEl); modal.appendChild(card);
  modal.addEventListener('click', (e) => { if (e.target === modal) close(); });
  root.appendChild(modal);
  paintList();
  queueMicrotask(() => { if (inputEl) inputEl.focus(); });
}
export function initSelectDialogs() {
  root = document.getElementById('rf-dialogs');
  on('rf:open-dialog', (event) => { const name = event.detail && event.detail.name; if (name === 'genres' || name === 'countries') open(name); });
  on('keydown', (event) => { if (event.key === 'Escape' && current) close(); });
}
