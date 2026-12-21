/* 🧊 CUBE: center-canvas | 📅 2026-12-21 | 🎯 big Audio Center canvas: real FFT, adaptive size, rAF only while open and playing */
import { getState } from './cube-state.js';
import { readSpectrum } from './cube-audio-engine.js';
import { createBandMap, levelsFromBytes, smoothLevels } from './cube-spectrum-map.js';
import { paletteFor, drawIdle, drawFrame } from './cube-visualizer-draw.js';

const BARS = 56; const BINS = 512;
export function createCenterCanvas(canvas) {
  const g = canvas.getContext('2d');
  const map = createBandMap(BARS, BINS); const bytes = new Uint8Array(BINS);
  const prev = new Float32Array(BARS); const peaks = new Float32Array(BARS); const raw = new Float32Array(BARS);
  let W = 0; let H = 0; let raf = 0; let last = 0; let active = false; let frame = 0;
  function draw(dt) {
    if (!g) return;
    if (!W || !H) return;
    if (!readSpectrum(bytes)) { drawIdle(g, W, H); return; }
    const s = getState(); levelsFromBytes(bytes, map, raw); smoothLevels(raw, prev, peaks, Math.min(0.05, dt || 0.016));
    drawFrame(g, W, H, s.settings.visualizerMode || 'cubes', paletteFor(s.settings.palette), prev, peaks);
  }
  function redraw() { if (!g) return; if (active) draw(0.016); else drawIdle(g, W, H); }
  function measure() {
    if (!g) return;
    const rect = canvas.parentElement ? canvas.parentElement.getBoundingClientRect() : { width: 320, height: 180 };
    const nw = Math.max(240, Math.round(rect.width || 0)); const nh = Math.max(160, Math.round(rect.height || 0));
    if (nw === W && nh === H) return;
    W = nw; H = nh;
    const rawDpr = Math.min(1.5, window.devicePixelRatio || 1);
    const dpr = Math.max(0.75, Math.min(rawDpr, Math.sqrt(1500000 / Math.max(1, W * H))));
    canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr); g.setTransform(dpr, 0, 0, dpr, 0, 0); redraw();
  }
  function loop(now) {
    raf = 0; if (!active || document.hidden) return;
    const dt = last ? (now - last) / 1000 : 0.016; last = now; frame += 1;
    const reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (!reduced || frame % 3 === 0) draw(dt);
    raf = requestAnimationFrame(loop);
  }
  function start() { active = true; last = 0; if (!raf) raf = requestAnimationFrame(loop); }
  function stop() { active = false; if (raf) cancelAnimationFrame(raf); raf = 0; redraw(); }
  if (typeof ResizeObserver === 'function') { const ro = new ResizeObserver(measure); if (canvas.parentElement) ro.observe(canvas.parentElement); }
  measure();
  return { measure, start, stop, redraw };
}
