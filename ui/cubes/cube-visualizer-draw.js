/* 🧊 CUBE: visualizer-draw | 📅 2026-12-21 | 🎯 canvas paint: base modes plus five lightweight presets; no allocations per frame */
import { EXTRA_MODES, drawExtra } from './cube-visualizer-extra.js';
export const VISUALIZER_MODES = ['cubes', 'bars', 'wave', ...EXTRA_MODES];
export const PALETTES = {
  aurora: ['#55e6ff', '#4f8dff', '#8a7dff', '#c77dff', '#ff7ad9'],
  ember: ['#ffd166', '#ff9f43', '#ff6b6b', '#ff4d9d', '#c445ff'],
  ocean: ['#5ef2d6', '#39d5ff', '#3f8cff', '#5a6bff', '#9a7bff'],
};
export function paletteFor(name) { return PALETTES[name] || PALETTES.aurora; }
function grid(g, W, H) {
  g.clearRect(0, 0, W, H); g.fillStyle = '#060911'; g.fillRect(0, 0, W, H);
  g.strokeStyle = 'rgba(124,156,255,0.07)'; g.lineWidth = 1;
  for (let x = 0; x <= W; x += 48) { g.beginPath(); g.moveTo(x + 0.5, 0); g.lineTo(x + 0.5, H); g.stroke(); }
  for (let y = 0; y <= H; y += 48) { g.beginPath(); g.moveTo(0, y + 0.5); g.lineTo(W, y + 0.5); g.stroke(); }
}
export function drawIdle(g, W, H) {
  const colors = paletteFor('aurora'); grid(g, W, H); const bw = W / 40;
  for (let i = 0; i < 40; i += 1) { const h = 8 + ((i * 37) % 26); g.fillStyle = colors[i % colors.length] + '22'; g.fillRect(i * bw + bw * 0.2, H - h, bw * 0.6, h); }
}
export function drawFrame(g, W, H, mode, colors, levels, peaks) {
  grid(g, W, H);
  const bars = levels.length; const bw = W / bars;
  if (mode === 'wave') {
    g.beginPath();
    for (let i = 0; i < bars; i += 1) { const x = i * bw + bw / 2; const y = H - 18 - levels[i] * (H - 46); if (i === 0) g.moveTo(x, y); else g.lineTo(x, y); }
    g.strokeStyle = colors[1]; g.lineWidth = 2; g.stroke();
  } else if (mode === 'bars') {
    for (let i = 0; i < bars; i += 1) {
      const bh = 6 + levels[i] * (H - 34); const x = i * bw + bw * 0.18; const w = Math.max(2, bw * 0.64);
      const grad = g.createLinearGradient(0, H, 0, H - bh); grad.addColorStop(0, colors[i % colors.length]); grad.addColorStop(1, '#ffffff');
      g.fillStyle = grad; g.globalAlpha = 0.82; g.beginPath(); g.roundRect(x, H - bh, w, bh, Math.min(4, w / 2)); g.fill(); g.globalAlpha = 1;
      g.fillStyle = colors[(i + 2) % colors.length]; g.fillRect(x - 1, H - 6 - peaks[i] * (H - 34), w + 2, 2);
    }
  } else if (mode === 'cubes') {
    const cell = bw * 0.78; const gap = Math.max(2, bw * 0.22); const maxCells = Math.max(4, Math.floor((H - 14) / (cell + gap)));
    for (let i = 0; i < bars; i += 1) {
      const cells = Math.max(1, Math.round(levels[i] * maxCells)); const x = i * bw + gap / 2;
      for (let c = 0; c < cells; c += 1) {
        const t = c / Math.max(1, maxCells - 1);
        g.globalAlpha = 0.32 + 0.62 * t; g.fillStyle = colors[Math.min(colors.length - 1, Math.floor((i / bars) * colors.length * 0.7 + t * colors.length * 0.5))];
        const y = H - 7 - (c + 1) * (cell + gap) + gap; g.beginPath(); g.roundRect(x, y, cell, cell, Math.max(2, cell * 0.22)); g.fill();
      }
      g.globalAlpha = 1; const peakY = H - 7 - Math.round(peaks[i] * maxCells) * (cell + gap);
      if (peaks[i] > 0.04 && peakY > 0) { g.fillStyle = 'rgba(238,243,255,0.85)'; g.fillRect(x, Math.max(2, peakY), cell, 2); }
    }
  } else { drawExtra(mode, g, W, H, colors, levels, peaks); return; }
  g.strokeStyle = 'rgba(124,156,255,0.18)'; g.beginPath(); g.moveTo(0, H - 0.5); g.lineTo(W, H - 0.5); g.stroke();
}
