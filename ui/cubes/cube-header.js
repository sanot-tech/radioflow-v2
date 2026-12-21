/* 🧊 CUBE: header | 📅 2026-12-21 | 🎯 gradient RadioFlow logo, made-by Sanot, classic nav and settings menu */
import { getState, dispatch, subscribe } from './cube-state.js';
import { emit } from './cube-events.js';
import { icon } from './cube-icons.js';

export function initHeader() {
  const root = document.getElementById('rf-header');
  if (!root) return;
  root.innerHTML = '';
  const logo = document.createElement('a');
  logo.className = 'rf-logo'; logo.href = '/'; logo.dataset.link = '/'; logo.setAttribute('aria-label', 'RadioFlow home');
  const logoText = document.createElement('span'); logoText.className = 'rf-logo-text'; logoText.textContent = 'RadioFlow';
  const made = document.createElement('span'); made.className = 'rf-logo-made';
  const madeSmall = document.createElement('small'); madeSmall.textContent = 'MADE BY';
  const madeName = document.createElement('strong'); madeName.textContent = 'Sanot';
  made.append(madeSmall, madeName); logo.append(logoText, made);

  const nav = document.createElement('nav'); nav.className = 'rf-nav'; nav.setAttribute('aria-label', 'Main navigation');
  const guide = document.createElement('button'); guide.type = 'button'; guide.className = 'rf-nav-link'; guide.dataset.rfGuide = '1'; guide.append(icon('info', 16), document.createTextNode('Guide'));
  const copy = document.createElement('span'); copy.className = 'rf-copy-pill'; copy.textContent = '© 2026 RadioFlow';
  const top = document.createElement('a'); top.className = 'rf-nav-link'; top.href = '/genre/top-vote'; top.dataset.link = '/genre/top-vote'; top.dataset.nav = 'top'; top.append(icon('top', 16), document.createTextNode('Top Stations'));
  const trending = document.createElement('a'); trending.className = 'rf-nav-link'; trending.href = '/genre/trending'; trending.dataset.link = '/genre/trending'; trending.dataset.nav = 'trending'; trending.append(icon('trend', 16), document.createTextNode('Trending'));
  nav.append(guide, copy, top, trending);

  const right = document.createElement('div'); right.className = 'rf-header-right';
  const fav = document.createElement('a'); fav.className = 'rf-icon-btn'; fav.href = '/favorites'; fav.dataset.link = '/favorites'; fav.dataset.nav = 'favorites'; fav.setAttribute('aria-label', 'Favorites'); fav.appendChild(icon('star', 18));
  const settings = document.createElement('button'); settings.type = 'button'; settings.className = 'rf-icon-btn'; settings.dataset.rfDialog = 'settings'; settings.setAttribute('aria-label', 'Settings'); settings.appendChild(icon('settings', 18));
  const menu = document.createElement('button'); menu.type = 'button'; menu.className = 'rf-menu-btn'; menu.setAttribute('aria-label', 'Toggle navigation menu'); menu.setAttribute('aria-expanded', 'false'); menu.appendChild(icon('menu', 20));
  menu.addEventListener('click', () => dispatch({ settings: { menuOpen: !getState().settings.menuOpen } }));
  right.append(fav, settings, menu);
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
    const current = { top: path.startsWith('/genre/top-vote'), trending: path.startsWith('/genre/trending'), favorites: path === '/favorites' };
    root.querySelectorAll('[data-nav]').forEach((el) => {
      const key = el.dataset.nav;
      if (el.classList.contains('rf-icon-btn')) el.setAttribute('aria-pressed', String(Boolean(current[key])));
      else if (current[key]) el.setAttribute('aria-current', 'page'); else el.removeAttribute('aria-current');
    });
  };
  subscribe(paint); paint(getState());
}
