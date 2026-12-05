(() => {
  const DB = 'aura_theme_db', ST = 'wallpapers', K = 'current', RK = 'aura_media_rot_v1', VR = /\.(mp4|webm|mov|m4v)$/i;
  const $ = (id) => document.getElementById(id), doc = document, root = doc.documentElement;
  let blobUrl = null, angle = 0, tries = 0, ac = null, tR = null, t1 = null, t2 = null, ms = { port: 0, activeFile: '', files: [] };
  let rm = (() => { try { return JSON.parse(localStorage.getItem(RK) || '{}') || {}; } catch { return {}; } })();
  const key = () => ms.activeFile || (blobUrl ? '__upload__' : '');
  const getFileRotate = (n) => rm[n || key()] || 'auto';
  function setFileRotate(m, n) {
    const k = n || key();
    if (k) { if (!m || m === 'auto') delete rm[k]; else rm[k] = String(m); try { localStorage.setItem(RK, JSON.stringify(rm)); } catch {} }
    applyOrientation();
  }
  const dbOp = (mode, fn) => new Promise((res, rej) => {
    const o = indexedDB.open(DB, 1);
    o.onupgradeneeded = () => { if (!o.result.objectStoreNames.contains(ST)) o.result.createObjectStore(ST); };
    o.onerror = () => rej(o.error);
    o.onsuccess = () => {
      const db = o.result, tx = db.transaction(ST, mode), r = fn(tx.objectStore(ST));
      tx.oncomplete = () => { db.close(); res(r?.result ?? null); };
      tx.onerror = () => { db.close(); rej(tx.error); };
    };
  });
  const clrT = () => { clearTimeout(tR); clearTimeout(t1); clearTimeout(t2); tR = t1 = t2 = null; };
  function rmEl(id) {
    const el = $(id); if (!el) return;
    if (el.tagName === 'VIDEO') { clrT(); el.pause(); el.removeAttribute('src'); el.load(); }
    el.remove();
  }
  function resolveAngle(w, h, m) {
    if (m === '0' || m === '90' || m === '180' || m === '270') return +m;
    if (!w || !h) return 0;
    const vw = innerWidth || 1, vh = innerHeight || 1;
    return vw > vh && h > w ? 270 : (vh > vw && w > h ? 90 : 0);
  }
  function applyOrientation() {
    const v = $('aura-bg-video'), im = $('aura-bg-img'), el = v || im;
    if (!el) { angle = 0; return; }
    angle = resolveAngle(v ? v.videoWidth : im.naturalWidth, v ? v.videoHeight : im.naturalHeight, getFileRotate());
    el.className = `aura-fit-${angle}`;
  }
  function ensurePlay(force) {
    const v = $('aura-bg-video'); if (!v || doc.hidden) return;
    v.muted = true; if (v.ended) v.currentTime = 0;
    if (force || v.paused) v.play()?.catch(() => {});
  }
  function armWake() {
    if (ac) return;
    ac = new AbortController();
    const w = () => ensurePlay(false);
    ['focus', 'pointerdown', 'keydown'].forEach((e, i) => addEventListener(e, w, { passive: i > 0, signal: ac.signal }));
  }
  function recover(v) {
    if (tries >= 4 || doc.hidden) return;
    clearTimeout(tR);
    tR = setTimeout(() => {
      if ($('aura-bg-video') !== v || doc.hidden || (!v.error && v.readyState >= 2)) return;
      tries += 1; const s = v.getAttribute('data-src'); if (s) { v.src = s; v.load(); } ensurePlay(true);
    }, 1200);
  }
  function mount(src, isVid) {
    const bg = $('aura-bg-layer'); if (!bg) return;
    if (isVid) {
      rmEl('aura-bg-img'); armWake();
      let v = $('aura-bg-video');
      if (!v) {
        v = doc.createElement('video'); v.id = 'aura-bg-video';
        v.autoplay = v.loop = v.muted = v.defaultMuted = v.playsInline = true; v.preload = 'auto';
        ['autoplay', 'loop', 'muted', 'playsinline'].forEach((a) => v.setAttribute(a, ''));
        const onRdy = () => { applyOrientation(); ensurePlay(true); };
        [['loadedmetadata', onRdy], ['loadeddata', onRdy], ['canplay', () => ensurePlay(true)],
          ['playing', () => { tries = 0; }], ['ended', () => { v.currentTime = 0; ensurePlay(true); }],
          ['stalled', () => recover(v)], ['error', () => recover(v)]].forEach(([e, f]) => v.addEventListener(e, f));
        bg.prepend(v);
      }
      if (v.getAttribute('data-src') !== src) { tries = 0; clrT(); v.setAttribute('data-src', src); v.src = src; }
      applyOrientation(); ensurePlay(true); clrT();
      t1 = setTimeout(() => ensurePlay(false), 600);
      t2 = setTimeout(() => { const c = $('aura-bg-video'); if (!c || doc.hidden) return; if (c.readyState < 2) { const s = c.getAttribute('data-src'); if (s) { c.src = s; c.load(); } } ensurePlay(true); }, 2200);
    } else {
      rmEl('aura-bg-video');
      let im = $('aura-bg-img');
      if (!im) { im = doc.createElement('img'); im.id = 'aura-bg-img'; im.decoding = 'async'; im.addEventListener('load', applyOrientation); bg.prepend(im); }
      if (im.getAttribute('data-src') !== src) { im.setAttribute('data-src', src); im.src = src; }
      if (im.complete && im.naturalWidth) applyOrientation(); else im.decode?.().then(applyOrientation).catch(() => {});
    }
  }
  const applyUrl = (u, isV) => { if (!u) { rmEl('aura-bg-video'); rmEl('aura-bg-img'); angle = 0; } else mount(u, isV); };
  const setBlur = (px) => root.style.setProperty('--aura-bg-filter', (px = Math.max(0, Math.min(24, +px || 0))) > 0 ? `blur(${px}px)` : 'none');
  function syncMedia(port, file, files, blurPx) {
    ms = { port, activeFile: file || '', files: Array.isArray(files) ? files : [] };
    setBlur(blurPx);
    if (!port || !file) { if (!blobUrl) applyUrl(null, false); return; }
    if (blobUrl) { URL.revokeObjectURL(blobUrl); blobUrl = null; }
    const it = ms.files.find((f) => f.name === file);
    applyUrl(`http://127.0.0.1:${port}/media/${encodeURIComponent(file)}?v=${it?.hash || '1'}`, it ? it.kind === 'video' : VR.test(file));
    window.__AURA_STUDIO__?.refresh?.();
  }
  async function processWallpaper(file, blurPx) {
    setBlur(blurPx);
    const isV = VR.test(file.name || '') || (file.type || '').startsWith('video/');
    await dbOp('readwrite', (s) => s.put({ blob: file, isVid: isV }, K));
    if (blobUrl) URL.revokeObjectURL(blobUrl);
    applyUrl(blobUrl = URL.createObjectURL(file), isV);
    return true;
  }
  async function restoreWallpaper() {
    if (ms.port && ms.activeFile) return true;
    try {
      const r = await dbOp('readonly', (s) => s.get(K)); if (!r?.blob) return false;
      if (blobUrl) URL.revokeObjectURL(blobUrl);
      applyUrl(blobUrl = URL.createObjectURL(r.blob), Boolean(r.isVid));
      return true;
    } catch { return false; }
  }
  async function clearWallpaper() {
    ms.activeFile = ''; if (blobUrl) { URL.revokeObjectURL(blobUrl); blobUrl = null; }
    await dbOp('readwrite', (s) => s.delete(K)).catch(() => {});
    applyUrl(null, false);
  }
  function handleVisibility() { const v = $('aura-bg-video'); if (v) { if (doc.hidden) v.pause(); else ensurePlay(true); } }
  function release() {
    clrT(); ac?.abort(); ac = null; rmEl('aura-bg-video'); rmEl('aura-bg-img');
    if (blobUrl) { URL.revokeObjectURL(blobUrl); blobUrl = null; }
  }
  window.__AURA_WALLPAPER__ = {
    syncMedia, getMediaState: () => ({ ...ms }), setBlur, setRotate: () => applyOrientation(),
    getFileRotate, setFileRotate, applyOrientation, ensurePlay, getAppliedAngle: () => angle,
    processWallpaper, restoreWallpaper, clearWallpaper, handleVisibility, release,
  };
})();
