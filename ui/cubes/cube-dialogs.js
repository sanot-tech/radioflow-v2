/* 🧊 CUBE: dialogs | 📅 2026-12-21 | 🎯 settings + volume modals; all preferences persisted; no timers */
import { getState, dispatch, subscribe, resetState } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { PRESETS } from './cube-presets.js';

let root = null;
let current = '';
function close() { current = ''; if (root) root.innerHTML = ''; }
function open(name) { current = name; render(); }
function row(label, control) {
  const div = document.createElement('div'); div.className = 'rf-setting-row';
  const span = document.createElement('span'); span.textContent = label; div.append(span, control); return div;
}
function toggle(key, label, onChange) {
  const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-toggle'; btn.setAttribute('role', 'switch'); btn.setAttribute('aria-label', label);
  btn.addEventListener('click', () => onChange(!Boolean(getState()[key.node || 'settings'][key.key])));
  return btn;
}
function select(options, value, onChange) {
  const el = document.createElement('select'); el.className = 'rf-eq-select';
  for (const [val, label] of options) { const o = document.createElement('option'); o.value = val; o.textContent = label; el.appendChild(o); }
  el.value = value; el.addEventListener('change', () => onChange(el.value)); return el;
}
function renderSettings(card) {
  const state = getState();
  const notifications = document.createElement('button'); notifications.type = 'button'; notifications.className = 'rf-toggle'; notifications.setAttribute('role', 'switch'); notifications.setAttribute('aria-label', 'Show now playing notifications'); notifications.setAttribute('aria-checked', String(state.settings.notifications));
  notifications.addEventListener('click', () => dispatch({ settings: { notifications: !getState().settings.notifications } })); notifications.textContent = '';
  card.appendChild(row('Show now playing notifications', notifications));
  const fps = document.createElement('button'); fps.type = 'button'; fps.className = 'rf-toggle'; fps.setAttribute('role', 'switch'); fps.setAttribute('aria-label', 'Show FPS overlay'); fps.setAttribute('aria-checked', String(state.settings.showFps));
  fps.addEventListener('click', () => dispatch({ settings: { showFps: !getState().settings.showFps } }));
  card.appendChild(row('FPS overlay (Ctrl+Shift+F)', fps));
  card.appendChild(row('Visualizer mode', select([['cubes', 'Cubes'], ['bars', 'Bars'], ['wave', 'Wave']], state.settings.visualizerMode, (v) => dispatch({ settings: { visualizerMode: v } }))));
  card.appendChild(row('Color palette', select([['aurora', 'Aurora'], ['ember', 'Ember'], ['ocean', 'Ocean']], state.settings.palette, (v) => dispatch({ settings: { palette: v } }))));
  card.appendChild(row('Audio quality', select([['auto', 'Auto'], ['economy', 'Economy — less CPU'], ['normal', 'Normal']], state.settings.quality, (v) => dispatch({ settings: { quality: v } }))));
  const saved = document.createElement('div'); saved.className = 'rf-saved-tracks';
  const label = document.createElement('div'); label.className = 'rf-setting-row'; label.textContent = `Saved recordings: ${state.recordings.length}`; saved.appendChild(label);
  for (const r of state.recordings.slice(0, 6)) { const line = document.createElement('div'); line.className = 'rf-saved-track'; line.textContent = `${r.name} · ${Math.round((r.size || 0) / 1024)} KB`; saved.appendChild(line); }
  card.appendChild(saved);
  const reset = document.createElement('button'); reset.type = 'button'; reset.className = 'rf-btn'; reset.textContent = 'Reset all browser data'; reset.style.marginTop = '10px';
  reset.addEventListener('click', () => { resetState(); close(); emit('rf:toast', { message: 'All local RadioFlow data was reset', kind: 'info' }); window.location.reload(); });
  card.appendChild(reset);
}
function renderVolume(card) {
  const state = getState();
  const dial = document.createElement('div'); dial.className = 'rf-volume-dial'; dial.textContent = `${state.muted ? 0 : Math.round(state.volume * 100)}%`;
  const range = document.createElement('input'); range.type = 'range'; range.className = 'rf-range'; range.min = '0'; range.max = '100'; range.value = String(Math.round(state.volume * 100)); range.setAttribute('aria-label', 'Volume'); range.style.width = '100%';
  range.addEventListener('input', () => { dispatch({ volume: Math.max(0, Math.min(1, Number(range.value) / 100)) }); dial.textContent = `${range.value}%`; });
  const mute = document.createElement('button'); mute.type = 'button'; mute.className = 'rf-btn'; mute.textContent = state.muted ? 'Unmute' : 'Mute';
  mute.addEventListener('click', () => { dispatch({ muted: !getState().muted }); mute.textContent = getState().muted ? 'Unmute' : 'Mute'; });
  const wrap = document.createElement('div'); wrap.className = 'rf-volume-card'; wrap.append(dial, range, mute); card.appendChild(wrap);
}
function render() {
  if (!root) return;
  root.innerHTML = '';
  if (!current) return;
  const modal = document.createElement('div'); modal.className = 'rf-modal'; modal.dataset.modal = current;
  const card = document.createElement('div'); card.className = 'rf-modal-card'; card.setAttribute('role', 'dialog'); card.setAttribute('aria-modal', 'true');
  const head = document.createElement('div'); head.className = 'rf-modal-head';
  const title = document.createElement('h2'); title.className = 'rf-modal-title'; title.textContent = current === 'settings' ? 'Settings' : 'Volume';
  const x = document.createElement('button'); x.type = 'button'; x.className = 'rf-modal-close'; x.setAttribute('aria-label', 'Close dialog'); x.textContent = '×'; x.addEventListener('click', close);
  head.append(title, x); card.appendChild(head);
  if (current === 'settings') renderSettings(card); else if (current === 'volume') renderVolume(card);
  modal.appendChild(card);
  modal.addEventListener('click', (e) => { if (e.target === modal) close(); });
  root.appendChild(modal);
}
export function initDialogs() {
  root = document.getElementById('rf-dialogs');
  on('rf:open-dialog', (event) => { const name = event.detail && event.detail.name; if (name === 'settings' || name === 'volume') open(name); });
  on('keydown', (event) => { if (event.key === 'Escape' && current) close(); });
  subscribe((state) => { if (!current) return; const modal = root && root.querySelector('.rf-modal-card'); if (!modal) return; if (current === 'settings') { modal.querySelectorAll('.rf-toggle').forEach((t) => { const label = t.getAttribute('aria-label') || ''; const s = state.settings; if (label.includes('notifications')) t.setAttribute('aria-checked', String(s.notifications)); if (label.includes('FPS')) t.setAttribute('aria-checked', String(s.showFps)); }); } if (current === 'volume') render(); });
}
