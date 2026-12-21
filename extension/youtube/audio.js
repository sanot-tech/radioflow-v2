/* 🧊 CUBE: youtube-audio | 📅 2026-12-21 | 🎯 lightweight native Web Audio exciter + maximizer + 10-band enhancer for any video */
// 🔲 FACES: input → video element + toggle | output → enhanced audio | errors → false
// 🧬 KIND: Face (audio adapter) | REPLACE: content.js only calls window.RFEnhancer.apply(video, enabled)
// 🧩 NEIGHBORS: YouTube content cube | ⚡ PATH: native audio thread; JS only on user toggle, no per-frame work
(() => {
  'use strict';
  const BANDS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  const CLARITY = [1.5, 1, 0, 0, 0.5, 1, 2, 2.5, 3, 2.5];
  let ctx = null;
  let graph = null;
  let currentVideo = null;

  function makeCurve() {
    const size = 1024;
    const curve = new Float32Array(size);
    for (let i = 0; i < size; i += 1) {
      const x = (i * 2) / (size - 1) - 1;
      curve[i] = Math.tanh(x * 2.2) * 0.7;
    }
    return curve;
  }

  function cleanup() {
    if (!graph) return;
    try { graph.source.disconnect(); } catch { /* already disconnected */ }
    try { graph.bypass.disconnect(); } catch { /* already disconnected */ }
    try { graph.master.disconnect(); } catch { /* already disconnected */ }
    graph = null;
  }

  function build(video) {
    cleanup();
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return false;
    if (!ctx) ctx = new AC({ latencyHint: 'interactive' });
    const source = ctx.createMediaElementSource(video);
    const bypass = ctx.createGain();
    bypass.gain.value = 1;
    source.connect(bypass);
    bypass.connect(ctx.destination);
    const preamp = ctx.createGain();
    preamp.gain.value = 0.86;
    source.connect(preamp);
    let tail = preamp;
    const filters = BANDS.map((hz, i) => {
      const f = ctx.createBiquadFilter();
      f.type = i === 0 ? 'lowshelf' : i === BANDS.length - 1 ? 'highshelf' : 'peaking';
      f.frequency.value = hz;
      f.Q.value = 1.1;
      f.gain.value = CLARITY[i];
      return f;
    });
    for (const f of filters) { tail.connect(f); tail = f; }
    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -16; comp.knee.value = 18; comp.ratio.value = 3.5; comp.attack.value = 0.004; comp.release.value = 0.18;
    const dry = ctx.createGain();
    tail.connect(dry); dry.connect(comp);
    const hp = ctx.createBiquadFilter(); hp.type = 'highpass'; hp.frequency.value = 3200;
    const shaper = ctx.createWaveShaper(); shaper.curve = makeCurve(); shaper.oversample = 'none';
    const wet = ctx.createGain(); wet.gain.value = 0.1;
    tail.connect(hp); hp.connect(shaper); shaper.connect(wet); wet.connect(comp);
    const master = ctx.createGain(); master.gain.value = 0;
    comp.connect(master); master.connect(ctx.destination);
    graph = { source, bypass, master, preamp, filters, wet, comp, shaper };
    currentVideo = video;
    return true;
  }

  /** Apply persisted toggle state to a video element. Creation happens only on a user gesture. */
  async function apply(video, enabled) {
    if (!video) return false;
    try {
      if (!graph || currentVideo !== video) { if (!build(video)) return false; }
      if (ctx.state === 'suspended') { ctx.resume().catch(() => {}); }
      graph.bypass.gain.value = enabled ? 0 : 1;
      graph.master.gain.value = enabled ? 0.94 : 0;
      return true;
    } catch { return false; }
  }
  window.RFEnhancer = { apply };
})();
