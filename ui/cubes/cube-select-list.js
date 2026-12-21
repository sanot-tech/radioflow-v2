/* 🧊 CUBE: select-list | 📅 2026-12-21 | 🎯 endless filtered cube list for separate genre/country panels; observer-driven chunks */
import { capitalizeWords, safeText, stripLeadingThe } from './cube-format.js';
const CHUNK = 120;
function displayName(item) { const base = item.kind === 'country' ? stripLeadingThe(item.name) : item.name; return capitalizeWords(safeText(base, 60)); }
function metaText(item) {
  const kind = item.kind === 'country' ? 'Country' : item.kind === 'genre' ? 'Genre' : '';
  const count = item.count ? Number(item.count).toLocaleString() : '';
  return [kind, count].filter(Boolean).join(' · ');
}
export function createIncrementalList(listEl, onPick) {
  let filtered = []; let shown = 0; let sentinel = null; let observer = null;
  function stop() { if (observer) { observer.disconnect(); observer = null; } if (sentinel) sentinel.remove(); sentinel = null; }
  function append() {
    if (!sentinel || shown >= filtered.length) { if (sentinel) sentinel.hidden = true; return; }
    const end = Math.min(filtered.length, shown + CHUNK);
    const frag = document.createDocumentFragment();
    for (let i = shown; i < end; i += 1) {
      const item = filtered[i];
      const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-modal-item'; btn.dataset.kind = item.kind || 'genre';
      const name = document.createElement('span'); name.textContent = displayName(item);
      const meta = document.createElement('small'); meta.textContent = metaText(item);
      btn.append(name, meta); btn.addEventListener('click', () => onPick(item)); frag.appendChild(btn);
    }
    shown = end; sentinel.hidden = shown >= filtered.length; listEl.insertBefore(frag, sentinel);
  }
  function setItems(items, query = '') {
    stop(); listEl.innerHTML = '';
    const q = query.trim().toLowerCase();
    filtered = q ? (items || []).filter((it) => String(it.name).toLowerCase().includes(q)) : (items || []);
    shown = 0;
    if (!filtered.length) { const empty = document.createElement('div'); empty.className = 'rf-empty'; empty.style.gridColumn = '1 / -1'; empty.textContent = 'Nothing found.'; listEl.appendChild(empty); return; }
    sentinel = document.createElement('div'); sentinel.className = 'rf-sentinel'; sentinel.style.gridColumn = '1 / -1'; listEl.appendChild(sentinel);
    if (typeof IntersectionObserver === 'function') { observer = new IntersectionObserver((entries) => { if (entries.some((e) => e.isIntersecting)) append(); }, { root: listEl, rootMargin: '160px' }); observer.observe(sentinel); }
    append();
  }
  return { setItems };
}
