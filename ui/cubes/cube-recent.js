/* 🧊 CUBE: recent | 📅 2026-12-21 | 🎯 horizontal recently played strip, max 8, persists in state */
import { emit } from './cube-events.js';
import { cleanStationName, gradientFor, initialOf } from './cube-format.js';

export function renderRecentStrip(container, state) {
  container.innerHTML = '';
  const recent = state.recent || [];
  if (!recent.length) { container.hidden = true; return; }
  container.hidden = false;
  const head = document.createElement('div'); head.className = 'rf-section-head';
  const h = document.createElement('h3'); h.className = 'rf-section-title'; h.style.fontSize = '18px'; h.textContent = 'Recently played';
  const nav = document.createElement('div'); nav.className = 'rf-filters';
  const left = document.createElement('button'); left.type = 'button'; left.className = 'rf-btn rf-btn-ghost'; left.setAttribute('aria-label', 'Scroll recent left'); left.textContent = '←';
  const right = document.createElement('button'); right.type = 'button'; right.className = 'rf-btn rf-btn-ghost'; right.setAttribute('aria-label', 'Scroll recent right'); right.textContent = '→';
  nav.append(left, right); head.append(h, nav);
  const strip = document.createElement('div'); strip.className = 'rf-recent';
  left.addEventListener('click', () => strip.scrollBy({ left: -240, behavior: 'smooth' }));
  right.addEventListener('click', () => strip.scrollBy({ left: 240, behavior: 'smooth' }));
  for (const station of recent) {
    const item = document.createElement('button'); item.type = 'button'; item.className = 'rf-recent-item';
    item.title = cleanStationName(station.name);
    const art = document.createElement('div'); art.className = 'rf-art'; art.style.background = gradientFor(station.name); art.textContent = initialOf(station.name);
    const name = document.createElement('span'); name.className = 'rf-recent-name'; name.textContent = cleanStationName(station.name);
    item.append(art, name);
    item.addEventListener('click', () => emit('rf:play-station', { station, queue: recent }));
    strip.appendChild(item);
  }
  container.append(head, strip);
}
