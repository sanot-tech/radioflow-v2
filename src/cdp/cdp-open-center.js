/* 🧊 CUBE: open-center | 📅 2026-12-21 | 🎯 native CDP interaction script: events + rAF only, zero timers */
(async () => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const center = document.querySelector('[data-player="center"]');
  if (center) center.click();
  await raf(); await raf(); await raf();
  const overlay = document.querySelector('.rf-audio-center');
  return { open: Boolean(overlay && !overlay.hidden), title: (document.querySelector('[data-ac-title]')?.textContent || '').trim(), visible: Boolean(document.querySelector('#rf-audio-center .rf-pbtn-main') && !overlay.hidden) };
})()
