/* 🧊 CUBE: player-watchdog | 📅 2026-12-24 | 🎯 rAF playback-progress watchdog: reconnects when audio freezes silently, no timers */
/**
 * Watches an audio element while the page renders frames. If currentTime stays
 * frozen for `stallMs` while playback is meant to be active (Firefox emits no
 * event when a live stream buffer runs dry), calls onStall once.
 */
export function createWatchdog(getAudio, isActive, onStall, stallMs = 2500) {
  let raf = 0; let lastTime = -1; let lastChange = 0; let fired = false;
  function tick(now) {
    raf = 0; if (!isActive()) return;
    const el = getAudio(); if (!el) return;
    if (lastTime < 0) { lastTime = el.currentTime; lastChange = now; }
    else if (el.currentTime !== lastTime) { lastTime = el.currentTime; lastChange = now; fired = false; }
    else if (!fired && !el.paused && now - lastChange >= stallMs) { fired = true; onStall(); return; }
    raf = requestAnimationFrame(tick);
  }
  function stop() { if (raf) cancelAnimationFrame(raf); raf = 0; lastTime = -1; lastChange = 0; fired = false; }
  function kick() { stop(); if (isActive()) raf = requestAnimationFrame(tick); }
  return { kick, stop };
}
