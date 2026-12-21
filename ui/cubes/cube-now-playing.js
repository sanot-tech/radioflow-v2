/* 🧊 CUBE: now-playing | 📅 2026-12-21 | 🎯 now playing card + notification event; zero timers */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { cleanStationName, formatBitrate, gradientFor, initialOf, shortenCountryName, safeText } from './cube-format.js';

let root = null;
let lastNotifiedId = '';

function paint(state) {
  if (!root) return;
  const station = state.currentStation;
  root.classList.toggle('rf-has-station', Boolean(station));
  root.innerHTML = '';
  if (!station) return;
  const name = cleanStationName(station.name);
  const card = document.createElement('div'); card.className = 'rf-now-card';
  const left = document.createElement('div'); left.className = 'rf-now-left';
  const art = document.createElement('div'); art.className = 'rf-art'; art.style.background = gradientFor(name); art.textContent = initialOf(name); art.setAttribute('aria-hidden', 'true');
  const meta = document.createElement('div'); meta.style.minWidth = '0';
  const label = document.createElement('div'); label.className = 'rf-now-label'; label.textContent = 'NOW PLAYING';
  const title = document.createElement('div'); title.className = 'rf-now-title'; title.textContent = name;
  const sub = document.createElement('div'); sub.className = 'rf-player-sub'; sub.textContent = `${safeText(station.genre || 'Radio', 40)} · ${shortenCountryName(station.country)} · ${formatBitrate(station.bitrate)}`;
  meta.append(label, title, sub); left.append(art, meta);
  const right = document.createElement('div'); right.className = 'rf-now-right';
  const fav = document.createElement('button'); fav.type = 'button'; fav.className = 'rf-btn';
  const isFav = state.favorites.some((s) => s.id === station.id);
  fav.textContent = isFav ? '★ Favorited' : '☆ Favorite'; fav.setAttribute('aria-pressed', String(isFav));
  fav.addEventListener('click', () => {
    const cur = getState();
    const has = cur.favorites.some((s) => s.id === station.id);
    dispatch({ favorites: has ? cur.favorites.filter((s) => s.id !== station.id) : [station, ...cur.favorites] });
    emit('rf:toast', { message: has ? 'Removed from favorites' : 'Added to favorites', kind: has ? 'info' : 'ok' });
  });
  const rec = document.createElement('button'); rec.type = 'button'; rec.className = 'rf-btn'; rec.textContent = '● Record & Download';
  rec.addEventListener('click', () => emit('rf:record-toggle'));
  const eq = document.createElement('button'); eq.type = 'button'; eq.className = 'rf-btn'; eq.textContent = 'Equalizer';
  eq.addEventListener('click', () => emit('rf:eq-toggle'));
  right.append(fav, rec, eq); card.append(left, right); root.appendChild(card);
  if (station.id !== lastNotifiedId) {
    lastNotifiedId = station.id;
    if (state.settings.notifications) emit('rf:toast', { message: `Now playing: ${name}`, kind: 'ok' });
  }
}

export function initNowPlaying() {
  root = document.getElementById('rf-now-playing');
  if (!root) return;
  on('rf:eq-open', () => dispatch({ eq: { open: true } }));
  subscribe(paint);
  paint(getState());
}
