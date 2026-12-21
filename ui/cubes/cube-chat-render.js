/* 🧊 CUBE: chat-render | 📅 2026-12-21 | 🎯 safe DOM rendering for chat messages and mini station cards */
import { cleanStationName, shortenCountryName, safeText } from './cube-format.js';

export function renderMessage(msg, onStation) {
  const el = document.createElement('div'); el.className = 'rf-msg'; el.dataset.role = msg.role === 'user' ? 'user' : 'assistant';
  const body = document.createElement('div'); body.textContent = safeText(msg.content, 4000); el.appendChild(body);
  if (msg.role === 'assistant' && Array.isArray(msg.stations) && msg.stations.length) {
    const list = document.createElement('div'); list.className = 'rf-msg-stations';
    for (const station of msg.stations.slice(0, 6)) {
      const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-mini-station';
      const left = document.createElement('span'); const strong = document.createElement('strong'); strong.textContent = cleanStationName(station.name); const meta = document.createElement('span'); meta.textContent = `${safeText(station.genre || 'Radio', 24)} · ${shortenCountryName(station.country)}`; left.append(strong, meta);
      const play = document.createElement('span'); play.textContent = '▶'; play.setAttribute('aria-hidden', 'true');
      btn.append(left, play); btn.addEventListener('click', () => onStation && onStation(station, msg.stations)); list.appendChild(btn);
    }
    el.appendChild(list);
  }
  if (msg.role === 'assistant' && msg.source) { const meta = document.createElement('div'); meta.className = 'rf-msg-meta'; meta.textContent = msg.source === 'kilo' ? 'Kilo free model · verified tools' : 'Local tool router · offline fallback'; el.appendChild(meta); }
  return el;
}
