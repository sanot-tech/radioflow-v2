/* 🧊 CUBE: player-ui | 📅 2026-12-21 | 🎯 bottom player bar in the classic style: station, transport, equalizer bars, volume */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { icon } from './cube-icons.js';
import { cleanStationName, formatBitrate, gradientFor, initialOf, shortenCountryName } from './cube-format.js';

let root = null; let els = {}; let phase = 'idle';
function setIcon(btn, name, size = 18) { btn.innerHTML = ''; btn.appendChild(icon(name, size)); }
function bind() {
  root.innerHTML = `
    <div class="rf-player-now"><div class="rf-art" data-art></div><div style="min-width:0"><div class="rf-player-title" data-title>Pick a station</div><div class="rf-player-sub" data-sub>Choose a station to start listening</div></div></div>
    <div class="rf-player-controls">
      <button class="rf-pbtn" type="button" data-player="prev" aria-label="Previous station"></button>
      <button class="rf-pbtn rf-pbtn-main" type="button" data-player="toggle" aria-label="Play"></button>
      <button class="rf-pbtn" type="button" data-player="next" aria-label="Next station"></button>
    </div>
    <div class="rf-player-side">
      <span class="rf-mini-viz" id="rf-viz-mini" aria-hidden="true"><canvas id="rf-viz-mini-canvas" width="224" height="72"></canvas></span>
      <span class="rf-sr" data-status aria-live="polite">Ready</span>
      <span class="rf-player-error" data-error hidden></span>
      <div class="rf-volume-row"><button class="rf-pbtn" type="button" data-player="mute" aria-label="Mute or unmute" style="min-width:34px;min-height:34px"></button><input class="rf-range" data-volume type="range" min="0" max="100" value="72" aria-label="Volume"></div>
      <button class="rf-pbtn" type="button" data-player="center" aria-label="Open Audio Center" title="Audio Center"></button>
    </div>`;
  els = {
    art: root.querySelector('[data-art]'), title: root.querySelector('[data-title]'), sub: root.querySelector('[data-sub]'),
    play: root.querySelector('[data-player="toggle"]'), prev: root.querySelector('[data-player="prev"]'), next: root.querySelector('[data-player="next"]'),
    status: root.querySelector('[data-status]'), error: root.querySelector('[data-error]'),
    volume: root.querySelector('[data-volume]'), mute: root.querySelector('[data-player="mute"]'), center: root.querySelector('[data-player="center"]'),
  };
  setIcon(els.prev, 'prev', 18); setIcon(els.next, 'next', 18); setIcon(els.play, 'play', 20); setIcon(els.center, 'expand', 18);
  root.addEventListener('click', (event) => {
    const btn = event.target.closest('[data-player]');
    if (!btn) return;
    const action = btn.dataset.player;
    if (action === 'prev') emit('rf:player-prev');
    else if (action === 'next') emit('rf:player-next');
    else if (action === 'toggle') emit('rf:player-toggle');
    else if (action === 'mute') dispatch({ muted: !getState().muted });
    else if (action === 'center') { if (getState().currentStation) emit('rf:audio-center-toggle'); else emit('rf:toast', { message: 'Choose a station first', kind: 'info' }); }
  });
  els.volume.addEventListener('input', () => dispatch({ volume: Math.max(0, Math.min(1, Number(els.volume.value) / 100)) }));
}
function paintStation(state) {
  const station = state.currentStation;
  if (!station) { els.art.innerHTML = ''; els.art.style.background = 'linear-gradient(135deg,#172033,#0b1019)'; els.art.textContent = 'R'; els.title.textContent = 'Pick a station'; els.sub.textContent = 'Choose a station to start listening'; return; }
  const name = cleanStationName(station.name);
  els.art.innerHTML = ''; els.art.style.background = gradientFor(name);
  const letter = document.createElement('span'); letter.textContent = initialOf(name); letter.setAttribute('aria-hidden', 'true'); els.art.appendChild(letter);
  const src = station.image || '';
  if (src.startsWith('/') || /^https?:\/\//.test(src)) { const img = document.createElement('img'); img.alt = ''; img.decoding = 'async'; img.src = src; img.addEventListener('error', () => img.remove()); els.art.appendChild(img); }
  els.title.textContent = name;
  els.sub.textContent = `${station.genre || 'Radio'} · ${shortenCountryName(station.country)} · ${formatBitrate(station.bitrate)}`;
}
function paintPhase(state) {
  const labels = { idle: 'Ready', loading: 'Connecting…', playing: 'Playing', paused: 'Paused', error: 'Could not play this station' };
  els.status.textContent = labels[phase] || 'Ready';
  setIcon(els.play, phase === 'playing' ? 'pause' : 'play', 20);
  els.play.setAttribute('aria-label', phase === 'playing' ? 'Pause' : 'Play');
  els.error.hidden = phase !== 'error';
  els.error.innerHTML = '';
  if (phase === 'error') {
    const text = document.createElement('span'); text.textContent = state.currentStation ? "Couldn't play this station" : 'No station selected';
    const retry = document.createElement('button'); retry.type = 'button'; retry.textContent = 'Try again'; retry.addEventListener('click', () => emit('rf:player-retry'));
    els.error.append(text, retry);
  }
}
function paintState(state) {
  paintStation(state);
  setIcon(els.mute, state.muted ? 'mute' : 'volume', 17);
  els.mute.setAttribute('aria-label', state.muted ? 'Unmute' : 'Mute');
  els.volume.value = String(Math.round((state.volume || 0) * 100));
  paintPhase(state);
}
export function initPlayerUi() {
  root = document.getElementById('rf-player-ui'); if (!root) return;
  bind();
  on('rf:player', (event) => { phase = (event.detail && event.detail.phase) || 'idle'; paintPhase(getState()); });
  subscribe(paintState); paintState(getState());
}
