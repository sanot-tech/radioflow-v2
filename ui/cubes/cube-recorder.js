/* 🧊 CUBE: recorder | 📅 2026-12-21 | 🎯 user-initiated WebM recording of current stream; event-driven, no timers */
import { getState, dispatch } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { cleanStationName } from './cube-format.js';

let recorder = null;
let chunks = [];
let active = false;
let startedAt = 0;
let activeStation = '';

function emitState() { emit('rf:recording', { active, station: activeStation }); }

function stop() {
  if (!recorder) { active = false; emitState(); return; }
  try { recorder.stop(); } catch { active = false; emitState(); }
}

function start() {
  const el = document.getElementById('rf-audio');
  const station = getState().currentStation;
  if (!el || !station) { emit('rf:toast', { message: 'Start a station before recording', kind: 'info' }); return; }
  if (typeof el.captureStream !== 'function' || typeof window.MediaRecorder !== 'function') {
    emit('rf:toast', { message: 'Recording is not supported by this browser', kind: 'error' });
    return;
  }
  try {
    const stream = el.captureStream();
    const mime = window.MediaRecorder.isTypeSupported && window.MediaRecorder.isTypeSupported('audio/webm;codecs=opus') ? 'audio/webm;codecs=opus' : 'audio/webm';
    recorder = new window.MediaRecorder(stream, { mimeType: mime });
    chunks = [];
    startedAt = Date.now();
    activeStation = cleanStationName(station.name);
    recorder.ondataavailable = (event) => { if (event.data && event.data.size > 0) chunks.push(event.data); };
    recorder.onstop = () => {
      const blob = new Blob(chunks, { type: 'audio/webm' });
      const name = `${activeStation.replace(/[^a-z0-9]+/gi, '_').toLowerCase() || 'radio'}_radioflow.webm`;
      if (blob.size > 0) {
        const url = URL.createObjectURL(blob);
        const link = document.createElement('a');
        link.href = url; link.download = name; link.rel = 'noopener';
        document.body.appendChild(link); link.click(); link.remove();
        const saved = { id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`, name, createdAt: new Date().toISOString(), size: blob.size, station: activeStation };
        dispatch({ recordings: [saved, ...getState().recordings].slice(0, 20) });
        emit('rf:toast', { message: `Recording saved: ${name}`, kind: 'ok' });
      } else {
        emit('rf:toast', { message: 'Nothing was recorded (stream not playing)', kind: 'error' });
      }
      active = false; recorder = null; chunks = []; emitState();
    };
    recorder.start();
    active = true;
    emitState();
    emit('rf:toast', { message: `Recording ${activeStation}… press the record button to stop`, kind: 'info' });
  } catch (err) {
    active = false; recorder = null;
    emit('rf:toast', { message: `Recording failed: ${err.message}`, kind: 'error' });
    emitState();
  }
}

export function initRecorder() {
  on('rf:record-toggle', () => { if (active) stop(); else start(); });
  on('rf:player', (event) => {
    if (active && event.detail && event.detail.phase === 'error') stop();
  });
  emitState();
}
