/* 🧊 CUBE: format | 📅 2026-12-21 | 🎯 pure station formatting, deterministic gradients, safe text */
export function cleanStationName(raw = '') {
  const words = String(raw).split(/\s+/).filter((w) => w && !/^\d+(\.\d+)?$/.test(w) && !/^\(?\d+(\.\d+)?(kbps|mhz|hz)?\)?$/i.test(w));
  const cleaned = words.join(' ').replace(/[^\p{L}\p{N}&\s']/gu, ' ').replace(/\s+/g, ' ').trim();
  if (!cleaned) return 'Radio';
  return cleaned.replace(/(^|[\s\-])(\p{L})/gu, (m, a, b) => a + b.toUpperCase());
}

const COUNTRY_SHORT = {
  'united states': 'USA', 'united states of america': 'USA', 'united kingdom': 'UK',
  'united kingdom of great britain and northern ireland': 'UK', 'russian federation': 'Russia',
  'czech republic': 'Czechia', 'south korea': 'Korea', 'korea, republic of': 'Korea',
};

/** Country labels read better without a leading article: "The Netherlands" -> "Netherlands". */
export function stripLeadingThe(name = '') {
  return String(name ?? '').trim().replace(/^the\s+/i, '').trim();
}

export function shortenCountryName(name = '') {
  const clean = stripLeadingThe(name) || 'Unknown';
  const mapped = COUNTRY_SHORT[clean.toLowerCase()];
  if (mapped) return mapped;
  return clean.length > 22 ? `${clean.slice(0, 20)}…` : clean;
}

export function formatBitrate(kbps) { return kbps > 0 ? `${kbps} kbps` : 'live stream'; }
export function isGlowStation(name = '') { return /radioflow|glow|neon|synth/i.test(String(name)); }

/** Deterministic hue per name; no randomness, survives reloads. */
export function gradientFor(name = '') {
  let hash = 0;
  for (const ch of String(name)) hash = (hash * 31 + ch.charCodeAt(0)) >>> 0;
  const h1 = hash % 360;
  const h2 = (h1 + 46) % 360;
  return `linear-gradient(135deg, hsl(${h1} 72% 42%), hsl(${h2} 78% 30%))`;
}

export function initialOf(name = '') { return cleanStationName(name).slice(0, 1).toUpperCase() || 'R'; }
export function safeText(value, max = 200) { return String(value ?? '').replace(/[\u0000-\u001f]/g, ' ').trim().slice(0, max); }

export function capitalizeWords(text = '') { return String(text).replace(/(^|[\s\-/,&])(\p{L})/gu, (m, a, b) => a + b.toUpperCase()); }
