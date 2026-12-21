/* 🧊 CUBE: restore | 📅 2026-12-21 | 🎯 native CDP interaction script: events + rAF only, zero timers */
(async () => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  for (let i = 0; i < 1800; i += 1) { if (window.__radioflow && window.__radioflow.getState().currentStation) break; await raf(); }
  if (!window.__radioflow) return { error: 'app not booted' };
  const s = window.__radioflow.getState();
  return {
    restoredStation: s.currentStation ? s.currentStation.id : null,
    restoredVolume: s.volume,
    restoredAudioCenter: Boolean(s.audioCenter && s.audioCenter.open),
    restoredChat: s.chat.messages.length,
    restoredDraft: typeof s.chat.draft === 'string',
    storageKeys: Object.keys(localStorage).filter((k) => k.startsWith('radioflow.v2.')).sort(),
  };
})()
