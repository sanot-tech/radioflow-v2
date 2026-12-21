/* 🧊 CUBE: eq-view | 📅 2026-12-21 | 🎯 DOM builder for Sound Lab drawer; pure view, emits handler callbacks */
import { PRESETS, BAND_LABELS } from './cube-presets.js';

function toggleRow(label, key, onToggle) {
  const row = document.createElement('div'); row.className = 'rf-eq-row';
  const text = document.createElement('span'); text.textContent = label;
  const btn = document.createElement('button'); btn.type = 'button'; btn.className = 'rf-toggle'; btn.setAttribute('role', 'switch'); btn.setAttribute('aria-label', label);
  btn.addEventListener('click', () => onToggle(key));
  row.append(text, btn); return { row, btn };
}
function amountRow(label, key, onAmount) {
  const row = document.createElement('div'); row.className = 'rf-eq-row';
  const text = document.createElement('span'); text.textContent = label;
  const input = document.createElement('input'); input.type = 'range'; input.className = 'rf-range'; input.min = '0'; input.max = '1'; input.step = '0.05'; input.style.width = '120px'; input.setAttribute('aria-label', label);
  input.addEventListener('input', () => onAmount(key, Number(input.value)));
  row.append(text, input); return { row, input };
}

/** Build the drawer once; return element refs for the controller cube. */
export function createEqDom(root, handlers) {
  const panel = document.createElement('aside'); panel.className = 'rf-drawer'; panel.hidden = true; panel.setAttribute('aria-label', 'Sound Lab equalizer and enhancer');
  panel.innerHTML = `
    <div class="rf-drawer-head"><div><div class="rf-now-label">SOUND LAB</div><div class="rf-modal-title">Equalizer + Exciter</div></div><button type="button" class="rf-modal-close" data-eq-close aria-label="Close sound panel">×</button></div>
    <div class="rf-eq-row"><span>Preset</span><select class="rf-eq-select" aria-label="Equalizer preset"></select></div>
    <div class="rf-eq-bands"></div>
    <div class="rf-eq-row"><span>Flat / reset EQ</span><button type="button" class="rf-btn rf-btn-ghost" data-eq-reset>Reset</button></div>`;
  const presetSelect = panel.querySelector('select');
  for (const p of PRESETS) { const o = document.createElement('option'); o.value = p.id; o.textContent = p.name; presetSelect.appendChild(o); }
  const custom = document.createElement('option'); custom.value = 'custom'; custom.textContent = 'Custom'; presetSelect.appendChild(custom);
  presetSelect.addEventListener('change', () => handlers.onPreset(presetSelect.value));
  const bands = panel.querySelector('.rf-eq-bands');
  const inputs = []; const outputs = [];
  BAND_LABELS.forEach((label, i) => {
    const wrap = document.createElement('div'); wrap.className = 'rf-eq-band';
    const out = document.createElement('output'); out.textContent = '0';
    const input = document.createElement('input'); input.type = 'range'; input.min = '-12'; input.max = '12'; input.step = '1'; input.value = '0'; input.setAttribute('aria-label', `${label} Hz band`);
    const lab = document.createElement('label'); lab.textContent = label;
    input.addEventListener('input', () => handlers.onBand(i, Number(input.value), out));
    wrap.append(out, input, lab); bands.appendChild(wrap); inputs.push(input); outputs.push(out);
  });
  panel.querySelector('[data-eq-close]').addEventListener('click', handlers.onClose);
  panel.querySelector('[data-eq-reset]').addEventListener('click', handlers.onReset);
  const toggles = {}; const amounts = {};
  for (const [key, label] of [['exciter', 'Exciter (harmonic air)'], ['bass', 'Bass boost (low shelf)'], ['maximizer', 'Maximizer / limiter']]) {
    const { row, btn } = toggleRow(label, key, handlers.onToggle); toggles[key] = btn; panel.appendChild(row);
    if (key === 'exciter') { const a = amountRow('Exciter amount', 'exciterAmount', handlers.onAmount); amounts.exciterAmount = a.input; panel.appendChild(a.row); }
    if (key === 'bass') { const a = amountRow('Bass amount', 'bassAmount', handlers.onAmount); amounts.bassAmount = a.input; panel.appendChild(a.row); }
  }
  root.appendChild(panel);
  return { panel, presetSelect, inputs, outputs, toggles, amounts };
}
