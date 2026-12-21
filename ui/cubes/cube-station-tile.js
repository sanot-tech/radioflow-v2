/* 🧊 CUBE: station-tile | 📅 2026-12-21 | 🎯 stylized station card: artwork background, genre, compact country/bitrate, play pill and star. */
import { getState, dispatch } from './cube-state.js';
import { emit } from './cube-events.js';
import { icon } from './cube-icons.js';
import { capitalizeWords, cleanStationName, formatBitrate, gradientFor, initialOf, isGlowStation, shortenCountryName, safeText } from './cube-format.js';

function artSrc(station) { const src = station.image || ''; return src.startsWith('/img/') || /^https?:\/\//.test(src) ? src : ''; }
function makeArt(station, name) {
  const art = document.createElement('div'); art.className = 'rf-art'; art.style.background = gradientFor(name);
  const letter = document.createElement('span'); letter.textContent = initialOf(name); letter.setAttribute('aria-hidden', 'true'); art.appendChild(letter);
  const src = artSrc(station);
  if (src) { const img = document.createElement('img'); img.alt = ''; img.loading = 'lazy'; img.decoding = 'async'; img.src = src; img.addEventListener('error', () => img.remove()); art.appendChild(img); }
  return art;
}
/** Build one stylized station card. Queue is passed to the player for next/prev and persisted. */
export function createStationTile(station, { queue = [] } = {}) {
  const state = getState();
  const name = safeText(cleanStationName(station.name), 120);
  const active = Boolean(state.currentStation && state.currentStation.id === station.id);
  const favNow = state.favorites.some((s) => s.id === station.id);
  const tile = document.createElement('article'); tile.className = 'rf-tile'; tile.tabIndex = 0;
  tile.setAttribute('aria-label', `${name}. Press Enter to play.`);
  tile.dataset.stationId = station.id; tile.dataset.active = String(active); tile.dataset.glow = String(isGlowStation(station.name));
  const src = artSrc(station);
  const bg = document.createElement('div'); bg.className = 'rf-tile-bg'; bg.style.backgroundImage = src ? `url("${src.replace(/"/g, '%22')}")` : gradientFor(name); tile.appendChild(bg);

  const top = document.createElement('div'); top.className = 'rf-tile-top';
  const genre = document.createElement('button'); genre.type = 'button'; genre.className = 'rf-badge';
  genre.textContent = capitalizeWords(safeText(station.genre || 'Radio', 26)); genre.title = 'Open genre';
  genre.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:navigate', { path: `/genre/${encodeURIComponent(station.genre || 'Radio')}` }); });
  const fav = document.createElement('button'); fav.type = 'button'; fav.className = 'rf-fav';
  fav.setAttribute('aria-pressed', String(favNow)); fav.setAttribute('aria-label', favNow ? `Remove ${name} from favorites` : `Add ${name} to favorites`);
  fav.appendChild(icon('star', 17));
  fav.addEventListener('click', (e) => {
    e.stopPropagation();
    const current = getState(); const has = current.favorites.some((s) => s.id === station.id);
    dispatch({ favorites: has ? current.favorites.filter((s) => s.id !== station.id) : [station, ...current.favorites].slice(0, 200) });
    emit('rf:toast', { message: has ? `Removed ${name} from favorites` : `Added ${name} to favorites`, kind: has ? 'info' : 'ok' });
  });
  top.append(genre, fav); tile.appendChild(top);

  const body = document.createElement('div'); body.className = 'rf-tile-body';
  const artWrap = document.createElement('div'); artWrap.className = 'rf-art-wrap';
  artWrap.appendChild(makeArt(station, name));
  const hover = document.createElement('span'); hover.className = 'rf-art-overlay'; hover.appendChild(icon(active ? 'pause' : 'play', 22)); artWrap.appendChild(hover);
  if (active) artWrap.appendChild(Object.assign(document.createElement('span'), { className: 'rf-art-dot' }));
  body.appendChild(artWrap);
  const meta = document.createElement('div'); meta.className = 'rf-tile-meta';
  const title = document.createElement('div'); title.className = 'rf-tile-name'; title.textContent = name;
  const sub = document.createElement('div'); sub.className = 'rf-tile-sub';
  const tags = safeText(station.tags || '', 80).split(',').map((t) => t.trim()).filter(Boolean).slice(0, 2).join(' · ');
  sub.textContent = tags ? capitalizeWords(tags) : 'Live radio';
  const loc = document.createElement('div'); loc.className = 'rf-tile-loc';
  const country = document.createElement('button'); country.type = 'button'; country.className = 'rf-badge'; country.title = 'Open country';
  country.append(icon('globe', 12), document.createTextNode(shortenCountryName(station.country)));
  country.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:navigate', { path: `/country/${encodeURIComponent(station.country || 'Unknown')}` }); });
  const bitrate = document.createElement('span'); bitrate.className = 'rf-bitrate'; bitrate.textContent = formatBitrate(station.bitrate);
  loc.append(country, bitrate); meta.append(title, sub, loc); body.appendChild(meta); tile.appendChild(body);

  const actions = document.createElement('div'); actions.className = 'rf-tile-actions';
  const play = document.createElement('button'); play.type = 'button'; play.className = 'rf-tile-play';
  play.append(icon(active ? 'pause' : 'play', 15), document.createTextNode(active ? 'Pause' : 'Play'));
  play.addEventListener('click', (e) => { e.stopPropagation(); emit('rf:play-station', { station, queue: queue.length ? queue : [station] }); });
  actions.appendChild(play); tile.appendChild(actions);

  const playIt = () => {
    const current = getState();
    if (current.currentStation && current.currentStation.id === station.id) emit('rf:player-toggle');
    else emit('rf:play-station', { station, queue: queue.length ? queue : [station] });
  };
  tile.addEventListener('click', playIt);
  tile.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); playIt(); } });
  return tile;
}
