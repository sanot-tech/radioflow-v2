/* 🧊 CUBE: api | 📅 2026-12-21 | 🎯 fetch port to Rust relay; configurable base for Vercel preview */
const configured = (typeof window !== 'undefined' && window.RF_RELAY_URL) ? String(window.RF_RELAY_URL) : '';
const BASE = configured.replace(/\/+$/, '');

export function apiUrl(path) { return `${BASE}${path}`; }

/** Stream paths from the server are relative; prefix only when a cross-origin relay is configured. */
export function streamUrl(stream) {
  if (!stream) return '';
  if (/^(https?:|blob:|data:|\/test\/)/.test(stream)) return stream.startsWith('/') && BASE ? `${BASE}${stream}` : stream;
  return BASE ? `${BASE}${stream}` : stream;
}

async function request(path, options = {}) {
  const response = await fetch(apiUrl(path), { credentials: 'omit', ...options });
  const type = response.headers.get('content-type') || '';
  const body = type.includes('application/json') ? await response.json() : await response.text();
  if (!response.ok) {
    const error = new Error(body && body.error ? body.error : `HTTP ${response.status}`);
    error.status = response.status;
    throw error;
  }
  return body;
}

export function getStations(params = {}, signal) {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== '' && value !== 0 || (key === 'offset' && value === 0)) query.set(key, String(value));
  }
  return request(`/api/stations?${query.toString()}`, { signal });
}

export function chat(payload, signal) {
  return request('/api/chat', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload), signal });
}

export function health() { return request('/api/health'); }
export function getGenres(signal) { return request('/api/genres', { signal }); }
export function getCountries(signal) { return request('/api/countries', { signal }); }
