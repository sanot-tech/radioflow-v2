/* 🧊 CUBE: header | 📅 2026-12-21 | 🎯 logo, menu nav, mobile toggle; active route and menu state persisted */
import { getState, dispatch, subscribe } from './cube-state.js';
import { emit } from './cube-events.js';

const LINKS = [
  ['/', 'Home'], ['/genre/top-vote', 'Top Vote'], ['/genre/trending', 'Trending'], ['/favorites', 'Favorites'],
];
const ACTIONS = [['genres', 'Genres'], ['countries', 'Countries']];

export function initHeader() {
  const root = document.getElementById('rf-header');
  if (!root) return;
  root.classList.add('rf-header');
  const logo = document.createElement('a'); logo.className = 'rf-logo'; logo.href = '/'; logo.dataset.link = '/'; logo.setAttribute('aria-label', 'RadioFlow home');
  const mark = document.createElement('span'); mark.className = 'rf-logo-mark'; mark.textContent = '◈';
  const name = document.createElement('span'); name.textContent = 'RadioFlow'; logo.append(mark, name);
  const nav = document.createElement('nav'); nav.className = 'rf-nav'; nav.setAttribute('aria-label', 'Main navigation');
  for (const [path, label] of LINKS) {
    const a = document.createElement('a'); a.className = 'rf-nav-link'; a.href = path; a.dataset.link = path; a.textContent = label; nav.appendChild(a);
  }
  for (const [action, label] of ACTIONS) {
    const b = document.createElement('button'); b.type = 'button'; b.className = 'rf-nav-link'; b.dataset.rfDialog = action; b.textContent = label; nav.appendChild(b);
  }
  const guide = document.createElement('button'); guide.type = 'button'; guide.className = 'rf-nav-link'; guide.dataset.rfGuide = '1'; guide.textContent = 'Guide'; nav.appendChild(guide);
  const settings = document.createElement('button'); settings.type = 'button'; settings.className = 'rf-nav-link'; settings.dataset.rfDialog = 'settings'; settings.textContent = 'Settings'; nav.appendChild(settings);
  const right = document.createElement('div'); right.className = 'rf-header-right';
  const menu = document.createElement('button'); menu.type = 'button'; menu.className = 'rf-menu-btn'; menu.setAttribute('aria-label', 'Toggle navigation menu'); menu.setAttribute('aria-expanded', 'false'); menu.textContent = '☰';
  menu.addEventListener('click', () => dispatch({ settings: { menuOpen: !getState().settings.menuOpen } }));
  right.appendChild(menu);
  root.append(logo, nav, right);
  root.addEventListener('click', (event) => {
    const dialog = event.target.closest('[data-rf-dialog]');
    if (dialog) { event.preventDefault(); dispatch({ settings: { menuOpen: false } }); emit('rf:open-dialog', { name: dialog.dataset.rfDialog }); return; }
    const guideBtn = event.target.closest('[data-rf-guide]');
    if (guideBtn) { event.preventDefault(); dispatch({ settings: { menuOpen: false } }); emit('rf:open-guide'); }
  });
  const paint = (state) => {
    const path = state.route || '/';
    root.dataset.menuOpen = String(Boolean(state.settings.menuOpen));
    menu.setAttribute('aria-expanded', String(Boolean(state.settings.menuOpen)));
    nav.querySelectorAll('a[data-link]').forEach((a) => {
      const href = a.getAttribute('data-link');
      const active = href === '/' ? path === '/' : path.startsWith(href);
      if (active) a.setAttribute('aria-current', 'page'); else a.removeAttribute('aria-current');
    });
  };
  subscribe(paint); paint(getState());
}
