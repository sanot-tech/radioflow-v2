/* 🧊 CUBE: now-playing | 📅 2026-12-21 | 🎯 stylized Now Playing + Equalizer cube with artwork background and compact badges. */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { icon } from './cube-icons.js';
import { capitalizeWords, cleanStationName, formatBitrate, gradientFor, initialOf, shortenCountryName, safeText } from './cube-format.js';

let root = null; let art = null; let bg = null; let titleEl = null; let badges = null; let actions = null; let recordSlot = null; let statusEl = null;
let lastNotified = ''; let phase = 'idle'; let recording = false;
function actionButton(iconName, label, ariaLabel, onClick) {
  const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-btn';
  btn.append(icon(iconName, 15), Object.assign(document.createElement('span'), { textContent: label }));
  if (ariaLabel) btn.setAttribute('aria-label', ariaLabel);
  btn.addEventListener('click', onClick); return btn;
}
function paintStatus() {
  if (!statusEl) return;
  const labels = { idle: 'Ready', loading: 'Connecting…', playing: 'Playing', paused: 'Paused', error: 'Could not play this station' };
  statusEl.textContent = labels[phase] || 'Ready';
}
function paintRecord() {
  if (!recordSlot) return;
  recordSlot.innerHTML = '';
  const btn = actionButton('record', recording ? 'Recording… tap to stop' : 'Record & Download', 'Record and download current stream', () => emit('rf:record-toggle'));
  if (recording) btn.classList.add('is-recording');
  btn.classList.add('rf-now-record-btn');
  recordSlot.appendChild(btn);
}
function paint(state) {
  if (!root) return;
  const station = state.currentStation;
  root.hidden = !station;
  if (!station) return;
  const name = cleanStationName(station.name);
  const src = station.image || '';
  const hasArt = src.startsWith('/img/') || /^https?:\/\//.test(src);
  bg.style.backgroundImage = hasArt ? `url("${src.replace(/"/g, '%22')}")` : gradientFor(name);
  root.dataset.hasArt = String(hasArt);
  art.innerHTML = ''; art.style.background = gradientFor(name);
  const letter = document.createElement('span'); letter.textContent = initialOf(name); letter.setAttribute('aria-hidden', 'true'); art.appendChild(letter);
  if (hasArt) { const img = document.createElement('img'); img.alt = ''; img.decoding = 'async'; img.src = src; img.addEventListener('error', () => img.remove()); art.appendChild(img); }
  titleEl.textContent = name;
  badges.innerHTML = '';
  const genre = document.createElement('button'); genre.type = 'button'; genre.className = 'rf-badge'; genre.textContent = capitalizeWords(safeText(station.genre || 'Radio', 30));
  genre.addEventListener('click', () => emit('rf:navigate', { path: `/genre/${encodeURIComponent(station.genre || 'Radio')}` }));
  const country = document.createElement('button'); country.type = 'button'; country.className = 'rf-badge';
  country.append(icon('globe', 12), document.createTextNode(shortenCountryName(station.country)));
  country.addEventListener('click', () => emit('rf:navigate', { path: `/country/${encodeURIComponent(station.country || 'Unknown')}` }));
  const rate = document.createElement('span'); rate.className = 'rf-badge'; rate.textContent = formatBitrate(station.bitrate);
  badges.append(genre, country, rate);
  actions.innerHTML = '';
  const isFav = state.favorites.some((s) => s.id === station.id);
  const fav = actionButton('star', isFav ? 'Favorited' : 'Favorite', 'Toggle favorite', () => {
    const cur = getState(); const has = cur.favorites.some((s) => s.id === station.id);
    dispatch({ favorites: has ? cur.favorites.filter((s) => s.id !== station.id) : [station, ...cur.favorites] });
    emit('rf:toast', { message: has ? 'Removed from favorites' : 'Added to favorites', kind: has ? 'info' : 'ok' });
  });
  fav.setAttribute('aria-pressed', String(isFav));
  actions.append(fav, actionButton('sliders', 'Equalizer', 'Open equalizer for this station', () => emit('rf:eq-toggle')), actionButton('expand', 'Audio Center', 'Open full-screen Audio Center', () => emit('rf:audio-center-toggle')));
  paintRecord(); paintStatus();
  if (station.id !== lastNotified) { lastNotified = station.id; if (state.settings.notifications) emit('rf:toast', { message: `Now playing: ${name}`, kind: 'ok' }); }
}
export function initNowPlaying() {
  root = document.getElementById('rf-now-playing'); if (!root) return;
  art = document.getElementById('rf-now-art'); bg = document.getElementById('rf-now-bg'); titleEl = document.getElementById('rf-now-title');
  badges = document.getElementById('rf-now-badges'); actions = document.getElementById('rf-now-actions'); recordSlot = document.getElementById('rf-now-record'); statusEl = document.getElementById('rf-now-status');
  on('rf:player', (event) => { phase = (event.detail && event.detail.phase) || 'idle'; paintStatus(); });
  on('rf:recording', (event) => { recording = Boolean(event.detail && event.detail.active); paintRecord(); });
  subscribe(paint); paint(getState());
}
