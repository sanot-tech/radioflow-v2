/* 🧊 CUBE: storage | 📅 2026-12-21 | 🎯 MMORPG persistence layer over localStorage; every key namespaced */
const PREFIX = 'radioflow.v2.';

/** Read a persisted JSON value; corrupt data never breaks the app. */
export function read(key, fallback) {
  try {
    const raw = localStorage.getItem(PREFIX + key);
    if (raw === null) return fallback;
    return JSON.parse(raw);
  } catch { return fallback; }
}

/** Write synchronously on every state mutation; quota errors are reported, not thrown. */
export function write(key, value) {
  try {
    localStorage.setItem(PREFIX + key, JSON.stringify(value));
    return true;
  } catch { return false; }
}

export function remove(key) {
  try { localStorage.removeItem(PREFIX + key); return true; } catch { return false; }
}

/** Read old RadioFlow keys for one-time migration without overwriting new state. */
export function legacyRead(oldKey, fallback) {
  try {
    const raw = localStorage.getItem(oldKey);
    return raw === null ? fallback : JSON.parse(raw);
  } catch { return fallback; }
}

export function legacyRemove(oldKey) {
  try { localStorage.removeItem(oldKey); } catch { /* ignore */ }
}

export const STORAGE_PREFIX = PREFIX;
