/* 🧊 CUBE: scroll-buttons | 📅 2026-12-21 | 🎯 right-side up/down scroll cube buttons; single click page, double click ends */
export function initScrollButtons() {
  const root = document.getElementById('rf-scroll-buttons');
  if (!root) return;
  root.className = 'rf-scroll-buttons';
  const make = (dir, className, label) => {
    const btn = document.createElement('button'); btn.type = 'button'; btn.className = `rf-scroll-btn ${className}`; btn.setAttribute('aria-label', label);
    for (let i = 0; i < 3; i += 1) btn.appendChild(document.createElement('span'));
    btn.addEventListener('click', () => { const y = window.scrollY + (dir < 0 ? -1 : 1) * window.innerHeight * 0.78; window.scrollTo({ top: Math.max(0, y), behavior: 'smooth' }); });
    btn.addEventListener('dblclick', () => window.scrollTo({ top: dir < 0 ? 0 : document.documentElement.scrollHeight, behavior: 'smooth' }));
    return btn;
  };
  root.append(make(-1, 'rf-up', 'Scroll up (double-click for top)'), make(1, 'rf-down', 'Scroll down (double-click for bottom)'));
}
