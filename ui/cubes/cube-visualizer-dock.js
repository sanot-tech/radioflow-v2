/* 🧊 CUBE: visualizer-dock | 📅 2026-12-21 | 🎯 mirror copy of the top equalizer docks in the player bar, split by scroll visibility */
import { getState, subscribe } from './cube-state.js';
import { on } from './cube-events.js';

export function initVisualizerDock() {
  let raf = 0;
  function update() {
    raf = 0;
    const box = document.getElementById('rf-viz-mini'); const mini = document.getElementById('rf-viz-mini-canvas'); const top = document.getElementById('rf-visualizer');
    if (!box || !mini || !top) return;
    if (!getState().currentStation) { box.dataset.show = 'false'; return; }
    const rect = top.getBoundingClientRect(); const vh = window.innerHeight || document.documentElement.clientHeight; const h = rect.height || 1;
    const visible = Math.max(0, Math.min(rect.bottom, vh) - Math.max(rect.top, 0));
    const ratio = Math.max(0, Math.min(1, visible / h)); // 1 = top cube fully visible, 0 = fully off screen
    box.dataset.show = String(ratio < 0.999);
    mini.style.setProperty('--rf-dock-hide', `${(ratio * 100).toFixed(1)}%`); // reveal top part of mirror as top hides
    const main = top.querySelector('canvas'); const mctx = mini.getContext('2d');
    if (mctx && main) { mctx.clearRect(0, 0, mini.width, mini.height); mctx.drawImage(main, 0, 0, mini.width, mini.height); }
  }
  function schedule() { if (raf) return; raf = requestAnimationFrame(update); }
  window.addEventListener('scroll', schedule, { passive: true });
  window.addEventListener('resize', schedule);
  on('rf:route', schedule);
  subscribe(schedule);
  schedule();
}
