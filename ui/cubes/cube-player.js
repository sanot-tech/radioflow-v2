/* 🧊 CUBE: player | 📅 2026-12-21 | 🎯 resilient event-driven audio: reconnect only on real end/pause/error, never on normal buffering */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { ensureAudioGraph } from './cube-audio-engine.js';
import { streamUrl } from './cube-api.js';
import { bindAudioEvents, errorText, armGestureResume } from './cube-player-transport.js';
import { addRecent, pickNext } from './cube-player-queue.js';
import { createWatchdog } from './cube-player-watchdog.js';

const audio = () => document.getElementById('rf-audio');
let switching = false; let currentPhase = 'idle'; let cancelGesture = null;
let wantPlaying = false; let failures = 0; let offline = false; let playSeq = 0; let watchdog = null;
const failed = new Set();
function setPhase(phase, error = '') { currentPhase = phase; emit('rf:player', { phase, station: getState().currentStation, error }); }
function handleError(message) { setPhase('error', message); emit('rf:toast', { message: `Radio error: ${message}`, kind: 'error' }); }
function playCurrent() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station) { emit('rf:toast', { message: 'Choose a station first', kind: 'info' }); return; }
  ensureAudioGraph(el); setPhase('loading');
  const seq = ++playSeq; const promise = el.play();
  if (promise && typeof promise.catch === 'function') {
    promise.catch((err) => {
      if (seq !== playSeq) return;
      if (err && err.name === 'NotAllowedError') { setPhase('paused'); if (!cancelGesture) cancelGesture = armGestureResume(() => { wantPlaying = true; playCurrent(); }); return; }
      if (err && err.name === 'AbortError') { if (wantPlaying) queueMicrotask(() => { if (seq === playSeq && wantPlaying) playCurrent(); }); return; }
      onStreamFailure(err && err.message ? err.message : 'play failed');
    });
  }
}
function autoSkip() {
  const state = getState(); const list = state.queue.length ? state.queue : (state.stationsCache.items || []);
  const next = pickNext(list, state.currentStation ? state.currentStation.id : '', [...failed], 1);
  if (!next) return false;
  selectStation(next, { queue: list, autoplay: true, auto: true }); return true;
}
function reconnectNow() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station) return false;
  if (offline || (typeof navigator !== 'undefined' && navigator.onLine === false)) { switching = false; setPhase('loading'); return true; }
  if (failures >= 2) return false;
  failures += 1; switching = true; wantPlaying = true;
  el.src = streamUrl(station.stream); el.load(); playCurrent(); return true;
}
function onStreamFailure(message) {
  const station = getState().currentStation; if (!station) return;
  if (reconnectNow()) return;
  failed.add(station.id);
  if (autoSkip()) return;
  wantPlaying = false; dispatch({ wasPlaying: false }); handleError(message || 'stream stopped');
}
function selectStation(station, { queue, autoplay = true, auto = false } = {}) {
  const el = audio();
  if (!el || !station || !station.stream) { emit('rf:toast', { message: 'This station has no playable stream', kind: 'error' }); return; }
  if (!auto) failed.clear();
  wantPlaying = autoplay; failures = 0;
  const list = Array.isArray(queue) && queue.length ? queue.slice(0, 60) : getState().queue;
  dispatch({ currentStation: station, queue: list, recent: addRecent(getState().recent, station), wasPlaying: autoplay });
  switching = true; el.src = streamUrl(station.stream); el.load();
  if (!auto) emit('rf:view-follow', { selector: '#rf-now-playing' });
  if (autoplay) { ensureAudioGraph(el); playCurrent(); } else setPhase('paused');
}
function toggle() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station) { emit('rf:toast', { message: 'Choose a station to start listening', kind: 'info' }); return; }
  if (currentPhase === 'playing') { wantPlaying = false; dispatch({ wasPlaying: false }); el.pause(); return; }
  failed.clear(); failures = 0; wantPlaying = true; dispatch({ wasPlaying: true });
  if (currentPhase === 'error' || !el.src) { el.src = streamUrl(station.stream); el.load(); }
  playCurrent();
}
function pauseFromSystem() { const el = audio(); if (!el || currentPhase !== 'playing') return; wantPlaying = false; dispatch({ wasPlaying: false }); el.pause(); }
function playFromSystem() { const el = audio(); const station = getState().currentStation; if (!el || !station || currentPhase === 'playing') return; failed.clear(); failures = 0; wantPlaying = true; dispatch({ wasPlaying: true }); if (currentPhase === 'error' || !el.src) { el.src = streamUrl(station.stream); el.load(); } playCurrent(); }
function step(direction) { const state = getState(); const list = state.queue.length ? state.queue : (state.stationsCache.items || []); if (!list.length) { emit('rf:toast', { message: 'Playlist is empty', kind: 'info' }); return; } const next = pickNext(list, state.currentStation ? state.currentStation.id : '', [], direction); if (next) { failed.clear(); selectStation(next, { queue: list, autoplay: true }); } }
function bindAudio() {
  const el = audio(); if (!el) return;
  bindAudioEvents(el, {
    onPlaying() { failures = 0; switching = false; wantPlaying = true; dispatch({ wasPlaying: true }); setPhase('playing'); if (watchdog) watchdog.kick(); },
    onWaiting() { if (!switching && currentPhase === 'playing' && wantPlaying) onStreamFailure('stream stalled'); },
    onPause() { if (switching || el.ended || currentPhase === 'error') return; if (!wantPlaying) { dispatch({ wasPlaying: false }); setPhase('paused'); return; } onStreamFailure('stream paused'); },
    onEnded() { if (switching) return; if (!wantPlaying) { dispatch({ wasPlaying: false }); setPhase('paused'); return; } onStreamFailure('stream ended'); },
    onError() { if ((switching && !el.src) || !getState().currentStation || !wantPlaying) return; onStreamFailure(errorText(el)); },
  });
}
function bindNetwork() { offline = typeof navigator !== 'undefined' && navigator.onLine === false; window.addEventListener('offline', () => { offline = true; if (wantPlaying && getState().currentStation) setPhase('loading'); }); window.addEventListener('online', () => { offline = false; if (wantPlaying && getState().currentStation && currentPhase !== 'playing') { failures = 0; reconnectNow(); } }); }
function restore() {
  const state = getState(); const el = audio(); if (!el) return;
  if (state.currentStation) {
    el.src = streamUrl(state.currentStation.stream); wantPlaying = false; setPhase('paused');
    if (state.wasPlaying) cancelGesture = armGestureResume(() => { if (getState().currentStation && currentPhase !== 'playing') { wantPlaying = true; dispatch({ wasPlaying: true }); playCurrent(); } });
  } else setPhase('idle');
}
export function initPlayer() {
  bindAudio(); bindNetwork();
  watchdog = createWatchdog(audio, () => wantPlaying && currentPhase === 'playing' && !switching && !document.hidden, () => onStreamFailure('stream stalled'));
  on('rf:play-station', (event) => { const d = event.detail || {}; if (d.station) selectStation(d.station, { queue: d.queue, autoplay: d.autoplay !== false }); });
  on('rf:player-toggle', toggle); on('rf:player-pause', pauseFromSystem); on('rf:player-play', playFromSystem);
  on('rf:player-prev', () => step(-1)); on('rf:player-next', () => step(1));
  on('rf:player-retry', () => { const s = getState().currentStation; if (s) { failed.clear(); selectStation(s, { queue: getState().queue, autoplay: true }); } });
  restore();
}
