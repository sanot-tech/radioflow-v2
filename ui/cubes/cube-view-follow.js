/* 🧊 CUBE: view-follow | 📅 2026-12-21 | 🎯 event-driven auto-scroll and focus so every radio action stays visible to the user. */
import { on } from './cube-events.js';
import { subscribe } from './cube-state.js';

function prefersReduced() { return Boolean(window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches); }
function reveal(selector, block = 'start') {
  requestAnimationFrame(() => requestAnimationFrame(() => {
    const el = document.querySelector(selector); if (!el || el.hidden) return;
    const r = el.getBoundingClientRect(); const vh = window.innerHeight || document.documentElement.clientHeight;
    if (r.top >= 0 && r.bottom <= vh) return;
    el.scrollIntoView({ behavior: prefersReduced() ? 'auto' : 'smooth', block });
  }));
}
function focusSoft(el) { if (el && typeof el.focus === 'function') el.focus({ preventScroll: true }); }
export function initViewFollow() {
  on('rf:view-follow', (event) => { const d = event.detail || {}; if (typeof d.selector === 'string') reveal(d.selector, d.block || 'start'); });
  subscribe((state) => { document.documentElement.classList.toggle('rf-scroll-lock', Boolean(state.audioCenter && state.audioCenter.open && state.currentStation)); });
  on('rf:audio-center-toggle', () => requestAnimationFrame(() => {
    const overlay = document.querySelector('.rf-audio-center');
    if (overlay && !overlay.hidden) focusSoft(document.querySelector('[data-ac-close]'));
  }));
}
