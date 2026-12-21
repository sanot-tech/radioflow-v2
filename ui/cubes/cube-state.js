/* 🧊 CUBE: state | 📅 2026-12-21 | 🎯 single persisted state tree; dispatch saves synchronously on every event */
import { read, write, remove, legacyRead, legacyRemove } from './cube-storage.js';

const KEY = 'state';
const BANDS = () => [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const DEFAULTS = () => ({
  version: 2,
  route: '/',
  volume: 0.72,
  muted: false,
  wasPlaying: false,
  currentStation: null,
  queue: [],
  recent: [],
  favorites: [],
  search: '',
  filters: { genre: '', country: '', mode: 'default' },
  taxonomy: { genres: [], countries: [] },
  audioCenter: { open: false },
  stationsCache: { key: '', items: [], offset: 0, nextOffset: 0, hasMore: true },
  chat: { open: false, minimized: false, messages: [], draft: '', topic: '' },
  settings: { notifications: true, guideSeen: false, showFps: false, visualizerMode: 'cubes', palette: 'aurora', quality: 'auto', reducedFx: false, menuOpen: false },
  eq: { open: false, preset: 'flat', gains: BANDS(), customGains: BANDS() },
  enhancer: { exciter: true, exciterAmount: 0.35, bass: false, bassAmount: 0.25, maximizer: true },
  recordings: [],
  searchOverlay: { query: '', history: [] },
});

function isObj(v) { return v && typeof v === 'object' && !Array.isArray(v); }
function merge(base, patch) {
  if (!isObj(base) || !isObj(patch)) return patch === undefined ? base : patch;
  const out = { ...base };
  for (const key of Object.keys(patch)) out[key] = merge(base[key], patch[key]);
  return out;
}
function hydrate(saved) {
  let next = merge(DEFAULTS(), isObj(saved) ? saved : {});
  const legacyChat = legacyRead('radioflow_chat_messages', null);
  if (next.chat.messages.length === 0 && Array.isArray(legacyChat)) {
    next.chat.messages = legacyChat
      .filter((m) => m && (m.role === 'user' || m.role === 'assistant') && typeof m.content === 'string')
      .slice(-60)
      .map((m) => ({ role: m.role, content: m.content.slice(0, 4000), source: 'local', stations: [] }));
    legacyRemove('radioflow_chat_messages');
  }
  return next;
}

let state = hydrate(read(KEY, null));
write(KEY, state);
const listeners = new Set();

/** Return the current immutable snapshot. */
export function getState() { return state; }

/** Apply a deep partial patch, persist synchronously, then notify subscribers. */
export function dispatch(patch) {
  state = merge(state, patch);
  write(KEY, state);
  for (const fn of listeners) fn(state);
  return state;
}

export function subscribe(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

/** Escape hatch for full reset from Settings. Recreates defaults and persists. */
export function resetState() {
  remove(KEY);
  state = DEFAULTS();
  write(KEY, state);
  for (const fn of listeners) fn(state);
  return state;
}
