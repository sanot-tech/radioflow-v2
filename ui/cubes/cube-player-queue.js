/* 🧊 CUBE: player-queue | 📅 2026-12-21 | 🎯 recent history and next/previous station selection, pure functions */
export function addRecent(recent, station) {
  return [station, ...(recent || []).filter((s) => s.id !== station.id)].slice(0, 8);
}
export function pickNext(list, currentId, failedIds = [], direction = 1) {
  if (!Array.isArray(list) || !list.length) return null;
  const start = Math.max(0, list.findIndex((s) => s.id === currentId));
  const step = direction < 0 ? -1 : 1;
  for (let k = 1; k <= list.length; k += 1) {
    const idx = ((start + step * k) % list.length + list.length) % list.length;
    const station = list[idx];
    if (!failedIds.includes(station.id)) return station;
  }
  return null;
}
