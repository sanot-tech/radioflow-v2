/* 🧊 CUBE: player | 📅 2026-12-21 | 🎯 event-driven audio state machine; no timers, persisted intent, gesture resume */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { ensureAudioGraph } from './cube-audio-engine.js';
import { streamUrl } from './cube-api.js';
import { bindAudioEvents, errorText, armGestureResume } from './cube-player-transport.js';

const audio = () => document.getElementById('rf-audio');
let switching = false;
let currentPhase = 'idle';
let cancelGesture = null;
let failures = 0;

function setPhase(phase, error = '') {
  currentPhase = phase;
  emit('rf:player', { phase, station: getState().currentStation, error });
}
function handleError(message) {
  setPhase('error', message);
  emit('rf:toast', { message: `Radio error: ${message}`, kind: 'error' });
}
function addRecent(station) {
  return [station, ...getState().recent.filter((s) => s.id !== station.id)].slice(0, 8);
}
function reconnect() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station || failures >= 2) return false;
  failures += 1; switching = true;
  el.src = streamUrl(station.stream); el.load(); playCurrent();
  return true;
}
function playCurrent() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station) { emit('rf:toast', { message: 'Choose a station first', kind: 'info' }); return; }
  ensureAudioGraph(el);
  setPhase('loading');
  const promise = el.play();
  if (promise && typeof promise.catch === 'function') {
    promise.catch((err) => {
      if (err && err.name === 'NotAllowedError') { setPhase('paused'); if (!cancelGesture) cancelGesture = armGestureResume(playCurrent); return; }
      if (err && err.name === 'AbortError') return;
      handleError(err && err.message ? err.message : 'play failed');
    });
  }
}
function selectStation(station, { queue, autoplay = true } = {}) {
  const el = audio();
  if (!el || !station || !station.stream) { emit('rf:toast', { message: 'Station has no stream', kind: 'error' }); return; }
  const currentQueue = Array.isArray(queue) && queue.length ? queue.slice(0, 60) : getState().queue;
  dispatch({ currentStation: station, queue: currentQueue, recent: addRecent(station), wasPlaying: autoplay });
  switching = true;
  el.src = streamUrl(station.stream);
  el.load();
  if (autoplay) { ensureAudioGraph(el); playCurrent(); } else setPhase('paused');
}
function toggle() {
  const el = audio(); const station = getState().currentStation;
  if (!el || !station) { emit('rf:toast', { message: 'Choose a station to start listening', kind: 'info' }); return; }
  if (currentPhase === 'playing') { el.pause(); return; }
  if (currentPhase === 'error' || !el.src) { el.src = streamUrl(station.stream); el.load(); }
  playCurrent();
}
function step(direction) {
  const state = getState();
  const list = state.queue.length ? state.queue : (state.stationsCache.items || []);
  if (!list.length) { emit('rf:toast', { message: 'Playlist is empty', kind: 'info' }); return; }
  const current = state.currentStation ? state.currentStation.id : '';
  const index = Math.max(0, list.findIndex((s) => s.id === current));
  selectStation(list[(index + direction + list.length) % list.length], { queue: list, autoplay: true });
}
function bindAudio() {
  const el = audio(); if (!el) return;
  bindAudioEvents(el, {
    onPlaying() { failures = 0; switching = false; dispatch({ wasPlaying: true }); setPhase('playing'); },
    onWaiting() { if (!switching && currentPhase === 'playing') setPhase('loading'); },
    onStalled() { if (!switching && getState().currentStation) setPhase('loading'); },
    onPause() { if (switching || el.ended || currentPhase === 'error') return; dispatch({ wasPlaying: false }); setPhase('paused'); },
    onEnded() { if (reconnect()) return; dispatch({ wasPlaying: false }); setPhase('paused'); },
    onError() { if ((switching && !el.src) || !getState().currentStation) return; if (reconnect()) return; dispatch({ wasPlaying: false }); handleError(errorText(el)); },
  });
}
function restore() {
  const state = getState(); const el = audio(); if (!el) return;
  if (state.currentStation) {
    el.src = streamUrl(state.currentStation.stream);
    setPhase('paused');
    if (state.wasPlaying) { cancelGesture = armGestureResume(() => { if (getState().currentStation && currentPhase !== 'playing') playCurrent(); }); }
  } else setPhase('idle');
}
export function initPlayer() {
  bindAudio();
  on('rf:play-station', (event) => { const d = event.detail || {}; if (d.station) selectStation(d.station, { queue: d.queue, autoplay: d.autoplay !== false }); });
  on('rf:player-toggle', toggle);
  on('rf:player-prev', () => step(-1));
  on('rf:player-next', () => step(1));
  on('rf:player-retry', () => { const s = getState().currentStation; if (s) selectStation(s, { queue: getState().queue, autoplay: true }); });
  restore();
}
