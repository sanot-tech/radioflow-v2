(async (mode) => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const waitFor = async (pred, frames = 400) => { for (let i = 0; i < frames; i += 1) { if (pred()) return true; await raf(); } return Boolean(pred()); };
  const $ = (s) => document.querySelector(s);
  const out = {};
  if (mode === 'desktop') {
    const station = { id: 'rf-test-tone', name: 'RadioFlow Test Tone', genre: 'Test', country: 'Local', bitrate: 128, image: '', tags: 'test tone', preset: 'flat', votes: 1, clicks: 1, stream: '/test/tone.wav' };
    document.dispatchEvent(new CustomEvent('rf:play-station', { detail: { station, queue: [station] } }));
    await waitFor(() => $('.rf-status-pill')?.dataset.phase === 'playing');
    await raf(); await raf(); await raf();
    if (mode === 'desktop') {
      const audioEl = document.getElementById('rf-audio');
      const events = [];
      ['playing', 'ended', 'error', 'waiting', 'pause', 'loadstart', 'canplay'].forEach((name) => audioEl.addEventListener(name, () => events.push(name + '@' + audioEl.currentTime.toFixed(2) + ':' + ($('.rf-status-pill')?.dataset.phase || ''))));
      const gotEnd = await new Promise((resolve) => {
        let done = false;
        const onEnd = () => { if (!done) { done = true; resolve(true); } };
        audioEl.addEventListener('ended', onEnd);
        (async () => { for (let i = 0; i < 170 && !done; i += 1) await raf(); if (!done) { audioEl.removeEventListener('ended', onEnd); resolve(false); } })();
      });
      const gotReplay = gotEnd ? await new Promise((resolve) => {
        let done = false;
        const onPlay = () => { if (!done) { done = true; resolve($('.rf-status-pill')?.dataset.phase === 'playing'); } };
        audioEl.addEventListener('playing', onPlay);
        (async () => { for (let i = 0; i < 120 && !done; i += 1) await raf(); if (!done) { audioEl.removeEventListener('playing', onPlay); resolve(false); } })();
      }) : false;
      out.toneReconnected = Boolean(gotReplay);
      out.debug = { gotEnd, events, ended: audioEl.ended, paused: audioEl.paused, readyState: audioEl.readyState, phase: $('.rf-status-pill')?.dataset.phase };
    }
    const wave = $('#rf-visualizer canvas');
    out.playingPhase = $('.rf-status-pill')?.dataset.phase;
    out.audio = window.__radioflow.audioDebug();
    out.canvasBefore = wave ? wave.toDataURL().length : 0;
    const eqBtn = $('[data-player="eq"]');
    if (!document.querySelector('.rf-drawer') || document.querySelector('.rf-drawer').hidden) { if (eqBtn) eqBtn.click(); await raf(); await raf(); }
    out.eqOpen = Boolean($('.rf-drawer') && !$('.rf-drawer').hidden);
    const vol = $('[data-volume]'); if (vol) { vol.value = '55'; vol.dispatchEvent(new Event('input', { bubbles: true })); }
    await raf();
    out.volume = window.__radioflow.getState().volume;
    const chatBtn = $('.rf-tool[data-fixed-action="chat"]'); if (chatBtn) chatBtn.click();
    await raf(); await raf();
    out.chatOpen = Boolean($('.rf-chat-panel') && !$('.rf-chat-panel').hidden);
    const chatInput = $('[data-chat-input]'); const form = $('[data-chat-form]');
    if (chatInput && form) { chatInput.value = 'play jazz'; chatInput.dispatchEvent(new Event('input', { bubbles: true })); form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })); }
    await waitFor(() => document.querySelectorAll('.rf-msg[data-role="assistant"] .rf-msg-meta').length > 0, 600);
    out.chatMessages = window.__radioflow.getState().chat.messages.length;
    const replies = Array.from(document.querySelectorAll('.rf-msg[data-role="assistant"]'));
    out.lastAssistant = replies.length ? replies[replies.length - 1].textContent.slice(0, 160) : '';
    out.stationAfterChat = window.__radioflow.getState().currentStation ? window.__radioflow.getState().currentStation.id : null;
    await raf(); await raf();
  } else if (mode === 'mobile') {
    const menu = $('.rf-menu-btn'); if (menu) menu.click();
    await raf(); await raf();
    out.menuOpen = $('#rf-header')?.dataset.menuOpen === 'true';
    if (menu) menu.click();
    await raf();
    const sound = $('.rf-tool[data-fixed-action="sound"]'); if (sound) sound.click();
    await raf(); await raf();
    out.eqOpen = Boolean($('.rf-drawer') && !$('.rf-drawer').hidden);
  } else {
    const sound = $('.rf-tool[data-fixed-action="sound"]'); if (sound) sound.click();
    await raf(); await raf();
    out.eqOpen = Boolean($('.rf-drawer') && !$('.rf-drawer').hidden);
  }
  return out;
})
