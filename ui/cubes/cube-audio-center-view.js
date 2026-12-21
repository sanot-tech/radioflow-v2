/* 🧊 CUBE: audio-center-view | 📅 2026-12-21 | 🎯 DOM skeleton for full-screen Audio Center: station, stage, controls, equalizer slot */
import { icon } from './cube-icons.js';

export function createAudioCenterDom(root, handlers) {
  const overlay = document.createElement('div');
  overlay.className = 'rf-audio-center'; overlay.hidden = true;
  overlay.setAttribute('role', 'dialog'); overlay.setAttribute('aria-modal', 'true'); overlay.setAttribute('aria-label', 'Audio Center');
  overlay.innerHTML = `
    <div class="rf-ac-top">
      <div class="rf-ac-heading">
        <div class="rf-ac-kicker">NOW PLAYING</div>
        <div class="rf-ac-title" data-ac-title>Choose a station</div>
        <div class="rf-ac-sub"><span data-ac-sub></span><button type="button" class="rf-badge" data-ac-genre hidden></button><button type="button" class="rf-badge" data-ac-country hidden></button></div>
      </div>
      <button type="button" class="rf-ac-close" data-ac-close aria-label="Close Audio Center"></button>
    </div>
    <div class="rf-ac-stage"><canvas data-ac-canvas role="img" aria-label="Full screen audio visualizer"></canvas></div>
    <div class="rf-ac-bottom">
      <div class="rf-ac-controls">
        <button class="rf-pbtn" type="button" data-ac-prev aria-label="Previous station"></button>
        <button class="rf-pbtn rf-pbtn-main" type="button" data-ac-toggle aria-label="Play"></button>
        <button class="rf-pbtn" type="button" data-ac-next aria-label="Next station"></button>
        <button class="rf-pbtn" type="button" data-ac-fav aria-label="Toggle favorite" aria-pressed="false"></button>
        <button class="rf-pbtn" type="button" data-ac-record aria-label="Record and download"></button>
      </div>
      <div class="rf-ac-eq" data-ac-eq></div>
    </div>`;
  const q = (s) => overlay.querySelector(s);
  const refs = {
    overlay, title: q('[data-ac-title]'), sub: q('[data-ac-sub]'), genre: q('[data-ac-genre]'), country: q('[data-ac-country]'),
    canvas: q('[data-ac-canvas]'), close: q('[data-ac-close]'), prev: q('[data-ac-prev]'), toggle: q('[data-ac-toggle]'),
    next: q('[data-ac-next]'), fav: q('[data-ac-fav]'), record: q('[data-ac-record]'), stage: q('.rf-ac-stage'), eq: q('[data-ac-eq]'),
  };
  refs.close.append(icon('close', 16), Object.assign(document.createElement('span'), { textContent: 'Close' }));
  refs.prev.appendChild(icon('prev', 18)); refs.next.appendChild(icon('next', 18)); refs.toggle.appendChild(icon('play', 22));
  refs.fav.appendChild(icon('star', 18)); refs.record.appendChild(icon('record', 18));
  refs.close.addEventListener('click', handlers.onClose);
  refs.prev.addEventListener('click', handlers.onPrev);
  refs.toggle.addEventListener('click', handlers.onToggle);
  refs.next.addEventListener('click', handlers.onNext);
  refs.fav.addEventListener('click', handlers.onFav);
  refs.record.addEventListener('click', handlers.onRecord);
  root.appendChild(overlay);
  return refs;
}
