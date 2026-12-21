/* 🧊 CUBE: events | 📅 2026-12-21 | 🎯 document event bus; cubes talk only through events */
export function on(event, handler, target = document) {
  target.addEventListener(event, handler);
  return () => target.removeEventListener(event, handler);
}

export function emit(event, detail) {
  document.dispatchEvent(new CustomEvent(event, { detail }));
}

export function once(event, handler, target = document) {
  target.addEventListener(event, handler, { once: true });
}
