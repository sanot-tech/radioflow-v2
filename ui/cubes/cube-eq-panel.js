/* 🧊 CUBE: eq-panel | 📅 2026-12-21 | 🎯 equalizer block inside Now Playing cube; opens only with a station, saves every input */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { presetById } from './cube-presets.js';
import { createEqDom } from './cube-eq-view.js';
import { cleanStationName } from './cube-format.js';

let root = null; let dom = null;

function openAllowed() {
  if (getState().currentStation) return true;
  emit('rf:toast', { message: 'Choose a station first to open the equalizer', kind: 'info' });
  return false;
}
function sync(state) {
  if (!root || !dom) return;
  root.hidden = !(state.eq.open && Boolean(state.currentStation));
  const host = root.closest('#rf-now-playing'); if (host) host.dataset.eqOpen = String(!root.hidden);
  if (root.hidden) return;
  const station = state.currentStation;
  dom.stationEl.textContent = station ? cleanStationName(station.name) : '';
  dom.presetSelect.value = state.eq.preset || 'flat';
  dom.inputs.forEach((input, i) => {
    const gain = Number(state.eq.gains[i]) || 0;
    if (document.activeElement !== input) input.value = String(gain);
    dom.outputs[i].textContent = gain > 0 ? `+${gain}` : `${gain}`;
    const band = input.closest('.rf-eq-band'); if (band) band.style.setProperty('--eq-fill', String((gain + 12) / 24));
  });
  for (const [key, btn] of Object.entries(dom.toggles)) btn.setAttribute('aria-checked', String(Boolean(state.enhancer[key])));
  dom.amounts.exciterAmount.value = String(state.enhancer.exciterAmount);
  dom.amounts.bassAmount.value = String(state.enhancer.bassAmount);
}
export function initEqPanel() {
  root = document.getElementById('rf-eq-panel'); if (!root) return;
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
  on('rf:eq-toggle', () => { if (!openAllowed()) return; const next = !getState().eq.open; dispatch(next ? { eq: { open: true }, chat: { open: false } } : { eq: { open: false } }); if (next) emit('rf:view-follow', { selector: '#rf-eq-panel' }); });
  on('rf:eq-open', () => { if (openAllowed()) { dispatch({ eq: { open: true }, chat: { open: false } }); emit('rf:view-follow', { selector: '#rf-eq-panel' }); } });
  subscribe(sync); sync(getState());
}
