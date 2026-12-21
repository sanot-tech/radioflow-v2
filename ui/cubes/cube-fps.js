/* 🧊 CUBE: fps | 📅 2026-12-21 | 🎯 Ctrl+Shift+F FPS/min-FPS overlay; rAF frames only, zero timers */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on } from './cube-events.js';

let frames = 0;
let windowStart = 0;
let minFps = 60;
let running = false;
let raf = 0;

function overlay() { return document.getElementById('rf-fps'); }
function paint() {
  const box = overlay();
  if (!box) return;
  const state = getState();
  box.hidden = !state.settings.showFps;
  if (box.hidden) return;
  const fps = Math.round((frames * 1000) / Math.max(1, performance.now() - windowStart));
  box.textContent = `FPS: ${fps} | Min: ${minFps}`;
}
function tick(now) {
  if (!running) return;
  frames += 1;
  if (windowStart === 0) { windowStart = now; frames = 0; }
  if (now - windowStart >= 1000) {
    const fps = Math.round((frames * 1000) / (now - windowStart));
    if (fps < minFps) minFps = fps;
    frames = 0;
    windowStart = now;
    const box = overlay();
    if (box) {
      const shown = getState().settings.showFps;
      box.hidden = !shown;
      if (shown) box.textContent = `FPS: ${fps} | Min: ${minFps}`;
    }
  }
  raf = requestAnimationFrame(tick);
}
function start() { if (running) return; running = true; frames = 0; windowStart = 0; minFps = 60; raf = requestAnimationFrame(tick); }
function stop() { running = false; cancelAnimationFrame(raf); raf = 0; }

export function initFps() {
  on('keydown', (event) => {
    if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === 'f') {
      event.preventDefault();
      dispatch({ settings: { showFps: !getState().settings.showFps } });
    }
  });
  subscribe((state) => {
    if (state.settings.showFps) { start(); paint(); } else stop();
  });
  if (getState().settings.showFps) start();
}
