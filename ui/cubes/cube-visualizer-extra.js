/* 🧊 CUBE: visualizer-extra | 📅 2026-12-21 | 🎯 five lightweight color-music modes: mirror, rings, dots, spiral, particles */
export const EXTRA_MODES = ['mirror', 'rings', 'dots', 'spiral', 'particles'];
const TAU = Math.PI * 2;

function mirror(g, W, H, colors, levels, peaks) {
  const bars = levels.length; const half = Math.max(2, Math.floor(bars / 2)); const bw = (W / 2) / half; const center = W / 2;
  for (let i = 0; i < half; i += 1) {
    const lvl = levels[Math.min(bars - 1, i * 2)] || 0; const peak = peaks[Math.min(bars - 1, i * 2)] || 0;
    const bh = 4 + lvl * (H - 26); const gap = Math.max(1, bw * 0.22); const w = Math.max(1.5, bw - gap);
    g.globalAlpha = 0.78; g.fillStyle = colors[i % colors.length];
    const xl = center - (i + 1) * bw + gap / 2; const xr = center + i * bw + gap / 2;
    g.fillRect(xl, H - bh, w, bh); g.fillRect(xr, H - bh, w, bh);
    g.globalAlpha = 1; g.fillStyle = colors[(i + 2) % colors.length];
    const py = H - 5 - peak * (H - 26); g.fillRect(xl, py, w, 2); g.fillRect(xr, py, w, 2);
  }
  g.globalAlpha = 0.25; g.fillStyle = colors[0]; g.fillRect(center - 0.5, 4, 1, H - 10); g.globalAlpha = 1;
}
function rings(g, W, H, colors, levels) {
  const cx = W / 2; const cy = H / 2; const maxR = Math.min(W, H) * 0.43; const bars = levels.length; const count = 12;
  for (let i = 0; i < count; i += 1) {
    const lvl = levels[Math.floor((i / count) * (bars - 1))] || 0;
    const r = maxR * (0.18 + 0.82 * (i + 1) / count) * (0.82 + lvl * 0.18);
    g.beginPath(); g.arc(cx, cy, Math.max(2, r), 0, TAU);
    g.strokeStyle = colors[i % colors.length]; g.globalAlpha = 0.2 + lvl * 0.72; g.lineWidth = 1.5 + lvl * 7; g.stroke();
  }
  g.globalAlpha = 1; g.fillStyle = colors[0]; g.beginPath(); g.arc(cx, cy, 3 + (levels[0] || 0) * 14, 0, TAU); g.fill();
}
function dots(g, W, H, colors, levels) {
  const cols = Math.max(12, Math.floor(W / 18)); const rows = Math.max(6, Math.floor(H / 22)); const gap = 4;
  const bw = W / cols; const bh = H / rows; const bars = levels.length;
  for (let c = 0; c < cols; c += 1) {
    const lvl = levels[Math.floor((c / cols) * (bars - 1))] || 0; const lit = Math.max(1, Math.round(lvl * rows));
    for (let r = 0; r < lit; r += 1) {
      const t = r / Math.max(1, rows - 1);
      g.globalAlpha = 0.22 + 0.7 * t; g.fillStyle = colors[(c + r) % colors.length];
      const size = Math.max(2, Math.min(bw, bh) - gap);
      g.fillRect(c * bw + (bw - size) / 2, H - (r + 1) * bh + gap / 2, size, size);
    }
  }
  g.globalAlpha = 1;
}
function spiral(g, W, H, colors, levels) {
  const cx = W / 2; const cy = H / 2; const maxR = Math.min(W, H) * 0.44; const bars = levels.length; const steps = bars * 4;
  for (let i = 0; i < steps; i += 1) {
    const t = i / (steps - 1); const lvl = levels[Math.floor(t * (bars - 1))] || 0;
    const a = t * TAU * 2.4; const r = t * maxR;
    const size = 1.4 + lvl * 5.5;
    g.globalAlpha = 0.25 + lvl * 0.7; g.fillStyle = colors[i % colors.length];
    g.fillRect(cx + Math.cos(a) * r - size / 2, cy + Math.sin(a) * r - size / 2, size, size);
    g.fillRect(cx + Math.cos(a + Math.PI) * r - size / 2, cy + Math.sin(a + Math.PI) * r - size / 2, size, size);
  }
  g.globalAlpha = 1;
}
function particles(g, W, H, colors, levels) {
  const cx = W / 2; const cy = H / 2; const maxR = Math.min(W, H) * 0.44; const bars = levels.length; const count = 64;
  for (let i = 0; i < count; i += 1) {
    const lvl = levels[i % bars] || 0;
    const a = (i / count) * TAU * 3 + lvl * 0.7 + (i % 5) * 0.13;
    const r = maxR * (0.16 + ((i % 13) / 13) * 0.72) + lvl * maxR * 0.16;
    const size = 2 + lvl * 6;
    g.globalAlpha = 0.25 + lvl * 0.72; g.fillStyle = colors[(i + (i >> 2)) % colors.length];
    g.beginPath(); g.arc(cx + Math.cos(a) * r, cy + Math.sin(a) * r, size, 0, TAU); g.fill();
  }
  g.globalAlpha = 1;
}
export function drawExtra(mode, g, W, H, colors, levels, peaks) {
  if (mode === 'mirror') mirror(g, W, H, colors, levels, peaks);
  else if (mode === 'rings') rings(g, W, H, colors, levels);
  else if (mode === 'dots') dots(g, W, H, colors, levels);
  else if (mode === 'spiral') spiral(g, W, H, colors, levels);
  else particles(g, W, H, colors, levels);
  g.strokeStyle = 'rgba(124,156,255,0.18)'; g.beginPath(); g.moveTo(0, H - 0.5); g.lineTo(W, H - 0.5); g.stroke();
}
