# RadioFlow Enhancer for YouTube

A tiny Manifest V3 extension that applies the same real-time exciter + maximizer
(+ gentle 10-band clarity EQ) to YouTube audio, using native Web Audio nodes and
no per-frame JavaScript. It is event-driven: zero timers, zero polling, no
visualizer on YouTube, no network calls, no tracking.

## Install (unpacked, for testing)

1. Open `chrome://extensions`.
2. Enable **Developer mode**.
3. Click **Load unpacked** and select `extension/youtube`.
4. Open `https://www.youtube.com`, press play, and click the floating **RF +**
   button (bottom-left). It changes to **RF ✓** and the choice is persisted in
   `chrome.storage.local` across reloads. Click again to bypass.
5. On later visits the extension restores the toggle and attaches on the first
   user gesture (browser autoplay policy friendly).

## Cubes

- `audio.js` — builds the native graph once per video: 10 peaking/shelf filters,
  high-pass + soft `WaveShaper` exciter mixed at 10%, `DynamicsCompressor`
  maximizer, dry bypass gain for zero-glitch on/off.
- `content.js` — floating toggle, `chrome.storage.local` persistence, YouTube
  SPA navigation event glue. No timers, no polling, no background work while off.
