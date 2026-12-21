/* 🧊 CUBE: router | 📅 2026-12-21 | 🎯 History API router; routes persist and player is never recreated */
import { getState, dispatch, subscribe } from './cube-state.js';
import { emit, on } from './cube-events.js';
import { read, write } from './cube-storage.js';

const SCROLL_KEY = 'scroll';
let scrollMap = read(SCROLL_KEY, {});
let saveScheduled = false;

export function currentPath() { return window.location.pathname || '/'; }

export function navigate(path, { replace = false } = {}) {
  const target = path.startsWith('/') ? path : `/${path}`;
  if (target === currentPath()) { emit('rf:route', { path: target, same: true }); return; }
  if (replace) history.replaceState(null, '', target); else history.pushState(null, '', target);
  dispatch({ route: target });
  emit('rf:route', { path: target, same: false });
  window.scrollTo({ top: 0, behavior: 'auto' });
}

function persistScroll() {
  saveScheduled = false;
  const path = currentPath();
  scrollMap = { ...scrollMap, [path]: Math.round(window.scrollY || 0) };
  write(SCROLL_KEY, scrollMap);
}
function scheduleScrollSave() {
  if (saveScheduled) return;
  saveScheduled = true;
  requestAnimationFrame(persistScroll);
}
function restoreScroll(path) {
  requestAnimationFrame(() => {
    const y = Number(scrollMap[path] || 0);
    window.scrollTo({ top: y, behavior: 'auto' });
  });
}

export function initRouter() {
  on('click', (event) => {
    const el = event.target.closest('[data-link], [data-route]');
    if (!el) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const path = el.getAttribute('data-link') || el.getAttribute('data-route');
    if (!path) return;
    event.preventDefault();
    navigate(path);
    dispatch({ settings: { menuOpen: false } });
  });
  on('popstate', () => {
    const path = currentPath();
    dispatch({ route: path });
    emit('rf:route', { path, same: false });
  });
  window.addEventListener('scroll', scheduleScrollSave, { passive: true });
  on('rf:navigate', (event) => { const path = event.detail && event.detail.path; if (path) navigate(path); });
  const path = currentPath();
  if (getState().route !== path) dispatch({ route: path });
  emit('rf:route', { path, same: false, initial: true });
  restoreScroll(path);
  subscribe((state) => {
    if (state.route !== currentPath()) {
      history.replaceState(null, '', state.route);
      emit('rf:route', { path: state.route, same: false });
    }
  });
}
