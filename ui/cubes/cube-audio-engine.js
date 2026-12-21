/* 🧊 CUBE: audio-engine | 📅 2026-12-21 | 🎯 graph lifecycle + persisted settings application; no per-sample JS */
import { getState, subscribe } from './cube-state.js';
import { emit } from './cube-events.js';
import { buildGraph } from './cube-audio-graph.js';

let audioEl = null;
let ctx = null;
let nodes = null;
let freq = null;
let ready = false;

/** Build the graph once. Native Web Audio nodes do the DSP on the audio thread. */
function build() {
  if (ctx || !audioEl) return;
  const AC = window.AudioContext || window.webkitAudioContext;
  if (!AC) return;
  ctx = new AC({ latencyHint: 'interactive' });
  nodes = buildGraph(ctx, audioEl);
  freq = new Uint8Array(nodes.analyser.frequencyBinCount);
  ready = true;
  apply(getState());
  emit('rf:audio-ready', { ready: true });
}

/** Create the context on the first user gesture; safe to call repeatedly. */
export function ensureAudioGraph(audio) {
  if (audio) audioEl = audio;
  build();
  if (ctx && ctx.state === 'suspended') ctx.resume().catch(() => {});
  if (nodes) apply(getState());
  return ctx;
}

/** Apply persisted eq/enhancer/volume to existing nodes; no-op before build. */
export function apply(state) {
  if (!nodes && audioEl) { audioEl.volume = Math.max(0, Math.min(1, state.muted ? 0 : state.volume)); return; }
  if (!nodes) return;
  const eq = state && state.eq ? state.eq : null;
  const enh = state && state.enhancer ? state.enhancer : null;
  if (eq && Array.isArray(eq.gains)) {
    nodes.filters.forEach((f, i) => { f.gain.value = Math.max(-12, Math.min(12, Number(eq.gains[i]) || 0)); });
  }
  if (enh) {
    const exc = enh.exciter ? Math.max(0, Math.min(1, Number(enh.exciterAmount) || 0)) : 0;
    nodes.wet.gain.value = exc * 0.5;
    nodes.shaper.oversample = state.settings && state.settings.quality === 'economy' ? 'none' : '2x';
    nodes.bass.gain.value = enh.bass ? Math.max(0, Math.min(1, Number(enh.bassAmount) || 0)) * 8 : 0;
    nodes.preamp.gain.value = 0.88 - exc * 0.08;
    if (enh.maximizer) {
      nodes.comp.threshold.value = -16; nodes.comp.knee.value = 18; nodes.comp.ratio.value = 4;
      nodes.comp.attack.value = 0.004; nodes.comp.release.value = 0.18;
    } else {
      nodes.comp.threshold.value = 0; nodes.comp.knee.value = 0; nodes.comp.ratio.value = 1;
    }
  }
  if (audioEl) audioEl.volume = 1;
  nodes.master.gain.value = Math.max(0, Math.min(1, Number(state.volume) || 0)) * (state.muted ? 0 : 1);
}

/** Fill caller-owned buffer from the analyser; returns false until graph exists. */
export function readSpectrum(target) {
  if (!ready || !nodes || !freq || !target) return false;
  nodes.analyser.getByteFrequencyData(freq);
  const n = Math.min(target.length, freq.length);
  target.set(freq.subarray(0, n));
  return true;
}

export function audioDebug() {
  return { built: Boolean(ctx), ready, contextState: ctx ? ctx.state : 'none', fftSize: nodes ? nodes.analyser.fftSize : 0, bins: freq ? freq.length : 0 };
}

subscribe((state) => apply(state));
