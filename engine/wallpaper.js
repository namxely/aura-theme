(() => {
  const DB_NAME = 'aura_theme_db';
  const STORE = 'wallpapers';
  const KEY = 'current';
  const VIDEO_RE = /\.(mp4|webm|mov|m4v)$/i;
  let activeUrl = null;
  let rotateMode = 'auto';
  let appliedAngle = 0;
  let mediaState = { port: 0, activeFile: '', files: [] };

  function openDb() {
    return new Promise((resolve, reject) => {
      const req = indexedDB.open(DB_NAME, 1);
      req.onupgradeneeded = () => {
        if (!req.result.objectStoreNames.contains(STORE)) req.result.createObjectStore(STORE);
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  }

  async function dbOp(mode, fn) {
    const db = await openDb();
    return new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, mode);
      const req = fn(tx.objectStore(STORE));
      tx.oncomplete = () => { db.close(); resolve(req?.result ?? null); };
      tx.onerror = () => { db.close(); reject(tx.error); };
    });
  }

  function removeEl(id) {
    const el = document.getElementById(id);
    if (!el) return;
    if (el.tagName === 'VIDEO') { el.pause(); el.removeAttribute('src'); el.load(); }
    el.remove();
  }

  function resolveAngle(natW, natH, mode) {
    if (mode === '0' || mode === '90' || mode === '180' || mode === '270') return Number(mode);
    if (!natW || !natH) return 0;
    const vw = window.innerWidth || 1;
    const vh = window.innerHeight || 1;
    if (vw > vh && natH > natW) return 270;
    if (vh > vw && natW > natH) return 90;
    return 0;
  }

  function applyOrientation() {
    const v = document.getElementById('aura-bg-video');
    const img = document.getElementById('aura-bg-img');
    const el = v || img;
    if (!el) { appliedAngle = 0; return; }
    const w = v ? v.videoWidth : img.naturalWidth;
    const h = v ? v.videoHeight : img.naturalHeight;
    appliedAngle = resolveAngle(w, h, rotateMode);
    el.className = `aura-fit-${appliedAngle}`;
  }

  function mountMediaEl(src, isVideo) {
    const bg = document.getElementById('aura-bg-layer');
    if (!bg) return;
    if (isVideo) {
      removeEl('aura-bg-img');
      let v = document.getElementById('aura-bg-video');
      if (!v) {
        v = document.createElement('video');
        v.id = 'aura-bg-video';
        v.autoplay = true; v.loop = true; v.muted = true; v.playsInline = true;
        v.addEventListener('loadedmetadata', applyOrientation);
        bg.prepend(v);
      }
      if (v.getAttribute('data-src') !== src) { v.setAttribute('data-src', src); v.src = src; }
      applyOrientation();
      if (!document.hidden) v.play().catch(() => {});
    } else {
      removeEl('aura-bg-video');
      let img = document.getElementById('aura-bg-img');
      if (!img) {
        img = document.createElement('img');
        img.id = 'aura-bg-img';
        img.decoding = 'async';
        img.addEventListener('load', applyOrientation);
        bg.prepend(img);
      }
      if (img.getAttribute('data-src') !== src) { img.setAttribute('data-src', src); img.src = src; }
      applyOrientation();
    }
  }

  function applyMediaUrl(url, isVideo) {
    if (!url) { removeEl('aura-bg-video'); removeEl('aura-bg-img'); appliedAngle = 0; return; }
    mountMediaEl(url, isVideo);
  }

  function setBlur(blurPx) {
    const px = Math.max(0, Math.min(24, Number(blurPx) || 0));
    document.documentElement.style.setProperty('--aura-bg-filter', px > 0 ? `blur(${px}px)` : 'none');
  }

  function setRotate(mode) {
    rotateMode = mode || 'auto';
    applyOrientation();
  }

  function syncMedia(port, activeFile, files, blurPx) {
    mediaState = { port, activeFile: activeFile || '', files: Array.isArray(files) ? files : [] };
    setBlur(blurPx);
    if (!port || !activeFile) {
      if (!activeUrl) applyMediaUrl(null, false);
      return;
    }
    if (activeUrl) { URL.revokeObjectURL(activeUrl); activeUrl = null; }
    const item = mediaState.files.find((f) => f.name === activeFile);
    const url = `http://127.0.0.1:${port}/media/${encodeURIComponent(activeFile)}?v=${item?.hash || '1'}`;
    const isVid = item ? item.kind === 'video' : VIDEO_RE.test(activeFile);
    applyMediaUrl(url, isVid);
    window.__AURA_STUDIO__?.refresh?.();
  }

  async function processWallpaper(file, blurPx) {
    setBlur(blurPx);
    const isVid = VIDEO_RE.test(file.name || '') || (file.type || '').startsWith('video/');
    await dbOp('readwrite', (s) => s.put({ blob: file, isVid }, KEY));
    if (activeUrl) URL.revokeObjectURL(activeUrl);
    activeUrl = URL.createObjectURL(file);
    applyMediaUrl(activeUrl, isVid);
    return true;
  }

  async function restoreWallpaper() {
    if (mediaState.port && mediaState.activeFile) return true;
    try {
      const rec = await dbOp('readonly', (s) => s.get(KEY));
      if (!rec?.blob) return false;
      if (activeUrl) URL.revokeObjectURL(activeUrl);
      activeUrl = URL.createObjectURL(rec.blob);
      applyMediaUrl(activeUrl, Boolean(rec.isVid));
      return true;
    } catch { return false; }
  }

  async function clearWallpaper() {
    mediaState.activeFile = '';
    if (activeUrl) { URL.revokeObjectURL(activeUrl); activeUrl = null; }
    await dbOp('readwrite', (s) => s.delete(KEY)).catch(() => {});
    applyMediaUrl(null, false);
  }

  function handleVisibility() {
    const v = document.getElementById('aura-bg-video');
    if (!v) return;
    if (document.hidden) v.pause(); else v.play().catch(() => {});
  }

  function release() {
    removeEl('aura-bg-video');
    removeEl('aura-bg-img');
    if (activeUrl) { URL.revokeObjectURL(activeUrl); activeUrl = null; }
  }

  window.__AURA_WALLPAPER__ = {
    syncMedia, getMediaState: () => ({ ...mediaState }), setBlur, setRotate,
    getAppliedAngle: () => appliedAngle, processWallpaper, restoreWallpaper,
    clearWallpaper, handleVisibility, release,
  };
})();
