(() => {
  const SIDE_KEY = 'aura_sidebar_hidden_v1';
  const LEFT_BAR = '.agy-inset-shell > .absolute.left-0.top-0.z-50';
  const TITLEBAR = '[class*="@container/titlebar"]';
  let getCfg = () => ({ lang: 'vi' }), sideHide = false, curtain = false, ac = null, raf = 0, tSettle = null, tInit = null;

  const tr = () => (window.__AURA_I18N__ || {})[getCfg().lang || 'vi'] || (window.__AURA_I18N__ || {}).vi || {};
  const chevSide = () => '<svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10.5 3.5 6 8l4.5 4.5"/><path d="M6.5 3.5 2 8l4.5 4.5"/></svg>';
  const chevDown = () => '<svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3.5 6 4.5 4.5L12.5 6"/></svg>';

  function syncAttrs() {
    const r = document.documentElement, t = tr();
    r.setAttribute('data-aura-hide-sidebar', sideHide ? '1' : '0');
    r.setAttribute('data-aura-curtain', curtain ? '1' : '0');
    const s = document.getElementById('aura-btn-sidebar');
    if (s) {
      s.setAttribute('aria-pressed', String(sideHide));
      s.title = sideHide ? (t.expandSidebar || 'Expand sidebar (Alt+S)') : (t.collapseSidebar || 'Collapse sidebar (Alt+S)');
    }
    const c = document.getElementById('aura-btn-curtain');
    if (c) {
      c.setAttribute('aria-pressed', String(curtain));
      c.title = curtain ? (t.slideUpUi || 'Slide workspace up (Alt+Z)') : (t.slideDownUi || 'Slide workspace down (Alt+Z)');
    }
  }

  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, Math.round(v)));
  function place() {
    raf = 0;
    const s = document.getElementById('aura-btn-sidebar'), lb = document.querySelector(LEFT_BAR);
    if (s && lb) {
      const r = lb.getBoundingClientRect();
      if (r.width > 20 && r.top >= 16 && r.top <= 70) {
        s.style.left = `${clamp(r.right + 4, 140, 260)}px`;
        s.style.top = `${clamp(r.top + (r.height - 28) / 2, 32, 48)}px`;
      }
    }
    const c = document.getElementById('aura-btn-curtain'), tb = document.querySelector(TITLEBAR) || document.querySelector('.agy-sheet');
    if (c && tb) {
      const r = tb.getBoundingClientRect();
      if (r.width > 80 && r.top >= 20 && r.top <= 60) {
        const left = r.left + (sideHide && (parseFloat(getComputedStyle(tb).paddingLeft) || 0) < 100 ? 190 : 0);
        c.style.left = `${clamp((left + r.right) / 2, 240, innerWidth - 140)}px`;
        c.style.top = `${clamp(r.top + (Math.min(r.height, 44) - 22) / 2, 34, 46)}px`;
      } else c.style.top = '39px';
    }
  }

  function sched(settle) {
    if (!raf) raf = requestAnimationFrame(place);
    if (settle) { clearTimeout(tSettle); tSettle = setTimeout(place, 310); }
  }

  function toggleSidebar(force) {
    sideHide = typeof force === 'boolean' ? force : !sideHide;
    try { localStorage.setItem(SIDE_KEY, sideHide ? '1' : '0'); } catch {}
    syncAttrs(); sched(true);
  }

  function toggleCurtain(force) {
    curtain = typeof force === 'boolean' ? force : !curtain;
    syncAttrs(); sched(false);
  }

  function mkBtn(id, left, top, html, fn) {
    if (document.getElementById(id)) return;
    const b = document.createElement('button');
    b.id = id; b.type = 'button'; b.style.left = left; b.style.top = top; b.innerHTML = html; b.onclick = fn;
    document.body.appendChild(b);
  }

  function init(cfgGetter) {
    destroy();
    getCfg = typeof cfgGetter === 'function' ? cfgGetter : () => ({ lang: 'vi' });
    try { sideHide = localStorage.getItem(SIDE_KEY) === '1'; } catch { sideHide = false; }
    curtain = false; ac = new AbortController();
    mkBtn('aura-btn-sidebar', '178px', '36px', chevSide(), () => toggleSidebar());
    mkBtn('aura-btn-curtain', '58%', '39px', `<span class="aura-grip"></span>${chevDown()}`, () => toggleCurtain());
    syncAttrs(); sched(false);
    window.addEventListener('resize', () => sched(false), { signal: ac.signal });
    window.addEventListener('keydown', (e) => {
      if (e.ctrlKey || e.metaKey) return;
      if (e.altKey && e.code === 'KeyS') { e.preventDefault(); toggleSidebar(); }
      else if (e.altKey && e.code === 'KeyZ') { e.preventDefault(); toggleCurtain(); }
      else if (e.key === 'Escape' && curtain && !document.getElementById('aura-modal-backdrop')) toggleCurtain(false);
    }, { signal: ac.signal });
    tInit = setTimeout(() => sched(false), 500);
  }

  function destroy() {
    ac?.abort(); ac = null;
    if (raf) { cancelAnimationFrame(raf); raf = 0; }
    clearTimeout(tSettle); clearTimeout(tInit);
    document.getElementById('aura-btn-sidebar')?.remove();
    document.getElementById('aura-btn-curtain')?.remove();
    document.documentElement.removeAttribute('data-aura-hide-sidebar');
    document.documentElement.removeAttribute('data-aura-curtain');
  }

  window.__AURA_DRAWER__ = {
    init,
    refresh: () => { syncAttrs(); sched(false); },
    getState: () => ({ sidebarHidden: sideHide, curtainDown: curtain }),
    destroy,
  };
})();
