/* 🧊 CUBE: eq-view | 📅 2026-12-21 | 🎯 DOM builder for the full-width equalizer block inside the Now Playing cube. */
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
  const input = document.createElement('input'); input.type = 'range'; input.className = 'rf-range'; input.min = '0'; input.max = '1'; input.step = '0.05'; input.setAttribute('aria-label', label);
  input.addEventListener('input', () => onAmount(key, Number(input.value)));
  row.append(text, input); return { row, input };
}

/** Build the equalizer panel once inside the Now Playing cube. */
export function createEqDom(container, handlers) {
  const panel = document.createElement('section'); panel.className = 'rf-now-eq-panel'; panel.setAttribute('aria-label', 'Equalizer and sound enhancer');
  panel.innerHTML = `
    <div class="rf-drawer-head"><div><div class="rf-now-label">EQUALIZER</div><div class="rf-drawer-station" data-eq-station></div></div><button type="button" class="rf-modal-close" data-eq-close aria-label="Close equalizer">×</button></div>
    <div class="rf-eq-bands"></div>
    <div class="rf-eq-controls">
      <div class="rf-eq-row"><span>Preset</span><select class="rf-eq-select" aria-label="Equalizer preset"></select></div>
      <div class="rf-eq-row"><span>Reset curve</span><button type="button" class="rf-btn rf-btn-ghost" data-eq-reset>Reset</button></div>
    </div>`;
  const controls = panel.querySelector('.rf-eq-controls');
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
  for (const [key, label] of [['exciter', 'Exciter'], ['bass', 'Bass boost'], ['maximizer', 'Loudness maximizer']]) {
    const { row, btn } = toggleRow(label, key, handlers.onToggle); toggles[key] = btn; controls.appendChild(row);
    if (key === 'exciter') { const a = amountRow('Exciter amount', 'exciterAmount', handlers.onAmount); amounts.exciterAmount = a.input; controls.appendChild(a.row); }
    if (key === 'bass') { const a = amountRow('Bass amount', 'bassAmount', handlers.onAmount); amounts.bassAmount = a.input; controls.appendChild(a.row); }
  }
  container.appendChild(panel);
  return { panel, presetSelect, inputs, outputs, toggles, amounts, stationEl: panel.querySelector('[data-eq-station]') };
}
