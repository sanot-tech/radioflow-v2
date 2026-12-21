/* 🧊 CUBE: visualizer | 📅 2026-12-21 | 🎯 real color-music canvas; rAF only while playing, no fake data, no timers */
import { getState, subscribe, dispatch } from './cube-state.js';
import { on } from './cube-events.js';
import { readSpectrum } from './cube-audio-engine.js';
import { createBandMap, levelsFromBytes, smoothLevels } from './cube-spectrum-map.js';
import { VISUALIZER_MODES, paletteFor, drawIdle, drawFrame } from './cube-visualizer-draw.js';

const BARS = 40;
const BIN_COUNT = 512;
let canvas = null; let g = null; let map = null; let bytes = null; let previous = null;
let peaks = null; let raw = null; let phase = 'paused'; let raf = 0; let last = 0; let frame = 0; let W = 0; let H = 0; let hiddenByCenter = false;

function mirrorMini() {
  const mini = document.getElementById('rf-viz-mini-canvas'); if (!mini || !canvas) return;
  const mctx = mini.getContext('2d'); if (!mctx) return;
  mctx.clearRect(0, 0, mini.width, mini.height); mctx.drawImage(canvas, 0, 0, mini.width, mini.height);
}
function paintIdle() { drawIdle(g, W, H); mirrorMini(); }
function draw(dt) {
  if (!g || !canvas) return;
  if (!bytes || !readSpectrum(bytes)) { paintIdle(); return; }
  const state = getState();
  levelsFromBytes(bytes, map, raw);
  smoothLevels(raw, previous, peaks, Math.min(0.05, dt || 0.016));
  drawFrame(g, W, H, state.settings.visualizerMode || 'cubes', paletteFor(state.settings.palette), previous, peaks);
  mirrorMini();
}
function resize() {
  if (!canvas || !g) return;
  const rect = canvas.parentElement.getBoundingClientRect();
  W = Math.max(200, rect.width); H = Math.max(120, rect.height);
  const rawDpr = Math.min(2, window.devicePixelRatio || 1);
  const state = getState();
  const budget = state.settings && state.settings.quality === 'economy' ? 650000 : 1500000;
  const dpr = Math.max(0.75, Math.min(rawDpr, Math.sqrt(budget / Math.max(1, W * H))));
  canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr);
  g.setTransform(dpr, 0, 0, dpr, 0, 0);
  if (phase !== 'playing') paintIdle(); else draw(0.016);
}
function loop(now) {
  raf = 0;
  if (phase !== 'playing' || document.hidden || hiddenByCenter) return;
  const dt = last ? (now - last) / 1000 : 0.016; last = now; frame += 1;
  const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (!reduced || frame % 3 === 0) draw(dt);
  raf = requestAnimationFrame(loop);
}
function ensureLoop() {
  if (phase !== 'playing' || document.hidden || hiddenByCenter) { if (raf) cancelAnimationFrame(raf); raf = 0; if (g && !hiddenByCenter) paintIdle(); return; }
  last = 0; if (!raf) raf = requestAnimationFrame(loop);
}
function syncMode() {
  const label = document.getElementById('rf-stage-mode');
  if (label) label.textContent = (getState().settings.visualizerMode || 'cubes').toUpperCase();
}
export function initVisualizer() {
  const root = document.getElementById('rf-visualizer'); if (!root) return;
  canvas = document.createElement('canvas'); canvas.setAttribute('role', 'img'); canvas.setAttribute('aria-label', 'Live audio spectrum color music'); canvas.title = 'Click to cycle visualizer mode';
  root.appendChild(canvas); g = canvas.getContext('2d');
  map = createBandMap(BARS, BIN_COUNT); bytes = new Uint8Array(BIN_COUNT); previous = new Float32Array(BARS); peaks = new Float32Array(BARS); raw = new Float32Array(BARS);
  canvas.addEventListener('click', () => { const now = getState().settings.visualizerMode || 'cubes'; const idx = VISUALIZER_MODES.indexOf(now); dispatch({ settings: { visualizerMode: VISUALIZER_MODES[(idx + 1) % VISUALIZER_MODES.length] } }); });
  on('rf:player', (event) => { phase = (event.detail && event.detail.phase) || 'paused'; if (phase === 'playing') ensureLoop(); else { if (raf) cancelAnimationFrame(raf); raf = 0; if (g) paintIdle(); } });
  on('visibilitychange', ensureLoop);
  subscribe((state) => { const wasHidden = hiddenByCenter; hiddenByCenter = Boolean(state.audioCenter && state.audioCenter.open); if (hiddenByCenter) { if (raf) cancelAnimationFrame(raf); raf = 0; } else if (wasHidden) ensureLoop(); syncMode(); }); syncMode();
  if (typeof ResizeObserver === 'function') { const ro = new ResizeObserver(resize); ro.observe(root); }
  resize();
}
