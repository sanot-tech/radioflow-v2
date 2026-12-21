/* 🧊 CUBE: spectrum-map | 📅 2026-12-21 | 🎯 log-frequency band mapping and peak math; no DOM, no state */
/** Precompute bin ranges for a log-spaced bar layout once (no per-frame allocation). */
export function createBandMap(barCount, binCount) {
  const ranges = new Array(barCount);
  const maxBin = Math.max(1, binCount - 1);
  let prev = 0;
  for (let i = 0; i < barCount; i += 1) {
    const t = i / Math.max(1, barCount - 1);
    const hi = Math.max(prev + 1, Math.round(Math.pow(maxBin, t) || 1));
    ranges[i] = [prev, Math.min(binCount, hi)];
    prev = hi;
  }
  return ranges;
}

/** Collapse FFT bytes into normalized [0,1] bar levels using per-band max. */
export function levelsFromBytes(bytes, ranges, out, gain = 1.18) {
  for (let i = 0; i < ranges.length; i += 1) {
    const [lo, hi] = ranges[i];
    let peak = 0;
    for (let j = lo; j < hi; j += 1) { if (bytes[j] > peak) peak = bytes[j]; }
    out[i] = Math.min(1, (peak / 255) * gain);
  }
  return out;
}

/** Smooth rising bars and slowly falling peaks; dt in seconds, frame-rate independent. */
export function smoothLevels(levels, previous, peaks, dt) {
  const rise = 1 - Math.exp(-18 * dt);
  const fall = 1 - Math.exp(-7 * dt);
  const peakFall = 0.22 * dt;
  for (let i = 0; i < levels.length; i += 1) {
    const prev = previous[i] || 0;
    const next = levels[i] > prev ? prev + (levels[i] - prev) * rise : prev + (levels[i] - prev) * fall;
    previous[i] = next;
    const peak = peaks[i] || 0;
    peaks[i] = next > peak ? next : Math.max(0, peak - peakFall);
  }
  return previous;
}
