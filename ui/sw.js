/* 🧊 CUBE: service-worker | 📅 2026-12-21 | 🎯 passthrough PWA shell; no audio caching, no timers */
self.addEventListener('install', () => { self.skipWaiting(); });
self.addEventListener('activate', (event) => { event.waitUntil(self.clients.claim()); });
self.addEventListener('fetch', () => { /* browser default network path; persistence is localStorage, not SW cache */ });
