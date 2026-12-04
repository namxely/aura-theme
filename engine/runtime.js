(() => {
  const VERSION = '1.0.0';
  const CFG_KEY = 'aura_theme_cfg_v1';
  const PRESETS = window.__AURA_PRESETS__ || [];
  const CSS_TEXT = window.__AURA_CSS__ || '';
  const DEFAULTS = {
    themeId: PRESETS[0]?.id || 'obsidian-glass',
    dim: 35,
    accent: 100,
    blur: 0,
    rotateMin: 0,
    compact: false,
    textBold: 65,
    lang: 'vi',
    mediaFile: '',
    rotateMedia: 'auto',
  };

  if (window.__AURA_ENGINE__?.destroy) {
    try { window.__AURA_ENGINE__.destroy(); } catch {}
  }

  let cfg = loadConfig();
  let saveTimer = null;
  let rotateTimer = null;
  const visAc = new AbortController();

  function loadConfig() {
    try {
      const raw = localStorage.getItem(CFG_KEY);
      return raw ? { ...DEFAULTS, ...JSON.parse(raw) } : { ...DEFAULTS };
    } catch {
      return { ...DEFAULTS };
    }
  }

  function persistConfig(next) {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      try { localStorage.setItem(CFG_KEY, JSON.stringify(next)); } catch {}
    }, 200);
  }

  function ensureDom() {
    let style = document.getElementById('aura-theme-style');
    if (!style) {
      style = document.createElement('style');
      style.id = 'aura-theme-style';
      document.head.appendChild(style);
    }
    style.textContent = CSS_TEXT;

    if (!document.getElementById('aura-bg-layer')) {
      const bg = document.createElement('div');
      bg.id = 'aura-bg-layer';
      document.body.prepend(bg);
    }
  }

  function scheduleRotation() {
    clearInterval(rotateTimer);
    rotateTimer = null;
    if (!cfg.rotateMin || cfg.rotateMin <= 0 || document.hidden || PRESETS.length < 2) return;
    rotateTimer = setInterval(() => {
      if (document.hidden) return;
      const idx = PRESETS.findIndex((p) => p.id === cfg.themeId);
      const next = PRESETS[(idx + 1) % PRESETS.length];
      applyConfig({ ...cfg, themeId: next.id });
    }, cfg.rotateMin * 60_000);
  }

  function applyConfig(nextCfg, opts = {}) {
    cfg = { ...DEFAULTS, ...(nextCfg || {}) };
    const preset = PRESETS.find((p) => p.id === cfg.themeId) || PRESETS[0];
    if (!preset) return;

    const root = document.documentElement;
    for (const [k, v] of Object.entries(preset.vars || {})) {
      root.style.setProperty(k, v);
    }
    root.style.setProperty('--aura-dim', String(Math.max(0, Math.min(90, Number(cfg.dim) || 0)) / 100));
    root.style.setProperty('--aura-accent-mix', `${Math.max(40, Math.min(100, Number(cfg.accent) || 100))}%`);
    const bold = Math.max(0, Math.min(100, Number(cfg.textBold ?? 65)));
    const isLight = (preset.mode || 'dark') === 'light';
    root.style.setProperty('--aura-fw', String(Math.round(400 + (bold / 100) * 200)));
    root.style.setProperty('--aura-tshadow', bold > 0 && !isLight ? `0 1px 2px rgba(0,0,0,${(bold / 100 * 0.9).toFixed(2)})` : 'none');
    root.style.setProperty('--aura-muted-bright', isLight ? '#1e293b' : '#e2e8f0');
    root.setAttribute('data-aura-bold', bold > 0 ? '1' : '0');
    root.setAttribute('data-aura-theme', preset.id);
    root.setAttribute('data-aura-mode', preset.mode || 'dark');
    root.setAttribute('data-aura-compact', cfg.compact ? '1' : '0');
    window.__AURA_WALLPAPER__?.setBlur(cfg.blur);
    window.__AURA_WALLPAPER__?.setRotate(cfg.rotateMedia);
    window.__AURA_HUD__?.refresh?.();
    window.__AURA_DRAWER__?.refresh?.();

    if (!opts.skipSave) persistConfig(cfg);
    scheduleRotation();
  }

  function getStatus() {
    const style = document.getElementById('aura-theme-style');
    const txt = style?.textContent || '';
    const v = document.getElementById('aura-bg-video');
    return {
      active: Boolean(style && document.getElementById('aura-bg-layer')),
      version: VERSION,
      themeId: cfg.themeId,
      lang: cfg.lang,
      mediaFile: cfg.mediaFile,
      rotateMedia: cfg.rotateMedia,
      appliedAngle: window.__AURA_WALLPAPER__?.getAppliedAngle?.() ?? 0,
      videoReady: v ? v.readyState : -1,
      mode: document.documentElement.getAttribute('data-aura-mode') || 'dark',
      hasLiveBlur: txt.includes('backdrop-filter'),
      hasCssHas: txt.includes(':has('),
      styleBytes: txt.length,
      presetCount: PRESETS.length,
      sidebarHidden: Boolean(window.__AURA_DRAWER__?.getState?.().sidebarHidden),
      curtainDown: Boolean(window.__AURA_DRAWER__?.getState?.().curtainDown),
    };
  }

  function destroy() {
    clearTimeout(saveTimer);
    clearInterval(rotateTimer);
    visAc.abort();
    window.__AURA_STUDIO__?.destroy();
    window.__AURA_HUD__?.destroy();
    window.__AURA_DRAWER__?.destroy?.();
    window.__AURA_WALLPAPER__?.release();
    document.getElementById('aura-theme-style')?.remove();
    document.getElementById('aura-bg-layer')?.remove();
    const root = document.documentElement;
    root.removeAttribute('data-aura-bold');
    root.removeAttribute('data-aura-theme');
    root.removeAttribute('data-aura-mode');
    root.removeAttribute('data-aura-compact');
    delete window.__AURA_ENGINE__;
  }

  ensureDom();
  applyConfig(cfg, { skipSave: true });
  window.__AURA_WALLPAPER__?.restoreWallpaper();
  const openStudio = window.__AURA_STUDIO__
    ? window.__AURA_STUDIO__.init(PRESETS, () => cfg, (next) => applyConfig(next))
    : () => {};
  window.__AURA_HUD__?.init(PRESETS, () => cfg, (next) => applyConfig(next));
  window.__AURA_DRAWER__?.init?.(() => cfg);

  document.addEventListener('visibilitychange', () => {
    scheduleRotation();
    window.__AURA_WALLPAPER__?.handleVisibility();
  }, { signal: visAc.signal });
  window.addEventListener('resize', () => window.__AURA_WALLPAPER__?.setRotate(cfg.rotateMedia), { signal: visAc.signal });

  window.__AURA_ENGINE__ = {
    version: VERSION,
    applyConfig,
    getConfig: () => ({ ...cfg }),
    getStatus,
    openStudio,
    destroy,
  };
})();
