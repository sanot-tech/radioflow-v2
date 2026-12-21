(async () => {
  const raf = () => new Promise((r) => requestAnimationFrame(r));
  const waitFor = async (pred, frames = 600) => { for (let i = 0; i < frames; i += 1) { if (pred()) return true; await raf(); } return Boolean(pred()); };
  const q = (s, root = document) => root.querySelector(s);
  const qa = (s, root = document) => Array.from(root.querySelectorAll(s));
  const vis = (el) => { if (!el) return false; const r = el.getBoundingClientRect(); const cs = getComputedStyle(el); return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none'; };
  const checks = []; const add = (name, pass, detail = '') => checks.push({ name, pass: Boolean(pass), detail: String(detail).slice(0, 160) });
  const clean = (v) => String(v || '').trim();
  await waitFor(() => Boolean(window.__radioflow) && (q('#rf-grid .rf-tile') || q('.rf-empty')));
  const visibleImgs = qa('#rf-grid .rf-tile img').filter((img) => { const r = img.getBoundingClientRect(); return r.top < window.innerHeight && r.bottom > 0; });
  await waitFor(() => visibleImgs.every((img) => img.complete), 300);
  await raf(); await raf();
  add('lang', /^[a-z]{2}/i.test(document.documentElement.lang || ''));
  add('title', clean(document.title).length > 3);
  add('main landmark', Boolean(q('main#main')));
  add('single h1 or page heading', qa('h1').length === 1 || Boolean(q('#rf-page-title')), qa('h1').length);
  add('skip link', Boolean(q('.rf-skip')) && clean(q('.rf-skip').getAttribute('href')).startsWith('#'));
  add('header visible', vis(q('#rf-header')));
  add('logo RadioFlow', clean(q('.rf-logo-text')?.textContent) === 'RadioFlow');
  add('logo made by Sanot', clean(q('.rf-logo-made strong')?.textContent) === 'Sanot');
  add('toolbar visible', vis(q('#rf-fixed-controls')));
  add('toolbar has 7 tools', qa('#rf-fixed-controls .rf-tool').length === 7, qa('#rf-fixed-controls .rf-tool').length);
  add('player bar visible', vis(q('#rf-player-ui')));
  add('scroll buttons visible', qa('#rf-scroll-buttons .rf-scroll-btn').length === 2 && qa('#rf-scroll-buttons .rf-scroll-btn').every(vis));
  add('home root exists', Boolean(q('#rf-home-root')));
  add('page title All Stations', clean(q('#rf-page-title')?.textContent) === 'All Stations', clean(q('#rf-page-title')?.textContent));
  add('now playing hidden before play', Boolean(q('#rf-now-playing')) && q('#rf-now-playing').hidden === true);
  const tiles = qa('#rf-grid .rf-tile');
  add('station tiles present', tiles.length > 0, tiles.length);
  const overflow = document.documentElement.scrollWidth - window.innerWidth;
  add('no horizontal overflow', overflow <= 2, `${overflow}px`);
  const bodySelect = getComputedStyle(document.body).userSelect || getComputedStyle(document.body).webkitUserSelect;
  add('global text selection disabled', bodySelect === 'none', bodySelect);
  const anyInput = q('input, textarea');
  const inputSelect = anyInput ? (getComputedStyle(anyInput).userSelect || getComputedStyle(anyInput).webkitUserSelect) : '';
  add('input selection enabled', inputSelect === 'text' || inputSelect === 'auto', inputSelect);
  add('no external stylesheets', !qa('link[rel="stylesheet"]').some((l) => { try { return new URL(l.href).origin !== location.origin; } catch { return false; } }));
  add('no external scripts', !qa('script[src]').some((s) => { try { return new URL(s.src).origin !== location.origin; } catch { return false; } }));
  add('no external font links', !qa('link[href]').some((l) => /fonts\.googleapis|fonts\.gstatic/i.test(l.href)));
  add('station images loaded', visibleImgs.some((img) => img.complete && img.naturalWidth > 0), `${visibleImgs.filter((i) => i.naturalWidth > 0).length}/${visibleImgs.length}`);
  const canvas = q('#rf-visualizer canvas');
  add('visualizer canvas exists', Boolean(canvas));
  add('canvas sized', Boolean(canvas) && canvas.width > 100 && canvas.height > 50, canvas ? `${canvas.width}x${canvas.height}` : 'none');
  add('audio center hidden before open', Boolean(q('#rf-audio-center .rf-audio-center')) && q('#rf-audio-center .rf-audio-center').hidden === true);
  add('mini visualizer hidden at top', Boolean(q('#rf-viz-mini')) && q('#rf-viz-mini').dataset.show !== 'true');
  add('debug state exposed', Boolean(window.__radioflow) && typeof window.__radioflow.getState === 'function');
  add('state persisted key', Boolean(localStorage.getItem('radioflow.v2.state')));
  const st = window.__radioflow ? window.__radioflow.getState() : null;
  add('state version 2', Boolean(st && st.version === 2));
  add('dark background', (() => { const m = getComputedStyle(document.body).backgroundColor.match(/\d+/g) || []; return Number(m[0] || 0) + Number(m[1] || 0) + Number(m[2] || 0) < 120; })(), getComputedStyle(document.body).backgroundColor);
  add('player is fixed', q('#rf-player-ui') ? getComputedStyle(q('#rf-player-ui')).position === 'fixed' : false);
  add('header is sticky', q('#rf-header') ? getComputedStyle(q('#rf-header')).position === 'sticky' : false);
  add('logo is link home', Boolean(q('a.rf-logo')) && q('a.rf-logo').getAttribute('data-link') === '/');
  add('tiles count >= 1', tiles.length >= 1, tiles.length);
  add('first page has 24+ tiles', tiles.length >= 24, tiles.length);
  const interactive = qa('button, a[href], input, select, textarea').filter(vis);
  let unnamed = 0;
  for (const el of interactive) { const name = el.getAttribute('aria-label') || el.getAttribute('title') || clean(el.textContent) || el.getAttribute('placeholder') || ''; if (!name) unnamed += 1; }
  add('visible controls named', unnamed === 0, `${unnamed} unnamed / ${interactive.length}`);
  let small = 0; const primary = interactive.filter((e) => e.matches('.rf-btn,.rf-tool,.rf-pbtn,.rf-fav,.rf-nav-link,.rf-scroll-btn,.rf-icon-btn'));
  for (const el of primary) { const r = el.getBoundingClientRect(); if (r.height < 32 || r.width < 22) small += 1; }
  add('primary targets sized', small === 0, `${small} small / ${primary.length}`);
  for (const t of tiles) {
    const name = clean(q('.rf-tile-name', t)?.textContent);
    add(`tile name: ${name || '?'}`, Boolean(name), name);
    add(`tile play: ${name || '?'}`, Boolean(q('.rf-tile-play', t)));
    add(`tile favorite: ${name || '?'}`, Boolean(q('.rf-fav', t)));
    add(`tile badges: ${name || '?'}`, qa('.rf-badge', t).length >= 2, qa('.rf-badge', t).length);
    const r = t.getBoundingClientRect(); add(`tile box: ${name || '?'}`, r.width > 100 && r.height > 60, `${Math.round(r.width)}x${Math.round(r.height)}`);
  }
  const lum = (c) => { const f = (v) => { const x = v / 255; return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4); }; return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]); };
  const contrast = (a, b) => { const la = lum(a); const lb = lum(b); const hi = Math.max(la, lb); const lo = Math.min(la, lb); return (hi + 0.05) / (lo + 0.05); };
  const bg = [4, 6, 11];
  for (const sel of ['.rf-section-title', '.rf-tile-name', '.rf-tile-sub', '.rf-player-title', '.rf-player-sub', '.rf-tool']) {
    const el = q(sel); if (!el || !vis(el)) continue; const parts = (getComputedStyle(el).color.match(/[\d.]+/g) || []).map(Number); if (parts.length > 3 && parts[3] === 0) continue; const col = parts.slice(0, 3);
    add(`contrast ${sel}`, contrast(col, bg) >= 4.5, contrast(col, bg).toFixed(2));
  }
  const errors = Array.isArray(window.__rfErrors) ? window.__rfErrors : [];
  add('no runtime errors', errors.length === 0, errors.slice(0, 3).join(' | '));
  return { checks, metrics: { tiles: tiles.length, interactive: interactive.length, scrollWidth: document.documentElement.scrollWidth, innerWidth: window.innerWidth, bg: getComputedStyle(document.body).backgroundColor, errors, images: visibleImgs.length, audio: window.__radioflow ? window.__radioflow.audioDebug() : null, state: st ? { route: st.route, volume: st.volume, favorites: st.favorites.length, recent: st.recent.length, eqPreset: st.eq.preset } : null } };
})()
