/* 🧊 CUBE: player-ui | 📅 2026-12-21 | 🎯 bottom player bar; commands only via events, state only via subscribe */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { cleanStationName, formatBitrate, gradientFor, initialOf, shortenCountryName } from './cube-format.js';

let root = null;
let els = {};
let phase = 'idle';
let recording = false;

function bind() {
  root.innerHTML = `
    <div class="rf-player-now"><div class="rf-art" data-art></div><div style="min-width:0"><div class="rf-player-title" data-title>Pick a station</div><div class="rf-player-sub" data-sub>Press play on any station cube</div></div></div>
    <div class="rf-player-controls">
      <button class="rf-pbtn" type="button" data-player="prev" aria-label="Previous station">⏮</button>
      <button class="rf-pbtn rf-pbtn-main" type="button" data-player="toggle" aria-label="Play or pause">▶</button>
      <button class="rf-pbtn" type="button" data-player="next" aria-label="Next station">⏭</button>
      <button class="rf-pbtn" type="button" data-player="record" aria-label="Record and download current stream" data-recording="false">●</button>
      <button class="rf-pbtn" type="button" data-player="eq" aria-label="Open equalizer">EQ</button>
    </div>
    <div class="rf-player-side">
      <div class="rf-player-status"><span class="rf-status-pill" data-status data-phase="idle"><span class="rf-wave" aria-hidden="true"><i></i><i></i><i></i></span><span data-status-text>READY</span></span><span data-retry-slot></span></div>
      <div class="rf-volume-row"><button class="rf-pbtn" type="button" data-player="mute" aria-label="Mute or unmute" style="min-width:36px;min-height:36px;font-size:13px">🔊</button><input class="rf-range" data-volume type="range" min="0" max="100" value="72" aria-label="Volume"><span class="rf-muted" data-vol-label style="font-family:var(--mono);font-size:11px;width:32px;text-align:right">72%</span></div>
    </div>`;
  els = {
    art: root.querySelector('[data-art]'), title: root.querySelector('[data-title]'), sub: root.querySelector('[data-sub]'),
    play: root.querySelector('[data-player="toggle"]'), status: root.querySelector('[data-status]'), statusText: root.querySelector('[data-status-text]'),
    retry: root.querySelector('[data-retry-slot]'), volume: root.querySelector('[data-volume]'), mute: root.querySelector('[data-player="mute"]'),
    volLabel: root.querySelector('[data-vol-label]'), record: root.querySelector('[data-player="record"]'),
  };
  root.addEventListener('click', (event) => {
    const btn = event.target.closest('[data-player]');
    if (!btn) return;
    const action = btn.getAttribute('data-player');
    if (action === 'prev') emit('rf:player-prev');
    else if (action === 'next') emit('rf:player-next');
    else if (action === 'toggle') emit('rf:player-toggle');
    else if (action === 'record') emit('rf:record-toggle');
    else if (action === 'eq') emit('rf:eq-toggle');
    else if (action === 'mute') dispatch({ muted: !getState().muted });
  });
  els.volume.addEventListener('input', () => dispatch({ volume: Math.max(0, Math.min(1, Number(els.volume.value) / 100)) }));
  root.addEventListener('click', (event) => {
    if (event.target.closest('[data-retry]')) emit('rf:player-retry');
  });
}

function paintStation(state) {
  const station = state.currentStation;
  if (!station) {
    els.art.style.background = 'linear-gradient(135deg,#172033,#0b1019)'; els.art.textContent = 'R';
    els.title.textContent = 'Pick a station'; els.sub.textContent = 'Press play on any station cube'; return;
  }
  const name = cleanStationName(station.name);
  els.art.style.background = gradientFor(name); els.art.textContent = initialOf(name);
  els.title.textContent = name;
  els.sub.textContent = `${station.genre || 'Radio'} · ${shortenCountryName(station.country)} · ${formatBitrate(station.bitrate)}`;
}
function paintPhase(state) {
  const labels = { idle: 'READY', loading: 'BUFFERING', playing: 'LIVE', paused: 'PAUSED', error: 'ERROR' };
  els.status.dataset.phase = phase;
  els.statusText.textContent = labels[phase] || 'READY';
  els.play.textContent = phase === 'playing' ? '⏸' : '▶';
  els.play.setAttribute('aria-label', phase === 'playing' ? 'Pause' : 'Play');
  if (phase === 'error') {
    els.statusText.textContent = `ERROR — ${state.currentStation ? 'stream unavailable' : 'no station'}`;
    if (!els.retry.querySelector('[data-retry]')) {
      const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-btn rf-btn-ghost'; btn.dataset.retry = '1'; btn.textContent = 'Retry'; btn.style.minHeight = '26px'; btn.style.padding = '2px 8px'; btn.style.fontSize = '11px';
      els.retry.appendChild(btn);
    }
  } else { els.retry.textContent = ''; }
  els.record.dataset.recording = String(recording);
  els.record.setAttribute('aria-label', recording ? 'Stop recording' : 'Record and download current stream');
}
function paintState(state) {
  paintStation(state);
  paintPhase(state);
  els.volume.value = String(Math.round((state.volume || 0) * 100));
  els.mute.textContent = state.muted ? '🔇' : '🔊';
  els.volLabel.textContent = `${state.muted ? 0 : Math.round((state.volume || 0) * 100)}%`;
}

export function initPlayerUi() {
  root = document.getElementById('rf-player-ui');
  if (!root) return;
  bind();
  on('rf:player', (event) => { phase = (event.detail && event.detail.phase) || 'idle'; paintPhase(getState()); });
  on('rf:recording', (event) => { recording = Boolean(event.detail && event.detail.active); paintPhase(getState()); });
  subscribe(paintState);
  paintState(getState());
}
