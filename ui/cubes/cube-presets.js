/* 🧊 CUBE: presets-ui | 📅 2026-12-21 | 🎯 10-band curves and labels mirrored with Rust law; curated, distinct */
export const BAND_CENTERS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
export const BAND_LABELS = ['31', '62', '125', '250', '500', '1K', '2K', '4K', '8K', '16K'];
export const PRESETS = [
  { id: 'flat', name: 'Flat', gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
  { id: 'rock', name: 'Rock', gains: [-3, -2, -1, 0, 1, 2, 3, 4, 4, 3] },
  { id: 'pop', name: 'Pop', gains: [1, 1, 0, 1, 2, 3, 2, 1, 0, 0] },
  { id: 'jazz', name: 'Jazz', gains: [3, 2, 1, 0, 0, 1, 2, 2, 2, 1] },
  { id: 'classical', name: 'Classical', gains: [3, 2, 1, 0, 0, 1, 1, 2, 3, 3] },
  { id: 'bass', name: 'Bass Boost', gains: [6, 5, 3, 1, 0, -1, -2, -2, -1, 0] },
  { id: 'vocal', name: 'Vocal', gains: [-2, -2, -1, 0, 2, 4, 3, 1, 0, -1] },
  { id: 'electronic', name: 'Electronic', gains: [4, 3, 1, 0, -1, 1, 2, 3, 4, 4] },
  { id: 'hiphop', name: 'Hip-Hop', gains: [5, 4, 2, 1, 0, -1, 0, 1, 2, 2] },
  { id: 'metal', name: 'Metal', gains: [3, 2, 0, -1, -1, 0, 2, 3, 4, 4] },
  { id: 'news', name: 'News / Talk', gains: [-4, -3, -1, 0, 2, 4, 3, 1, -1, -2] },
  { id: 'night', name: 'Night', gains: [-4, -3, -2, 0, 1, 2, 1, 0, -1, -2] },
  { id: 'acoustic', name: 'Acoustic', gains: [2, 1, 1, 1, 2, 2, 2, 1, 1, 0] },
  { id: 'latin', name: 'Latin', gains: [4, 3, 1, 0, -1, 0, 1, 2, 3, 3] },
  { id: 'reggae', name: 'Reggae', gains: [3, 2, 0, -1, 0, 1, 1, 2, 3, 3] },
  { id: 'lofi', name: 'Lo-Fi', gains: [2, 2, 1, 0, -1, 0, 1, 0, 1, 2] },
];
export function presetById(id) { return PRESETS.find((p) => p.id === id) || PRESETS[0]; }
export function flatGains() { return [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]; }
