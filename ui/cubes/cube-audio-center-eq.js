/* 🧊 CUBE: audio-center-eq | 📅 2026-12-21 | 🎯 full-screen equalizer block: preset, 10 bands and enhancer switches */
import { PRESETS, BAND_LABELS } from './cube-presets.js';

export function createCenterEq(container, handlers) {
  container.innerHTML = '<select class="rf-eq-select" data-ac-preset aria-label="Equalizer preset"></select><div class="rf-eq-bands" data-ac-bands></div><div class="rf-ac-eq-toggles"></div>';
  const select = container.querySelector('select');
  for (const p of PRESETS) { const o = document.createElement('option'); o.value = p.id; o.textContent = p.name; select.appendChild(o); }
  const custom = document.createElement('option'); custom.value = 'custom'; custom.textContent = 'Custom'; select.appendChild(custom);
  select.addEventListener('change', () => handlers.onPreset(select.value));
  const bandsEl = container.querySelector('[data-ac-bands]');
  const inputs = []; const outputs = [];
  BAND_LABELS.forEach((label, i) => {
    const wrap = document.createElement('div'); wrap.className = 'rf-eq-band';
    const out = document.createElement('output'); out.textContent = '0';
    const input = document.createElement('input'); input.type = 'range'; input.min = '-12'; input.max = '12'; input.step = '1'; input.value = '0'; input.setAttribute('aria-label', `${label} Hz band`);
    input.addEventListener('input', () => handlers.onBand(i, Number(input.value)));
    const lab = document.createElement('label'); lab.textContent = label;
    wrap.append(out, input, lab); bandsEl.appendChild(wrap); inputs.push(input); outputs.push(out);
  });
  const togglesEl = container.querySelector('.rf-ac-eq-toggles');
  const toggles = {};
  for (const [key, label] of [['exciter', 'Exciter'], ['bass', 'Bass boost'], ['maximizer', 'Loudness maximizer']]) {
    const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-ac-toggle'; btn.setAttribute('aria-pressed', 'false'); btn.textContent = label;
    btn.addEventListener('click', () => handlers.onToggle(key)); togglesEl.appendChild(btn); toggles[key] = btn;
  }
  const sync = (state) => {
    select.value = state.eq.preset || 'flat';
    inputs.forEach((input, i) => {
      const gain = Number(state.eq.gains[i]) || 0;
      if (document.activeElement !== input) input.value = String(gain);
      outputs[i].textContent = gain > 0 ? `+${gain}` : `${gain}`;
    });
    for (const [key, btn] of Object.entries(toggles)) btn.setAttribute('aria-pressed', String(Boolean(state.enhancer[key])));
  };
  return { sync };
}
