/* 🧊 CUBE: chat | 📅 2026-12-21 | 🎯 smart AI chat controller: persisted history/draft, Kilo API, verified actions */
import { getState, dispatch, subscribe } from './cube-state.js';
import { on, emit } from './cube-events.js';
import { chat } from './cube-api.js';
import { createChatDom } from './cube-chat-panel.js';
import { renderMessage } from './cube-chat-render.js';
import { presetById } from './cube-presets.js';
import { safeText } from './cube-format.js';

let dom = null;
let sending = false;
let abort = null;

function scrollBottom() { if (dom && dom.messagesEl) dom.messagesEl.scrollTop = dom.messagesEl.scrollHeight; }
function playStation(station, queue) {
  if (!station) return;
  emit('rf:play-station', { station, queue: Array.isArray(queue) && queue.length ? queue : [station] });
}
function handleAction(action, stations) {
  if (!action) return;
  if (action.type === 'play') { const station = (stations || []).find((s) => s.id === action.station_id); if (station) playStation(station, stations); }
  else if (action.type === 'eq') {
    const preset = presetById(action.preset);
    dispatch({ eq: { preset: preset.id, gains: [...preset.gains], open: true } });
    emit('rf:toast', { message: `Equalizer preset: ${preset.name}`, kind: 'ok' });
  } else if (action.type === 'navigate' && action.path) emit('rf:navigate', { path: action.path });
}
function paint(state) {
  if (!dom) return;
  const open = Boolean(state.chat.open);
  dom.robot.hidden = open; dom.panel.hidden = !open;
  if (!open) return;
  dom.messagesEl.innerHTML = '';
  for (const msg of state.chat.messages.slice(-60)) dom.messagesEl.appendChild(renderMessage(msg, playStation));
  if (sending) {
    const typing = document.createElement('div'); typing.className = 'rf-msg'; typing.dataset.role = 'assistant';
    const dots = document.createElement('span'); dots.className = 'rf-typing'; dots.setAttribute('aria-label', 'Assistant is thinking');
    for (let i = 0; i < 3; i += 1) dots.appendChild(document.createElement('i'));
    typing.appendChild(dots); dom.messagesEl.appendChild(typing);
  }
  scrollBottom();
}
async function send(text) {
  const content = safeText(text, 2000);
  if (!content || sending) return;
  const state = getState();
  const history = [...state.chat.messages, { role: 'user', content }].slice(-20);
  dispatch({ chat: { messages: history, draft: '', open: true } });
  sending = true; paint(getState());
  if (abort) abort.abort();
  const controller = new AbortController(); abort = controller;
  try {
    const context = { station: state.currentStation ? state.currentStation.name : null, eq_preset: state.eq.preset, genre: state.currentStation ? state.currentStation.genre : null, page: state.route };
    const data = await chat({ messages: history.map((m) => ({ role: m.role === 'user' ? 'user' : 'assistant', content: m.content })), context }, controller.signal);
    if (controller !== abort) return;
    const msg = { role: 'assistant', content: data.reply || 'Done.', source: data.source || 'local', stations: data.stations || [] };
    sending = false;
    dispatch({ chat: { messages: [...getState().chat.messages, msg].slice(-60) } });
    handleAction(data.action, data.stations || []);
  } catch (err) {
    if (err && err.name === 'AbortError') return;
    sending = false;
    const msg = { role: 'assistant', content: `Chat is unavailable right now: ${err.message || 'network error'}`, source: 'local', stations: [] };
    dispatch({ chat: { messages: [...getState().chat.messages, msg].slice(-60) } });
  }
  paint(getState());
}
export function initChat() {
  const root = document.getElementById('rf-chat-root'); if (!root) return;
  dom = createChatDom(root, {
    onRobot() { dispatch({ chat: { open: true, minimized: false }, eq: { open: false } }); queueMicrotask(() => dom.inputEl && dom.inputEl.focus()); },
    onMinimize() { dispatch({ chat: { open: false, minimized: true } }); },
    onClose() { dispatch({ chat: { open: false, minimized: false } }); },
    onSend(value) { dom.inputEl.value = ''; send(value); },
    onDraft(value) { dispatch({ chat: { draft: value } }); },
    onChip(chip) { dispatch({ chat: { topic: chip.label, draft: chip.prompt } }); dom.inputEl.value = ''; send(chip.prompt); },
  });
  on('rf:chat-toggle', () => { const open = getState().chat.open; dispatch(open ? { chat: { open: false } } : { chat: { open: true, minimized: false }, eq: { open: false } }); if (!open) queueMicrotask(() => dom.inputEl && dom.inputEl.focus()); });
  subscribe((state) => { paint(state); if (dom.inputEl && document.activeElement !== dom.inputEl) dom.inputEl.value = state.chat.draft || ''; });
  dom.inputEl.value = getState().chat.draft || '';
  paint(getState());
}
