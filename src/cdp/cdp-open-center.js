/* 🧊 CUBE: open-center | 📅 2026-12-21 | 🎯 native CDP interaction script: events + rAF only, zero timers */
(async () => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const center = document.querySelector('[data-player="center"]');
  if (center) center.click();
  await raf(); await raf(); await raf();
  const overlay = document.querySelector('.rf-audio-center');
  const eq = document.querySelector('[data-ac-eq]'); const sliders = eq ? Array.from(eq.querySelectorAll('.rf-eq-band input')) : [];
  const eqRect = eq ? eq.getBoundingClientRect() : null;
  const acEqFits = Boolean(eqRect && eqRect.left >= -1 && eqRect.right <= window.innerWidth + 1 && sliders.length === 10 && sliders.every((s) => { const r = s.getBoundingClientRect(); return r.height >= 20 && r.width >= 4; }));
  return { open: Boolean(overlay && !overlay.hidden), title: (document.querySelector('[data-ac-title]')?.textContent || '').trim(), visible: Boolean(document.querySelector('#rf-audio-center .rf-pbtn-main') && !overlay.hidden), acEqFits };
})()
