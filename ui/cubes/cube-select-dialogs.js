/* 🧊 CUBE: select-dialogs | 📅 2026-12-21 | 🎯 one modal with two separate panels — Genres and Countries — each independently searchable, cached and loaded from Radio Browser */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { getGenres, getCountries } from './cube-api.js';
import { createIncrementalList } from './cube-select-list.js';
import { icon } from './cube-icons.js';

let root = null; let current = ''; let request = 0; let panels = {};
function close() { current = ''; if (root) root.innerHTML = ''; panels = {}; }
function tagged(items, kind) { return (items || []).map((it) => (it.kind === kind ? it : { ...it, kind })); }
function pick(item) {
  const isGenre = item.kind === 'genre';
  if (isGenre) dispatch({ filters: { genre: item.name, country: '' } }); else dispatch({ filters: { genre: '', country: item.name } });
  const path = isGenre ? `/genre/${encodeURIComponent(item.name)}` : `/country/${encodeURIComponent(item.name)}`;
  close(); emit('rf:navigate', { path });
}
function panelDom(kind, title, iconName) {
  const panel = document.createElement('section'); panel.className = 'rf-select-panel'; panel.dataset.panel = kind;
  const head = document.createElement('div'); head.className = 'rf-select-panel-head';
  const h = document.createElement('h3'); h.append(icon(iconName, 16), document.createTextNode(title));
  const meta = document.createElement('span'); meta.className = 'rf-select-count'; meta.hidden = true;
  head.append(h, meta);
  const input = document.createElement('input'); input.className = 'rf-input'; input.type = 'search';
  input.placeholder = kind === 'genre' ? 'Search genres...' : 'Search countries...';
  input.setAttribute('aria-label', kind === 'genre' ? 'Search genres' : 'Search countries');
  const status = document.createElement('p'); status.className = 'rf-section-sub'; status.hidden = true;
  const listEl = document.createElement('div'); listEl.className = 'rf-modal-list';
  const list = createIncrementalList(listEl, pick);
  panel.append(head, input, status, listEl);
  input.addEventListener('input', () => {
    const tax = getState().taxonomy || {};
    list.setItems(tagged(kind === 'genre' ? tax.genres : tax.countries, kind), input.value);
  });
  return { panel, meta, input, status, list, kind };
}
function paintPanels(tax) {
  for (const p of Object.values(panels)) {
    const items = tagged(p.kind === 'genre' ? tax.genres : tax.countries, p.kind);
    p.meta.hidden = !items.length; p.meta.textContent = `${items.length.toLocaleString()} options`;
    if (items.length) { p.status.hidden = true; p.list.setItems(items, p.input.value); }
  }
}
async function load() {
  const ticket = ++request; const name = current;
  const tax = getState().taxonomy || { genres: [], countries: [] };
  paintPanels(tax);
  const needG = !(tax.genres || []).length; const needC = !(tax.countries || []).length;
  if (!needG && !needC) return;
  const missing = { genre: needG, country: needC };
  for (const p of Object.values(panels)) if (missing[p.kind]) { p.status.hidden = false; p.status.textContent = 'Loading…'; }
  try {
    const [g, c] = await Promise.all([
      needG ? getGenres() : Promise.resolve({ genres: tax.genres || [] }),
      needC ? getCountries() : Promise.resolve({ countries: tax.countries || [] }),
    ]);
    if (ticket !== request || current !== name) return;
    const next = { genres: g.genres || tax.genres || [], countries: c.countries || tax.countries || [] };
    dispatch({ taxonomy: next }); paintPanels(next);
  } catch {
    if (ticket !== request || current !== name) return;
    for (const p of Object.values(panels)) {
      const items = tagged(p.kind === 'genre' ? tax.genres : tax.countries, p.kind);
      if (!items.length) { p.status.hidden = false; p.status.textContent = 'Could not load. Check connection and try again.'; }
    }
  }
}
function open(name) {
  if (!root) return;
  current = name; request += 1; root.innerHTML = ''; panels = {};
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = name;
  const card = document.createElement('div'); card.className = 'rf-modal-card rf-select-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = 'Genres & Countries';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close dialog'); x.textContent = '×'; x.addEventListener('click', close);
  head.append(title, x);
  const wrap = document.createElement('div'); wrap.className = 'rf-select-panels';
  const genre = panelDom('genre', 'Genres', 'tag'); const country = panelDom('country', 'Countries', 'globe');
  panels = { genre, country }; wrap.append(genre.panel, country.panel);
  card.append(head, wrap); modal.appendChild(card);
  modal.addEventListener('click', (e) => { if (e.target === modal) close(); });
  root.appendChild(modal);
  const initial = name === 'countries' ? country : genre;
  paintPanels(getState().taxonomy || { genres: [], countries: [] }); load();
  queueMicrotask(() => { if (initial.input.isConnected) initial.input.focus(); });
}
export function initSelectDialogs() {
  root = document.getElementById('rf-dialogs');
  on('rf:open-dialog', (event) => { const name = event.detail && event.detail.name; if (name === 'genres' || name === 'countries') open(name); });
  on('keydown', (event) => { if (event.key === 'Escape' && current) close(); });
}
