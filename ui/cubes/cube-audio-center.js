/* 🧊 CUBE: audio-center | 📅 2026-12-21 | 🎯 full-screen Audio Center cube: station + color music + equalizer as one block */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { icon } from './cube-icons.js';
import { createAudioCenterDom } from './cube-audio-center-view.js';
import { createCenterEq } from './cube-audio-center-eq.js';
import { createCenterCanvas } from './cube-center-canvas.js';
import { presetById } from './cube-presets.js';
import { cleanStationName, formatBitrate, shortenCountryName } from './cube-format.js';

let dom = null; let eq = null; let canvasCtl = null; let phase = 'paused';

function closeCenter() { if (dom) dom.overlay.hidden = true; dispatch({ audioCenter: { open: false } }); }
function syncLoop() {
  const state = getState(); const open = Boolean(state.audioCenter.open && state.currentStation);
  if (open && phase === 'playing' && !document.hidden) canvasCtl.start(); else canvasCtl.stop();
}
function paint(state) {
  if (!dom) return;
  const open = Boolean(state.audioCenter.open && state.currentStation);
  dom.overlay.hidden = !open;
  if (!open) { canvasCtl.stop(); return; }
  const station = state.currentStation; const name = cleanStationName(station.name);
  dom.title.textContent = name;
  dom.sub.textContent = `${station.genre || 'Radio'} · ${shortenCountryName(station.country)} · ${formatBitrate(station.bitrate)}`;
  dom.genre.hidden = !station.genre; dom.genre.textContent = station.genre || '';
  dom.country.hidden = !station.country; dom.country.textContent = shortenCountryName(station.country || '');
  dom.fav.setAttribute('aria-pressed', String(state.favorites.some((s) => s.id === station.id)));
  dom.toggle.innerHTML = ''; dom.toggle.appendChild(icon(phase === 'playing' ? 'pause' : 'play', 22));
  dom.toggle.setAttribute('aria-label', phase === 'playing' ? 'Pause' : 'Play');
  eq.sync(state); canvasCtl.measure(); syncLoop();
}
function toggleFav() {
  const state = getState(); const station = state.currentStation; if (!station) return;
  const has = state.favorites.some((s) => s.id === station.id);
  dispatch({ favorites: has ? state.favorites.filter((s) => s.id !== station.id) : [station, ...state.favorites] });
  emit('rf:toast', { message: has ? 'Removed from favorites' : 'Added to favorites', kind: has ? 'info' : 'ok' });
}
export function initAudioCenter() {
  const root = document.getElementById('rf-audio-center'); if (!root) return;
  dom = createAudioCenterDom(root, {
    onClose: closeCenter,
    onPrev: () => emit('rf:player-prev'), onNext: () => emit('rf:player-next'), onToggle: () => emit('rf:player-toggle'),
    onFav: toggleFav, onRecord: () => emit('rf:record-toggle'),
  });
  eq = createCenterEq(dom.eq, {
    onPreset(value) { const state = getState(); const next = value === 'custom' ? state.eq.customGains : [...presetById(value).gains]; dispatch({ eq: { preset: value, gains: next } }); },
    onBand(index, value) { const state = getState(); const gains = [...state.eq.gains]; gains[index] = value; dispatch({ eq: { preset: 'custom', gains, customGains: gains } }); },
    onToggle(key) { dispatch({ enhancer: { [key]: !getState().enhancer[key] } }); },
  });
  canvasCtl = createCenterCanvas(dom.canvas);
  const go = (path) => { const s = getState().currentStation; if (!s) return; closeCenter(); emit('rf:navigate', { path }); };
  dom.genre.addEventListener('click', () => { const s = getState().currentStation; if (s) go(`/genre/${encodeURIComponent(s.genre || 'Radio')}`); });
  dom.country.addEventListener('click', () => { const s = getState().currentStation; if (s) go(`/country/${encodeURIComponent(s.country || 'Unknown')}`); });
  on('rf:audio-center-toggle', () => {
    const state = getState();
    if (!state.currentStation) { emit('rf:toast', { message: 'Choose a station first', kind: 'info' }); return; }
    if (state.audioCenter.open) closeCenter(); else dispatch({ audioCenter: { open: true } });
  });
  on('keydown', (event) => { if (event.key === 'Escape' && getState().audioCenter.open && !document.querySelector('.rf-modal')) closeCenter(); });
  on('rf:player', (event) => { phase = (event.detail && event.detail.phase) || 'idle'; syncLoop(); if (getState().audioCenter.open) paint(getState()); });
  on('visibilitychange', syncLoop);
  subscribe(paint); paint(getState());
}
