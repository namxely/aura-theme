(() => {
  let ac = null;
  let rerenderFn = null;

  function el(tag, attrs, children) {
    const node = document.createElement(tag);
    if (attrs) {
      for (const [k, v] of Object.entries(attrs)) {
        if (k === 'className') node.className = v;
        else if (k === 'text') node.textContent = v;
        else node.setAttribute(k, v);
      }
    }
    if (children) children.forEach((c) => c && node.appendChild(c));
    return node;
  }

  function closeModal() {
    document.getElementById('aura-modal-backdrop')?.remove();
    rerenderFn = null;
  }

  function mountTrigger(openFn) {
    if (document.getElementById('aura-trigger-btn')) return;
    const btn = el('button', { id: 'aura-trigger-btn', type: 'button', text: '✦ Aura' });
    btn.addEventListener('click', openFn, { signal: ac.signal });
    const tb = document.querySelector('.monaco-workbench .part.titlebar .titlebar-right')
      || document.querySelector('.monaco-workbench .part.titlebar');
    if (tb) tb.prepend(btn);
    else { btn.classList.add('aura-floating'); document.body.appendChild(btn); }
  }

  function buildModal(presets, getCfg, onApply) {
    closeModal();
    const cfg = getCfg();
    const lang = cfg.lang === 'en' ? 'en' : 'vi';
    const t = (window.__AURA_I18N__ && window.__AURA_I18N__[lang]) || window.__AURA_I18N__.vi;
    const backdrop = el('div', { id: 'aura-modal-backdrop' });
    const modal = el('div', { id: 'aura-modal', role: 'dialog', 'aria-label': t.title });

    const W = () => window.__AURA_WALLPAPER__, sig = { signal: ac.signal };
    const mkBtn = (cls, txt, fn) => { const b = el('button', { type: 'button', className: cls, text: txt }); b.addEventListener('click', fn, sig); return b; };
    const langBtn = mkBtn('aura-lang', t.langBtn, () => { onApply({ ...getCfg(), lang: lang === 'vi' ? 'en' : 'vi' }); buildModal(presets, getCfg, onApply); });
    const closeBtn = mkBtn('aura-close', '✕', closeModal);

    const head = el('div', { className: 'aura-head' }, [
      el('div', { className: 'aura-title' }, [document.createTextNode(t.title), el('span', { className: 'aura-badge', text: t.badge })]),
      el('div', { className: 'aura-actions' }, [langBtn, closeBtn]),
    ]);

    const grid = el('div', { className: 'aura-grid' });
    presets.forEach((p) => {
      const card = el('button', { type: 'button', className: `aura-card${p.id === cfg.themeId ? ' active' : ''}` }, [
        el('div', null, [
          el('div', { className: 'aura-card-name', text: p.name }),
          el('div', { className: 'aura-card-tag', text: (lang === 'vi' && p.taglineVi) || p.tagline }),
        ]),
        el('div', { className: 'aura-swatches' }, p.swatches.map((c) => { const d = el('span'); d.style.background = c; return d; })),
      ]);
      card.addEventListener('click', () => {
        grid.querySelectorAll('.aura-card').forEach((n) => n.classList.remove('active'));
        card.classList.add('active'); onApply({ ...getCfg(), themeId: p.id });
      }, sig);
      grid.appendChild(card);
    });
    const controls = el('div', { className: 'aura-controls' });
    const makeSlider = (lbl, lo, hi, v, u, fn) => {
      const out = el('span', { text: `${v}${u}` }), inp = el('input', { type: 'range', min: lo, max: hi, value: v });
      inp.addEventListener('input', () => { const n = +inp.value; out.textContent = `${n}${u}`; fn(n); }, sig);
      return el('div', { className: 'aura-row' }, [el('span', { text: lbl }), el('div', { className: 'aura-actions' }, [inp, out])]);
    };

    [['dim', 0, 90, cfg.dim, '%'], ['accent', 40, 100, cfg.accent, '%'], ['blur', 0, 24, cfg.blur, 'px'], ['textBold', 0, 100, cfg.textBold ?? 65, '%']]
      .forEach(([k, lo, hi, v, u]) => controls.appendChild(makeSlider(t[k], lo, hi, v, u, (n) => onApply({ ...getCfg(), [k]: n }))));
    const rotSel = el('select', null, [0, 5, 15, 30].map((m) => el('option', { value: m, text: m ? t.every(m) : t.off, ...(cfg.rotateMin === m ? { selected: '' } : {}) })));
    rotSel.addEventListener('change', () => onApply({ ...getCfg(), rotateMin: +rotSel.value }), sig);
    controls.appendChild(el('div', { className: 'aura-row' }, [el('span', { text: t.rotate }), rotSel]));

    const orientSel = el('select', null, ['auto', '0', '90', '180', '270'].map((v) => el('option', { value: v, text: v === 'auto' ? t.autoFit : `${v}°`, ...((W()?.getFileRotate?.() || 'auto') === v ? { selected: '' } : {}) })));
    orientSel.addEventListener('change', () => { W()?.setFileRotate?.(orientSel.value); onApply({ ...getCfg(), rotateMedia: 'auto' }); }, sig);
    const rotStepBtn = mkBtn('aura-btn', t.rotStep, () => {
      const next = String(((W()?.getAppliedAngle?.() ?? 0) + 90) % 360);
      orientSel.value = next; W()?.setFileRotate?.(next); onApply({ ...getCfg(), rotateMedia: 'auto' });
    });
    controls.appendChild(el('div', { className: 'aura-row' }, [el('span', { text: t.rotateMedia }), el('div', { className: 'aura-actions' }, [orientSel, rotStepBtn])]));
    const compactChk = el('input', { type: 'checkbox', ...(cfg.compact ? { checked: '' } : {}) });
    compactChk.addEventListener('change', () => onApply({ ...getCfg(), compact: compactChk.checked }), sig);
    controls.appendChild(el('label', { className: 'aura-row' }, [el('span', { text: t.compact }), compactChk]));
    const ms = W()?.getMediaState?.() || { port: 0, activeFile: '', files: [] }, chips = el('div', { className: 'aura-chips' });
    const pickMedia = (name) => { onApply({ ...getCfg(), mediaFile: name, rotateMedia: 'auto' }); W()?.syncMedia(ms.port, name, ms.files, getCfg().blur); };
    if (!ms.files.length) chips.appendChild(el('span', { className: 'aura-hint', text: t.noMedia }));
    else ms.files.forEach((f) => chips.appendChild(mkBtn(`aura-chip${(cfg.mediaFile || ms.activeFile) === f.name ? ' active' : ''}`, `${f.kind === 'video' ? '🎬 ' : '🖼 '}${f.name}`, () => pickMedia(f.name))));
    const nextBtn = mkBtn('aura-btn', `⏭ ${t.next}`, () => {
      if (!ms.files.length) return;
      const i = ms.files.findIndex((f) => f.name === (getCfg().mediaFile || ms.activeFile));
      pickMedia(ms.files[(i + 1) % ms.files.length].name);
    });
    const fileInp = el('input', { type: 'file', accept: 'image/*,video/mp4,video/webm', style: 'display:none' });
    fileInp.addEventListener('change', async () => { if (fileInp.files?.[0]) await W()?.processWallpaper(fileInp.files[0], getCfg().blur); fileInp.value = ''; }, sig);
    const upBtn = mkBtn('aura-btn', t.upload, () => fileInp.click());
    const clrBtn = mkBtn('aura-btn', t.clear, () => { onApply({ ...getCfg(), mediaFile: '' }); W()?.clearWallpaper(); buildModal(presets, getCfg, onApply); });
    const rstBtn = mkBtn('aura-btn', t.reset, async () => {
      try { localStorage.removeItem('aura_media_rot_v1'); } catch {}
      await W()?.clearWallpaper();
      onApply({ themeId: presets[0].id, dim: 35, accent: 100, blur: 0, textBold: 65, rotateMin: 0, compact: false, lang, mediaFile: '', rotateMedia: 'auto' });
      buildModal(presets, getCfg, onApply);
    });

    controls.appendChild(el('div', { className: 'aura-row' }, [el('span', { text: t.mediaTitle }), nextBtn]));
    controls.appendChild(chips);
    controls.appendChild(el('div', { className: 'aura-actions' }, [fileInp, upBtn, clrBtn, rstBtn]));
    modal.append(head, grid, controls);
    backdrop.appendChild(modal);
    backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closeModal(); }, { signal: ac.signal });
    document.body.appendChild(backdrop);
    rerenderFn = () => buildModal(presets, getCfg, onApply);
  }

  function init(presets, getCfg, onApply) {
    destroy(); ac = new AbortController();
    const open = () => buildModal(presets, getCfg, onApply);
    mountTrigger(open);
    setTimeout(() => {
      const btn = document.getElementById('aura-trigger-btn');
      const tb = document.querySelector('.monaco-workbench .part.titlebar .titlebar-right') || document.querySelector('.monaco-workbench .part.titlebar');
      if (btn && tb && btn.classList.contains('aura-floating')) { btn.classList.remove('aura-floating'); tb.prepend(btn); }
    }, 1500);
    document.addEventListener('keydown', (e) => {
      if (e.ctrlKey && e.shiftKey && e.altKey && e.key.toLowerCase() === 't') { e.preventDefault(); document.getElementById('aura-modal-backdrop') ? closeModal() : open(); }
      else if (e.key === 'Escape') closeModal();
    }, { signal: ac.signal });
    return open;
  }

  function destroy() {
    if (ac) { ac.abort(); ac = null; }
    closeModal();
    document.getElementById('aura-trigger-btn')?.remove();
  }

  window.__AURA_STUDIO__ = { init, destroy, refresh: () => rerenderFn?.() };
})();
