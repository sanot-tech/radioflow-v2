/* 🧊 CUBE: play-eq | 📅 2026-12-21 | 🎯 native CDP interaction script: events + rAF only, zero timers */
(async () => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const tone = { id: 'rf-test-tone', name: 'RadioFlow Test Tone', genre: 'Test', country: 'Local', bitrate: 128, image: '/favicon.svg', tags: 'test tone', preset: 'flat', votes: 1, clicks: 1, stream: '/test/tone.wav' };
  document.dispatchEvent(new CustomEvent('rf:play-station', { detail: { station: tone, queue: [tone] } }));
  for (let i = 0; i < 240; i += 1) { if (document.querySelector('#rf-now-status')?.textContent === 'Playing') break; await raf(); }
  await raf(); await raf();
  const eqBtn = document.querySelector('#rf-now-actions button[aria-label="Open equalizer for this station"]');
  if (eqBtn) eqBtn.click();
  let prev = window.scrollY; let stable = 0;
  for (let i = 0; i < 240; i += 1) { await raf(); if (Math.abs(window.scrollY - prev) < 1) stable += 1; else stable = 0; prev = window.scrollY; if (stable >= 3 && i > 8) break; }
  return true;
})()
