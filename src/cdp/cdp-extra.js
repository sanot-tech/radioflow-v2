(async (mode) => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const waitFor = async (pred, frames = 500) => { for (let i = 0; i < frames; i += 1) { if (pred()) return true; await raf(); } return Boolean(pred()); };
  const $ = (s) => document.querySelector(s);
  const out = {};
  await waitFor(() => Boolean(window.__radioflow), 1800);
  const audio = () => document.getElementById('rf-audio');
  const status = () => ($('#rf-now-status')?.textContent || '').trim();
  const tone = { id: 'rf-test-tone', name: 'RadioFlow Test Tone', genre: 'Test', country: 'Local', bitrate: 128, image: '/favicon.svg', tags: 'test tone', preset: 'flat', votes: 1, clicks: 1, stream: '/test/tone.wav' };
  const startTone = () => document.dispatchEvent(new CustomEvent('rf:play-station', { detail: { station: tone, queue: [tone] } }));
  const playing = (frames = 320) => waitFor(() => status() === 'Playing' && audio() && !audio().paused, frames);
  const settleScroll = async () => { let prev = window.scrollY; let stable = 0; for (let i = 0; i < 240; i += 1) { await raf(); if (Math.abs(window.scrollY - prev) < 1) stable += 1; else stable = 0; prev = window.scrollY; if (stable >= 3 && i > 8) break; } };
  const acEqFits = () => { const eq = $('[data-ac-eq]'); const sliders = eq ? Array.from(eq.querySelectorAll('.rf-eq-band input')) : []; const r = eq ? eq.getBoundingClientRect() : null; return Boolean(r && r.left >= -1 && r.right <= window.innerWidth + 1 && sliders.length === 10 && sliders.every((s) => { const x = s.getBoundingClientRect(); return x.height >= 20 && x.width >= 4; })); };
  if (mode === 'desktop') {
    startTone(); await playing(); await raf();
    const a = audio();
    out.stallRecovered = await new Promise((resolve) => {
      let done = false; const onPlay = () => { if (!done) { done = true; resolve(true); } };
      a.addEventListener('playing', onPlay); a.dispatchEvent(new Event('waiting'));
      (async () => { for (let i = 0; i < 200 && !done; i += 1) await raf(); if (!done) { a.removeEventListener('playing', onPlay); resolve(false); } })();
    });
    await playing(160);
    out.pauseRecovered = await new Promise((resolve) => {
      let done = false; const onPlay = () => { if (!done) { done = true; resolve(true); } };
      a.addEventListener('playing', onPlay); a.pause();
      (async () => { for (let i = 0; i < 100 && !done; i += 1) await raf(); if (!done) { a.removeEventListener('playing', onPlay); resolve(false); } })();
    });
    await playing(160);
    const canvas = $('#rf-visualizer canvas'); const seen = new Set([window.__radioflow.getState().settings.visualizerMode]);
    if (canvas) { for (let i = 0; i < 8; i += 1) { canvas.click(); await raf(); seen.add(window.__radioflow.getState().settings.visualizerMode); } }
    out.modeCycleOk = seen.size >= 8;
    const b = audio();
    const gotEnd = await new Promise((resolve) => {
      let done = false; const onEnd = () => { if (!done) { done = true; resolve(true); } };
      b.addEventListener('ended', onEnd);
      (async () => { for (let i = 0; i < 240 && !done; i += 1) await raf(); if (!done) { b.removeEventListener('ended', onEnd); resolve(false); } })();
    });
    const gotReplay = gotEnd ? await new Promise((resolve) => {
      let done = false; const onPlay = () => { if (!done) { done = true; resolve(true); } };
      b.addEventListener('playing', onPlay);
      (async () => { for (let i = 0; i < 160 && !done; i += 1) await raf(); if (!done) { b.removeEventListener('playing', onPlay); resolve(false); } })();
    }) : false;
    out.toneReconnected = Boolean(gotReplay);
    await playing(120); await raf(); await raf();
    out.playingPhase = status();
    out.audio = window.__radioflow.audioDebug();
    out.nowPlayingVisible = Boolean($('#rf-now-playing') && !$('#rf-now-playing').hidden);
    const fixedRect = $('#rf-fixed-controls')?.getBoundingClientRect(); const cardRect0 = $('.rf-now-card')?.getBoundingClientRect();
    out.toolbarPlayerGap = fixedRect && cardRect0 ? Math.round(cardRect0.top - fixedRect.bottom) : -999;
    const mainCanvas = $('#rf-visualizer canvas'); out.visualizerSized = Boolean(mainCanvas && mainCanvas.width > 100 && mainCanvas.height > 50);
    const eqBtn = $('#rf-now-actions button[aria-label="Open equalizer for this station"]');
    if (eqBtn && $('#rf-eq-panel')?.hidden !== false) { eqBtn.click(); await raf(); await raf(); }
    if (eqBtn && $('#rf-now-actions button[aria-label="Open equalizer for this station"]')) { await settleScroll(); }
    out.eqOpen = Boolean($('#rf-eq-panel') && !$('#rf-eq-panel').hidden);
    out.eqStation = ($('[data-eq-station]')?.textContent || '').trim();
    const eqRoot = $('#rf-eq-panel'); const cardEl = $('.rf-now-card'); const eqRect = eqRoot ? eqRoot.getBoundingClientRect() : null; const cardRect = cardEl ? cardEl.getBoundingClientRect() : null;
    const eqSliders = eqRoot ? Array.from(eqRoot.querySelectorAll('.rf-eq-band input')).map((el) => el.getBoundingClientRect()) : [];
    const bandsRect = eqRoot ? eqRoot.querySelector('.rf-eq-bands')?.getBoundingClientRect() : null;
    out.eqAutoScaleOk = Boolean(eqRect && cardRect && !eqRoot.hidden && eqSliders.length === 10 && eqSliders.every((r) => r.width > 6 && r.height > 30) && eqRect.left >= cardRect.left - 2 && eqRect.right <= cardRect.right + 2);
    out.eqHugeFullWidth = Boolean(!eqRoot.hidden && bandsRect && cardRect && Math.abs(bandsRect.width - cardRect.width) <= 5 && bandsRect.height >= 160 && eqSliders.length === 10 && eqSliders.every((r) => r.width >= 20 && r.height >= 140));
    const visRect = $('#rf-visualizer')?.getBoundingClientRect(); const nowCardRect = $('.rf-now-card')?.getBoundingClientRect();
    out.visualizerFillsCard = Boolean(visRect && nowCardRect && nowCardRect.height >= 250 && Math.abs(visRect.width - nowCardRect.width) <= 4 && Math.abs(visRect.height - nowCardRect.height) <= 4);
    const pArt = $('.rf-player-now img'); await waitFor(() => !pArt || pArt.complete, 100);
    out.playerArtwork = Boolean(pArt && pArt.complete && pArt.naturalWidth > 0);
    const vol = $('[data-volume]'); if (vol) { vol.value = '55'; vol.dispatchEvent(new Event('input', { bubbles: true })); }
    await raf(); out.volume = window.__radioflow.getState().volume;
    const chatBtn = $('.rf-tool[data-fixed-action="chat"]'); if (chatBtn) chatBtn.click(); await raf(); await raf();
    out.chatOpen = Boolean($('.rf-chat-panel') && !$('.rf-chat-panel').hidden);
    const input = $('[data-chat-input]'); const form = $('[data-chat-form]');
    if (input && form) { input.value = 'play jazz'; input.dispatchEvent(new Event('input', { bubbles: true })); form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })); }
    await waitFor(() => Array.from(document.querySelectorAll('.rf-msg[data-role="assistant"]')).some((el) => !el.querySelector('.rf-typing') && el.textContent.trim().length > 10), 700);
    out.chatMessages = window.__radioflow.getState().chat.messages.length;
    const replies = Array.from(document.querySelectorAll('.rf-msg[data-role="assistant"]'));
    out.lastAssistant = replies.length ? replies[replies.length - 1].textContent.slice(0, 160) : '';
    out.stationAfterChat = window.__radioflow.getState().currentStation ? window.__radioflow.getState().currentStation.id : null;
    window.scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' }); await raf(); await raf();
    document.dispatchEvent(new CustomEvent('rf:play-station', { detail: { station: tone, queue: [tone] } }));
    await settleScroll(); await raf(); await raf();
    const npRect = document.getElementById('rf-now-playing')?.getBoundingClientRect();
    out.autoScrolledToPlayer = Boolean(npRect && npRect.top >= -2 && npRect.top < window.innerHeight * 0.65 && npRect.bottom > 60);
    const tilesBefore = document.querySelectorAll('#rf-grid .rf-tile').length;
    window.scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' });
    await raf(); await raf();
    await waitFor(() => document.querySelectorAll('#rf-grid .rf-tile').length > tilesBefore, 800);
    out.infiniteScrollLoaded = document.querySelectorAll('#rf-grid .rf-tile').length > tilesBefore;
    await raf(); await raf();
    out.miniDockVisible = document.getElementById('rf-viz-mini')?.dataset.show === 'true';
    out.miniDockClip = document.getElementById('rf-viz-mini-canvas')?.style.getPropertyValue('--rf-dock-hide') || '';
    const topViz = document.getElementById('rf-visualizer'); const vr = topViz.getBoundingClientRect();
    window.scrollTo({ top: window.scrollY + vr.top + vr.height * 0.5, behavior: 'instant' });
    await raf(); await raf();
    const hidePct = parseFloat(document.getElementById('rf-viz-mini-canvas')?.style.getPropertyValue('--rf-dock-hide') || '-1');
    out.mirrorSplitOk = Boolean(document.getElementById('rf-viz-mini')?.dataset.show === 'true' && hidePct > 20 && hidePct < 80);
    out.mirrorSplitPct = hidePct;
    window.scrollTo({ top: 0, behavior: 'instant' }); await raf(); await raf();
    out.miniHiddenAtTop = document.getElementById('rf-viz-mini')?.dataset.show !== 'true';
  } else if (mode === 'tablet') {
    const genres = $('.rf-tool[data-fixed-action="genres"]'); if (genres) genres.click();
    await waitFor(() => document.querySelectorAll('.rf-select-panel[data-panel="genre"] .rf-modal-item').length > 0, 800);
    await waitFor(() => document.querySelectorAll('.rf-select-panel[data-panel="country"] .rf-modal-item').length > 0, 800);
    const gItems = Array.from(document.querySelectorAll('.rf-select-panel[data-panel="genre"] .rf-modal-item'));
    const cItems = Array.from(document.querySelectorAll('.rf-select-panel[data-panel="country"] .rf-modal-item'));
    out.genreDialogOpen = Boolean($('.rf-modal[data-modal="genres"]'));
    out.genreItems = gItems.length; out.countryItems = cItems.length;
    out.genreFirst = ($('.rf-select-panel[data-panel="genre"] .rf-modal-item span')?.textContent || '').trim();
    out.dialogTitle = ($('.rf-modal[data-modal="genres"] .rf-modal-title')?.textContent || '').trim();
    out.separatePanels = document.querySelectorAll('.rf-select-panel').length === 2;
    out.panelHeadings = Array.from(document.querySelectorAll('.rf-select-panel h3')).map((el) => el.textContent.trim()).join(',');
    out.genrePanelOnlyGenres = gItems.every((el) => el.dataset.kind === 'genre');
    out.countryPanelOnlyCountries = cItems.every((el) => el.dataset.kind === 'country');
    $('.rf-modal .rf-modal-close')?.click(); await raf();
    $('.rf-tool[data-fixed-action="countries"]')?.click(); await raf(); await raf();
    out.countryDialogOpen = Boolean($('.rf-modal[data-modal="countries"]'));
    out.countryFocused = Boolean(document.activeElement && document.activeElement.closest('.rf-select-panel[data-panel="country"]'));
    const cNames = cItems.map((el) => (el.querySelector('span')?.textContent || '').trim());
    out.countryFirst = cNames[0] || '';
    out.countryNamesNoThe = cNames.length > 0 && cNames.every((name) => !/^the\s/i.test(name));
    $('.rf-modal .rf-modal-close')?.click(); await raf();
    $('.rf-tool[data-fixed-action="genres"]')?.click(); await raf(); await raf();
  } else if (mode === 'mobile') {
    const menu = $('.rf-menu-btn'); if (menu) menu.click(); await raf(); await raf();
    out.menuOpen = $('#rf-header')?.dataset.menuOpen === 'true' && Boolean($('.rf-nav') && getComputedStyle($('.rf-nav')).display !== 'none');
    if (menu) menu.click(); await raf();
    startTone(); await playing(); await raf();
    const center = $('[data-player="center"]'); if (center) center.click(); await raf(); await raf(); await raf();
    out.audioCenterOpen = Boolean($('.rf-audio-center') && !$('.rf-audio-center').hidden);
    out.acTitle = ($('[data-ac-title]')?.textContent || '').trim(); out.acEqFits = acEqFits();
  } else if (mode === 'car') {
    startTone(); await playing(); await raf();
    const center = $('[data-player="center"]'); if (center) center.click(); await raf(); await raf(); await raf();
    out.audioCenterOpen = Boolean($('.rf-audio-center') && !$('.rf-audio-center').hidden);
    out.acTitle = ($('[data-ac-title]')?.textContent || '').trim(); out.acEqFits = acEqFits();
  } else { out.mounted = Boolean($('[data-chat-input]')); }
  return out;
})
