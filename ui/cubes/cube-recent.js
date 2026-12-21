/* 🧊 CUBE: recent | 📅 2026-12-21 | 🎯 recent stations strip with scroll buttons; max 8, persisted */
import { emit } from './cube-events.js';
import { cleanStationName, gradientFor, initialOf } from './cube-format.js';
import { icon } from './cube-icons.js';

export function renderRecentStrip(container, state) {
  if (!container) return;
  container.innerHTML = '';
  const recent = state.recent || [];
  if (!recent.length) { container.hidden = true; container.className = ''; return; }
  container.hidden = false; container.className = 'rf-recent';
  const head = document.createElement('div'); head.className = 'rf-recent-head';
  const title = document.createElement('span'); title.className = 'rf-recent-title'; title.textContent = 'Recently played';
  const nav = document.createElement('div'); nav.className = 'rf-filters';
  const left = document.createElement('button'); left.type = 'button'; left.className = 'rf-icon-btn'; left.setAttribute('aria-label', 'Scroll recent left'); left.appendChild(icon('chevronLeft', 16));
  const right = document.createElement('button'); right.type = 'button'; right.className = 'rf-icon-btn'; right.setAttribute('aria-label', 'Scroll recent right'); right.appendChild(icon('chevronRight', 16));
  nav.append(left, right); head.append(title, nav);
  const track = document.createElement('div'); track.className = 'rf-recent-track';
  left.addEventListener('click', () => track.scrollBy({ left: -240, behavior: 'smooth' }));
  right.addEventListener('click', () => track.scrollBy({ left: 240, behavior: 'smooth' }));
  for (const station of recent) {
    const item = document.createElement('button'); item.type = 'button'; item.className = 'rf-recent-item'; item.title = cleanStationName(station.name);
    const art = document.createElement('div'); art.className = 'rf-art'; art.style.background = gradientFor(station.name); art.textContent = initialOf(station.name);
    const src = station.image || '';
    if (src.startsWith('/') || /^https?:\/\//.test(src)) { const img = document.createElement('img'); img.alt = ''; img.decoding = 'async'; img.loading = 'lazy'; img.src = src; img.addEventListener('error', () => img.remove()); art.appendChild(img); }
    const name = document.createElement('span'); name.className = 'rf-recent-name'; name.textContent = cleanStationName(station.name);
    item.append(art, name); item.addEventListener('click', () => emit('rf:play-station', { station, queue: recent }));
    track.appendChild(item);
  }
  container.append(head, track);
}
