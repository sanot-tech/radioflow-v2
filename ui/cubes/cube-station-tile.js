/* 🧊 CUBE: station-tile | 📅 2026-12-21 | 🎯 independent station card; play/favorite/badges via events */
import { getState, dispatch } from './cube-state.js';
import { emit } from './cube-events.js';
import { cleanStationName, formatBitrate, gradientFor, initialOf, isGlowStation, shortenCountryName, safeText } from './cube-format.js';

function makeArt(station, name) {
  const art = document.createElement('div');
  art.className = 'rf-art'; art.style.background = gradientFor(name);
  const letter = document.createElement('span'); letter.textContent = initialOf(name); letter.setAttribute('aria-hidden', 'true');
  art.appendChild(letter);
  if (station.image && /^https?:\/\//.test(station.image)) {
    const img = document.createElement('img');
    img.alt = ''; img.loading = 'lazy'; img.decoding = 'async'; img.referrerPolicy = 'no-referrer';
    img.src = station.image;
    img.addEventListener('error', () => img.remove());
    art.appendChild(img);
  }
  return art;
}

/** Build one station cube. Queue is passed to the player for next/prev. */
export function createStationTile(station, { queue = [], compact = false } = {}) {
  const state = getState();
  const name = safeText(cleanStationName(station.name), 120);
  const tile = document.createElement('article');
  tile.className = 'rf-tile';
  tile.tabIndex = 0;
  tile.setAttribute('aria-label', `${name}. Press Enter to play.`);
  tile.dataset.stationId = station.id;
  tile.dataset.active = String(Boolean(state.currentStation && state.currentStation.id === station.id));
  tile.dataset.glow = String(isGlowStation(station.name));
  const top = document.createElement('div'); top.className = 'rf-tile-top';
  top.appendChild(makeArt(station, name));
  const meta = document.createElement('div'); meta.className = 'rf-tile-meta';
  const title = document.createElement('div'); title.className = 'rf-tile-name'; title.textContent = name;
  const sub = document.createElement('div'); sub.className = 'rf-tile-sub'; sub.textContent = `${safeText(station.genre || 'Radio', 40)} · ${shortenCountryName(station.country)}`;
  meta.append(title, sub); top.appendChild(meta); tile.appendChild(top);
  const badges = document.createElement('div'); badges.className = 'rf-badges';
  const genre = document.createElement('button'); genre.type = 'button'; genre.className = 'rf-badge'; genre.textContent = safeText(station.genre || 'Radio', 30); genre.title = 'Open genre';
  genre.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:navigate', { path: `/genre/${encodeURIComponent(station.genre || 'Radio')}` }); });
  const country = document.createElement('button'); country.type = 'button'; country.className = 'rf-badge'; country.textContent = shortenCountryName(station.country); country.title = 'Open country';
  country.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:navigate', { path: `/country/${encodeURIComponent(station.country || 'Unknown')}` }); });
  const bitrate = document.createElement('span'); bitrate.className = 'rf-badge'; bitrate.textContent = formatBitrate(station.bitrate);
  badges.append(genre, country, bitrate);
  if (compact) { tile.appendChild(badges); }
  else { tile.appendChild(badges); }
  const actions = document.createElement('div'); actions.className = 'rf-tile-actions';
  const fav = document.createElement('button'); fav.type = 'button'; fav.className = 'rf-fav';
  const isFav = state.favorites.some((s) => s.id === station.id);
  fav.setAttribute('aria-pressed', String(isFav)); fav.setAttribute('aria-label', isFav ? 'Remove from favorites' : 'Add to favorites');
  fav.textContent = isFav ? '★' : '☆';
  fav.addEventListener('click', (e) => {
    e.stopPropagation();
    const current = getState();
    const has = current.favorites.some((s) => s.id === station.id);
    const next = has ? current.favorites.filter((s) => s.id !== station.id) : [station, ...current.favorites].slice(0, 200);
    dispatch({ favorites: next });
    emit('rf:toast', { message: has ? `Removed ${name} from favorites` : `Added ${name} to favorites`, kind: has ? 'info' : 'ok' });
  });
  const play = document.createElement('button'); play.type = 'button'; play.className = 'rf-tile-play';
  const active = state.currentStation && state.currentStation.id === station.id;
  play.textContent = active ? 'Selected' : 'Play';
  play.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:play-station', { station, queue: queue.length ? queue : [station] }); });
  actions.append(fav, play); tile.appendChild(actions);
  const playIt = () => {
    const current = getState();
    if (current.currentStation && current.currentStation.id === station.id) emit('rf:player-toggle');
    else emit('rf:play-station', { station, queue: queue.length ? queue : [station] });
  };
  tile.addEventListener('click', playIt);
  tile.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); playIt(); } });
  return tile;
}
