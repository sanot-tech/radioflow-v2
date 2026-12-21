/* 🧊 CUBE: player-transport | 📅 2026-12-21 | 🎯 HTMLAudioElement events + one-shot gesture resume; no timers */
export function errorText(el) {
  const code = el && el.error ? el.error.code : 0;
  const names = { 1: 'playback aborted', 2: 'network error', 3: 'stream decoding failed', 4: 'stream format not supported' };
  return names[code] || 'stream unavailable';
}

/** Bind audio element events to controller hooks; switching guards pause noise while changing src. */
export function bindAudioEvents(el, hooks) {
  el.addEventListener('playing', hooks.onPlaying);
  el.addEventListener('waiting', hooks.onWaiting);
  el.addEventListener('stalled', hooks.onStalled);
  el.addEventListener('pause', hooks.onPause);
  el.addEventListener('ended', hooks.onEnded);
  el.addEventListener('error', hooks.onError);
  return () => {
    el.removeEventListener('playing', hooks.onPlaying);
    el.removeEventListener('waiting', hooks.onWaiting);
    el.removeEventListener('stalled', hooks.onStalled);
    el.removeEventListener('pause', hooks.onPause);
    el.removeEventListener('ended', hooks.onEnded);
    el.removeEventListener('error', hooks.onError);
  };
}

/** Resume persisted playback on the first user gesture (browser autoplay policy friendly). */
export function armGestureResume(resume) {
  let armed = true;
  const fire = () => {
    if (!armed) return;
    armed = false;
    document.removeEventListener('pointerdown', fire, true);
    document.removeEventListener('keydown', fire, true);
    resume();
  };
  document.addEventListener('pointerdown', fire, true);
  document.addEventListener('keydown', fire, true);
  return () => { armed = false; document.removeEventListener('pointerdown', fire, true); document.removeEventListener('keydown', fire, true); };
}
