/* 🧊 CUBE: eq-panel | 📅 2026-12-21 | 🎯 equalizer + enhancer controller; state persisted on every input event */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on } from './cube-events.js';
import { presetById } from './cube-presets.js';
import { createEqDom } from './cube-eq-view.js';

let dom = null;

function sync(state) {
  if (!dom) return;
  dom.panel.hidden = !state.eq.open;
  if (dom.panel.hidden) return;
  dom.presetSelect.value = state.eq.preset || 'flat';
  dom.inputs.forEach((input, i) => {
    const gain = Number(state.eq.gains[i]) || 0;
    if (document.activeElement !== input) input.value = String(gain);
    dom.outputs[i].textContent = gain > 0 ? `+${gain}` : `${gain}`;
  });
  for (const [key, btn] of Object.entries(dom.toggles)) btn.setAttribute('aria-checked', String(Boolean(state.enhancer[key])));
  dom.amounts.exciterAmount.value = String(state.enhancer.exciterAmount);
  dom.amounts.bassAmount.value = String(state.enhancer.bassAmount);
}

export function initEqPanel() {
  const root = document.getElementById('rf-eq-panel');
  if (!root) return;
  dom = createEqDom(root, {
    onPreset(value) {
      const state = getState();
      const next = value === 'custom' ? state.eq.customGains : [...presetById(value).gains];
      dispatch({ eq: { preset: value, gains: next } });
    },
    onBand(index, value, output) {
      const state = getState();
      const gains = [...state.eq.gains]; gains[index] = value;
      if (output) output.textContent = value > 0 ? `+${value}` : `${value}`;
      dispatch({ eq: { preset: 'custom', gains, customGains: gains } });
    },
    onClose() { dispatch({ eq: { open: false } }); },
    onReset() { dispatch({ eq: { preset: 'flat', gains: [0,0,0,0,0,0,0,0,0,0] } }); },
    onToggle(key) { dispatch({ enhancer: { [key]: !getState().enhancer[key] } }); },
    onAmount(key, value) { dispatch({ enhancer: { [key]: value } }); },
  });
  on('rf:eq-toggle', () => { const next = !getState().eq.open; dispatch(next ? { eq: { open: true }, chat: { open: false } } : { eq: { open: false } }); });
  on('rf:eq-open', () => dispatch({ eq: { open: true }, chat: { open: false } }));
  on('click', (event) => { const target = event.target.closest('[data-rf-action="eq-open"]'); if (target) { event.preventDefault(); dispatch({ eq: { open: true }, chat: { open: false } }); } });
  subscribe(sync); sync(getState());
}
