/* 🧊 CUBE: audio-graph | 📅 2026-12-21 | 🎯 creates native Web Audio nodes once: EQ, exciter, compressor, bass, analyser */
import { BAND_CENTERS } from './cube-presets.js';

export function makeCurve() {
  const size = 1024;
  const curve = new Float32Array(size);
  for (let i = 0; i < size; i += 1) {
    const x = (i * 2) / (size - 1) - 1;
    curve[i] = Math.tanh(x * 2.4) * 0.72;
  }
  return curve;
}

/** Build the full native audio chain for one HTMLAudioElement. */
export function buildGraph(ctx, audioEl) {
  const source = ctx.createMediaElementSource(audioEl);
  const preamp = ctx.createGain();
  source.connect(preamp);
  const filters = BAND_CENTERS.map((hz, i) => {
    const f = ctx.createBiquadFilter();
    f.type = i === 0 ? 'lowshelf' : i === BAND_CENTERS.length - 1 ? 'highshelf' : 'peaking';
    f.frequency.value = hz; f.Q.value = 1.1; f.gain.value = 0;
    return f;
  });
  let tail = preamp;
  for (const f of filters) { tail.connect(f); tail = f; }
  const comp = ctx.createDynamicsCompressor();
  const dry = ctx.createGain(); tail.connect(dry); dry.connect(comp);
  const hp = ctx.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 3200;
  const shaper = ctx.createWaveShaper(); shaper.curve = makeCurve(); shaper.oversample = '2x';
  const wet = ctx.createGain(); wet.gain.value = 0;
  tail.connect(hp); hp.connect(shaper); shaper.connect(wet); wet.connect(comp);
  const bass = ctx.createBiquadFilter(); bass.type = 'lowshelf'; bass.frequency.value = 110; bass.gain.value = 0;
  const master = ctx.createGain(); master.gain.value = 1;
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 1024; analyser.smoothingTimeConstant = 0;
  analyser.minDecibels = -90; analyser.maxDecibels = -10;
  comp.connect(bass); bass.connect(master); master.connect(analyser); analyser.connect(ctx.destination);
  return { source, preamp, filters, dry, hp, shaper, wet, comp, bass, master, analyser };
}
