/* 🧊 CUBE: home-pager | 📅 2026-12-21 | 🎯 pure paging helpers: random popular start offset, queries and station dedupe */
export const PAGE_SIZE = 24;
export const POPULAR_SPAN = 4000;

export function baseQuery(route) {
  return {
    tag: route.tag || undefined,
    country: route.country || undefined,
    mode: route.mode !== 'default' ? route.mode : undefined,
    limit: PAGE_SIZE,
  };
}

export function cacheKey(query) { return JSON.stringify(query); }

export function isRandomHome(route) {
  return Boolean(route && route.kind === 'home' && route.mode === 'default' && !route.tag && !route.country);
}

/** Random start rank inside the clickcount-sorted popular pool, so every fresh page load differs. */
export function randomPopularOffset() { return Math.floor(Math.random() * POPULAR_SPAN); }

export function mergeStations(existing, batch) {
  const seen = new Set(); const out = [];
  for (const station of [...existing, ...batch]) {
    if (!station || !station.id || seen.has(station.id)) continue;
    seen.add(station.id); out.push(station);
  }
  return out;
}

export function readPageMeta(data, requestOffset, batchLength) {
  const next = data && Number.isFinite(data.next_offset) ? data.next_offset : requestOffset + batchLength;
  const more = batchLength > 0 && (!data || data.has_more !== false);
  return { nextOffset: next, hasMore: more };
}
