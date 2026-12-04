(() => {
  const Q_KEY = 'aura_quota_v2';
  let ac = null, state = { presets: [], getCfg: () => ({}), onApply: () => {} };
  let busy = false, syncTimer = null, pollTimer = null, lastKeyTs = 0, lastSig = '', wasBusy = false;

  function loadQuota() {
    try { localStorage.removeItem('aura_quota_v1'); return JSON.parse(localStorage.getItem(Q_KEY) || 'null') || {}; } catch { return {}; }
  }
  function saveQuota(q) { try { localStorage.setItem(Q_KEY, JSON.stringify(q)); } catch {} }
  function el(tag, attrs, children) {
    const n = document.createElement(tag);
    if (attrs) for (const [k, v] of Object.entries(attrs)) {
      if (k === 'className') n.className = v; else if (k === 'text') n.textContent = v; else n.setAttribute(k, v);
    }
    if (children) children.forEach((c) => c && n.appendChild(c));
    return n;
  }
  function dict() { return window.__AURA_I18N__?.[state.getCfg().lang === 'en' ? 'en' : 'vi'] || window.__AURA_I18N__.vi; }
  function detectActiveModel() {
    const raw = Array.from(document.querySelectorAll('.surface-composer-card button')).map((b) => (b.textContent || '').trim()).find((s) => /gemini|claude|gpt|orchestrator/i.test(s)) || '';
    const name = raw.replace(/^Orchestrator\s+/i, '').trim() || 'Gemini';
    return { name, family: /claude|gpt/i.test(name) ? 'claude' : 'gemini' };
  }
  function parseDurMs(txt) {
    const d = Number(txt.match(/(\d+)\s*days?/i)?.[1] || 0), h = Number(txt.match(/(\d+)\s*hours?/i)?.[1] || 0), m = Number(txt.match(/(\d+)\s*min/i)?.[1] || 0);
    const ms = ((d * 24 + h) * 60 + m) * 60000;
    return ms > 0 ? Date.now() + ms : 0;
  }
  function fmtRem(endTs, fb) {
    if (!endTs) return fb || '';
    const min = Math.max(0, Math.round((endTs - Date.now()) / 60000));
    const d = Math.floor(min / 1440), h = Math.floor((min % 1440) / 60), m = min % 60;
    return d > 0 ? (h > 0 ? `${d}d ${h}h` : `${d}d`) : (h > 0 ? (m > 0 ? `${h}h ${m}m` : `${h}h`) : `${m}m`);
  }
  function parseSection(txt) {
    if (!txt) return null;
    const f = txt.match(/Five Hour Limit Remaining([\s\S]{0,180}?)(\d{1,3})\s*%/i), w = txt.match(/Weekly Limit Remaining([\s\S]{0,180}?)(\d{1,3})\s*%/i);
    if (!f && !w) return null;
    return { p5: f ? Math.min(100, Number(f[2])) : null, t5End: f ? parseDurMs(f[1]) : 0, p1w: w ? Math.min(100, Number(w[2])) : null, t1wEnd: w ? parseDurMs(w[1]) : 0 };
  }

  function parseModelsDialog() {
    const dlg = Array.from(document.querySelectorAll('[role="dialog"]'))
      .filter((d) => d.id !== 'aura-modal' && d.id !== 'aura-hud-card')
      .find((d) => /Weekly Limit Remaining|Five Hour Limit Remaining/i.test(d.innerText || ''));
    if (!dlg) return null;
    const full = (dlg.innerText || '').replace(/\s+/g, ' ');
    const g = full.search(/Gemini Models/i), c = full.search(/Claude and GPT models/i);
    const gemini = parseSection(g >= 0 ? full.slice(g, c > g ? c : full.length) : full);
    const claude = parseSection(c >= 0 ? full.slice(c) : '');
    return (gemini || claude) ? { gemini, claude, ts: Date.now() } : null;
  }

  function updatePill() {
    let pill = document.getElementById('aura-hud-pill');
    if (!pill) {
      pill = el('button', { id: 'aura-hud-pill', type: 'button' });
      pill.addEventListener('click', toggleCard, { signal: ac.signal });
      document.body.appendChild(pill);
    }
    const q = loadQuota(), m = detectActiveModel(), cur = q[m.family] || q.gemini || q.claude;
    const fam = m.family === 'claude' ? 'Claude/GPT' : 'Gemini';
    if (cur && (typeof cur.p5 === 'number' || typeof cur.p1w === 'number')) {
      const p5 = typeof cur.p5 === 'number' ? `5H ${cur.p5}%` : '';
      const p1 = typeof cur.p1w === 'number' ? ` · 1W ${cur.p1w}%` : '';
      const tm = fmtRem(cur.t1wEnd || cur.t5End, cur.t1w || cur.t5);
      pill.textContent = `✦ ${fam} · ${p5}${p1}${tm ? ` | ${tm}` : ''}`;
    } else {
      pill.textContent = `✦ ${m.name} · ↻`;
    }
  }

  function makeBarRow(label, pct, rem) {
    const val = typeof pct === 'number' ? Math.max(0, Math.min(100, pct)) : 0;
    const fill = el('div', { className: 'aura-bar-fill' });
    fill.style.width = `${val}%`;
    return el('div', { className: 'aura-hud-box' }, [
      el('div', { className: 'aura-hud-row' }, [
        el('span', { className: 'aura-hud-lbl', text: `✦ ${label}` }),
        el('span', { className: 'aura-hud-meta', text: `${rem ? `↻ ${rem}  ` : ''}${typeof pct === 'number' ? `${val}%` : '--%'}` }),
      ]),
      el('div', { className: 'aura-bar' }, [fill]),
    ]);
  }

  function renderCard() {
    const card = document.getElementById('aura-hud-card');
    if (!card) return;
    card.textContent = '';
    const t = dict(), q = loadQuota(), m = detectActiveModel(), cfg = state.getCfg();
    const cur = q[m.family] || q.gemini || q.claude || {};
    const other = m.family === 'gemini' ? q.claude : q.gemini;
    const otherName = m.family === 'gemini' ? 'Claude / GPT' : 'Gemini';
    const preset = state.presets.find((p) => p.id === cfg.themeId) || state.presets[0];

    const nextBtn = el('button', { type: 'button', className: 'aura-btn aura-hud-sync', text: `⏭ ${t.next}` });
    nextBtn.addEventListener('click', cycleMediaOrTheme, { signal: ac.signal });
    const modBtn = el('button', { type: 'button', className: 'aura-btn', text: t.modelsBtn });
    modBtn.addEventListener('click', openNativeModels, { signal: ac.signal });
    const refBtn = el('button', { type: 'button', className: 'aura-btn', text: busy ? '…' : '↻' });
    refBtn.addEventListener('click', () => runSync(true), { signal: ac.signal });
    card.append(
      el('div', { className: 'aura-hud-head' }, [el('div', { className: 'aura-hud-title', text: `✦ ${t.hudTitle}` }), el('span', { className: 'aura-hud-age', text: q.ts ? t.autoLive : t.noSync })]),
      el('div', { className: 'aura-hud-sub', text: `${t.modelLbl}: ${m.name}` }),
      el('div', { className: 'aura-hud-sub', text: `${t.themeLbl}: ${preset?.name || cfg.themeId}${cfg.mediaFile ? ` · ${cfg.mediaFile}` : ''}` }),
      makeBarRow(t.limit5h, cur.p5, fmtRem(cur.t5End, cur.t5)), makeBarRow(t.limit1w, cur.p1w, fmtRem(cur.t1wEnd, cur.t1w)),
      other ? el('div', { className: 'aura-hud-sub', text: `${t.otherQuota} (${otherName}): 5H ${other.p5 ?? '--'}% · 1W ${other.p1w ?? '--'}%` }) : null,
      el('div', { className: 'aura-hud-foot' }, [nextBtn, modBtn, refBtn])
    );
  }

  function toggleCard() {
    const old = document.getElementById('aura-hud-card');
    if (old) { old.remove(); return; }
    document.body.appendChild(el('div', { id: 'aura-hud-card', role: 'dialog' }));
    renderCard();
  }

  function cycleMediaOrTheme() {
    const cfg = state.getCfg(), ms = window.__AURA_WALLPAPER__?.getMediaState?.();
    if (ms?.files?.length) {
      const idx = ms.files.findIndex((f) => f.name === (cfg.mediaFile || ms.activeFile));
      const next = ms.files[(idx + 1) % ms.files.length];
      state.onApply({ ...cfg, mediaFile: next.name });
      window.__AURA_WALLPAPER__?.syncMedia(ms.port, next.name, ms.files, cfg.blur);
    } else if (state.presets.length > 1) {
      const idx = state.presets.findIndex((p) => p.id === cfg.themeId);
      state.onApply({ ...cfg, themeId: state.presets[(idx + 1) % state.presets.length].id });
    }
    renderCard();
  }

  function findBtn(re) {
    return Array.from(document.querySelectorAll('button, a, [role="tab"], [role="menuitem"]')).find((b) => re.test((b.textContent || '').trim()));
  }
  function openNativeModels() { findBtn(/^settings$/i)?.click(); setTimeout(() => findBtn(/\bmodels?\b/i)?.click(), 180); }
  function hasOpenNativeDialog() {
    return Array.from(document.querySelectorAll('[role="dialog"], [role="menu"]')).some((d) => d.id !== 'aura-modal' && d.id !== 'aura-hud-card');
  }

  function runSync(silent) {
    if (busy) return;
    const immediate = parseModelsDialog();
    if (immediate) { saveQuota(immediate); updatePill(); renderCard(); return; }
    if (silent && (document.hidden || Date.now() - lastKeyTs < 6000 || hasOpenNativeDialog())) return;
    busy = true;
    const prevFocus = document.activeElement;
    if (silent) document.documentElement.setAttribute('data-aura-silent', '1');
    openNativeModels();
    let tries = 0;
    syncTimer = setInterval(() => {
      tries += 1;
      const parsed = parseModelsDialog();
      if (parsed || tries >= 12) {
        clearInterval(syncTimer); syncTimer = null;
        if (parsed) saveQuota(parsed);
        document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
        document.documentElement.removeAttribute('data-aura-silent');
        if (prevFocus && typeof prevFocus.focus === 'function') prevFocus.focus({ preventScroll: true });
        busy = false; updatePill(); renderCard();
      }
    }, 120);
  }

  function init(presets, getCfg, onApply) {
    destroy();
    ac = new AbortController();
    state = { presets, getCfg, onApply };
    updatePill();
    document.addEventListener('keydown', () => { lastKeyTs = Date.now(); }, { signal: ac.signal });
    document.addEventListener('click', (e) => {
      const card = document.getElementById('aura-hud-card'), pill = document.getElementById('aura-hud-pill');
      if (card && !card.contains(e.target) && e.target !== pill) card.remove();
    }, { signal: ac.signal });
    setTimeout(() => { const q = loadQuota(); if (!q.ts || Date.now() - q.ts > 120000) runSync(true); }, 2500);
    pollTimer = setInterval(() => {
      if (document.hidden) return;
      const passive = parseModelsDialog();
      if (passive) saveQuota(passive);
      const q = loadQuota(), m = detectActiveModel();
      const sig = `${m.name}:${q.ts || 0}:${Math.floor(Date.now() / 30000)}`;
      if (sig !== lastSig) { lastSig = sig; updatePill(); renderCard(); }
      const streaming = Boolean(document.querySelector('.surface-composer-card [aria-label*="Stop" i]'));
      if (wasBusy && !streaming && (!q.ts || Date.now() - q.ts > 60000)) setTimeout(() => runSync(true), 2500);
      wasBusy = streaming;
      if (q.ts && Date.now() - q.ts > 180000) runSync(true);
    }, 2000);
  }
  function refresh() { if (ac) { updatePill(); renderCard(); } }
  function destroy() {
    clearInterval(syncTimer); clearInterval(pollTimer);
    document.documentElement.removeAttribute('data-aura-silent');
    if (ac) { ac.abort(); ac = null; }
    document.getElementById('aura-hud-pill')?.remove();
    document.getElementById('aura-hud-card')?.remove();
  }
  window.__AURA_HUD__ = { init, refresh, destroy, detectActiveModel, parseModelsDialog };
})();
