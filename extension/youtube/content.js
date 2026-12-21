/* 🧊 CUBE: youtube-content | 📅 2026-12-21 | 🎯 tiny YouTube toggle + storage + SPA event glue; no timers, no polling */
// 🔲 FACES: input → click/gesture/navigation event | output → RFEnhancer.apply | errors → status label only
// 🧬 KIND: Face | REPLACE: audio cube swapped without touching storage/toggle contract
// 🧩 NEIGHBORS: youtube-audio, chrome.storage | ⚡ PATH: event handlers only; zero work when disabled
(() => {
  'use strict';
  const KEY = 'rfYoutubeEnabled';
  let enabled = false;
  let button = null;
  let gestureArmed = false;

  function videoEl() { return document.querySelector('video.html5-main-video') || document.querySelector('video'); }
  function paint() {
    if (!button) return;
    button.textContent = enabled ? 'RF ✓' : 'RF +';
    button.setAttribute('aria-pressed', String(enabled));
    button.title = enabled ? 'RadioFlow enhancer ON — click to bypass' : 'RadioFlow enhancer OFF — click to enable exciter + maximizer';
  }
  function applyNow() {
    const video = videoEl();
    if (video && window.RFEnhancer) { window.RFEnhancer.apply(video, enabled); }
  }
  function armGesture() {
    if (gestureArmed) return;
    gestureArmed = true;
    const once = () => {
      document.removeEventListener('pointerdown', once, true);
      document.removeEventListener('keydown', once, true);
      gestureArmed = false;
      if (enabled) applyNow();
    };
    document.addEventListener('pointerdown', once, true);
    document.addEventListener('keydown', once, true);
  }
  function toggle() {
    enabled = !enabled;
    paint();
    try { chrome.storage.local.set({ [KEY]: enabled }); } catch { /* storage optional */ }
    if (enabled) applyNow();
    else { const video = videoEl(); if (video && window.RFEnhancer) window.RFEnhancer.apply(video, false); }
  }
  function ensureButton() {
    if (button && button.isConnected) return;
    button = document.createElement('button');
    button.type = 'button';
    button.id = 'rf-youtube-enhancer';
    button.setAttribute('aria-label', 'Toggle RadioFlow sound enhancer');
    Object.assign(button.style, {
      position: 'fixed', left: '14px', bottom: '14px', zIndex: '2147483647', minWidth: '58px', minHeight: '38px',
      borderRadius: '12px', border: '1px solid rgba(124,156,255,0.55)', background: 'rgba(8,12,20,0.92)', color: '#eef3ff',
      font: '700 12px system-ui, sans-serif', cursor: 'pointer', boxShadow: '0 8px 22px rgba(0,0,0,0.4)',
    });
    button.addEventListener('click', (event) => { event.preventDefault(); event.stopPropagation(); toggle(); });
    paint();
    (document.body || document.documentElement).appendChild(button);
  }
  function boot() {
    ensureButton();
    try {
      chrome.storage.local.get(KEY, (data) => {
        if (chrome.runtime && chrome.runtime.lastError) return;
        enabled = Boolean(data && data[KEY]);
        paint();
        if (enabled) armGesture();
      });
    } catch { /* storage unavailable: default off */ }
    document.addEventListener('yt-navigate-finish', () => { if (enabled) applyNow(); });
    window.addEventListener('pointerdown', () => { if (enabled && !gestureArmed) applyNow(); }, true);
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', boot, { once: true });
  else boot();
})();
