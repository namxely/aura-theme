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

    const langBtn = el('button', { className: 'aura-lang', type: 'button', text: t.langBtn });
    langBtn.addEventListener('click', () => {
      onApply({ ...getCfg(), lang: lang === 'vi' ? 'en' : 'vi' });
      buildModal(presets, getCfg, onApply);
    }, { signal: ac.signal });

    const closeBtn = el('button', { className: 'aura-close', type: 'button', text: '✕' });
    closeBtn.addEventListener('click', closeModal, { signal: ac.signal });

    const head = el('div', { className: 'aura-head' }, [
      el('div', { className: 'aura-title' }, [document.createTextNode(t.title), el('span', { className: 'aura-badge', text: t.badge })]),
      el('div', { className: 'aura-actions' }, [langBtn, closeBtn]),
    ]);

    const grid = el('div', { className: 'aura-grid' });
    presets.forEach((p) => {
      const card = el('button', { type: 'button', className: `aura-card${p.id === cfg.themeId ? ' active' : ''}` }, [
        el('div', null, [
          el('div', { className: 'aura-card-name', text: p.name }),
          el('div', { className: 'aura-card-tag', text: (lang === 'vi' && p.taglineVi) ? p.taglineVi : p.tagline }),
        ]),
        el('div', { className: 'aura-swatches' }, p.swatches.map((c) => { const d = el('span'); d.style.background = c; return d; })),
      ]);
      card.addEventListener('click', () => {
        grid.querySelectorAll('.aura-card').forEach((n) => n.classList.remove('active'));
        card.classList.add('active');
        onApply({ ...getCfg(), themeId: p.id });
      }, { signal: ac.signal });
      grid.appendChild(card);
    });

    const controls = el('div', { className: 'aura-controls' });
    function makeSlider(label, min, max, val, unit, onInput) {
      const out = el('span', { text: `${val}${unit}` });
      const inp = el('input', { type: 'range', min: String(min), max: String(max), value: String(val) });
      inp.addEventListener('input', () => {
        const n = Number(inp.value);
        out.textContent = `${n}${unit}`;
        onInput(n);
      }, { signal: ac.signal });
      return el('div', { className: 'aura-row' }, [el('span', { text: label }), el('div', { className: 'aura-actions' }, [inp, out])]);
    }

    controls.appendChild(makeSlider(t.dim, 0, 90, cfg.dim, '%', (dim) => onApply({ ...getCfg(), dim })));
    controls.appendChild(makeSlider(t.accent, 40, 100, cfg.accent, '%', (accent) => onApply({ ...getCfg(), accent })));
    controls.appendChild(makeSlider(t.blur, 0, 24, cfg.blur, 'px', (blur) => onApply({ ...getCfg(), blur })));
    controls.appendChild(makeSlider(t.textBold, 0, 100, cfg.textBold ?? 65, '%', (textBold) => onApply({ ...getCfg(), textBold })));
    const rotSel = el('select', null, [0, 5, 15, 30].map((m) => {
      const o = el('option', { value: String(m), text: m === 0 ? t.off : t.every(m) });
      if (cfg.rotateMin === m) o.selected = true;
      return o;
    }));
    rotSel.addEventListener('change', () => onApply({ ...getCfg(), rotateMin: Number(rotSel.value) }), { signal: ac.signal });
    controls.appendChild(el('div', { className: 'aura-row' }, [el('span', { text: t.rotate }), rotSel]));

    const orientSel = el('select', null, ['auto', '0', '90', '180', '270'].map((val) => {
      const o = el('option', { value: val, text: val === 'auto' ? t.autoFit : `${val}°` });
      if ((cfg.rotateMedia || 'auto') === val) o.selected = true;
      return o;
    }));
    orientSel.addEventListener('change', () => onApply({ ...getCfg(), rotateMedia: orientSel.value }), { signal: ac.signal });
    const rotStepBtn = el('button', { type: 'button', className: 'aura-btn', text: t.rotStep });
    rotStepBtn.addEventListener('click', () => {
      const cur = window.__AURA_WALLPAPER__?.getAppliedAngle?.() ?? 0;
      const next = String((cur + 90) % 360);
      orientSel.value = next;
      onApply({ ...getCfg(), rotateMedia: next });
    }, { signal: ac.signal });
    controls.appendChild(el('div', { className: 'aura-row' }, [el('span', { text: t.rotateMedia }), el('div', { className: 'aura-actions' }, [orientSel, rotStepBtn])]));

    const compactChk = el('input', { type: 'checkbox' });
    compactChk.checked = Boolean(cfg.compact);
    compactChk.addEventListener('change', () => onApply({ ...getCfg(), compact: compactChk.checked }), { signal: ac.signal });
    controls.appendChild(el('label', { className: 'aura-row' }, [el('span', { text: t.compact }), compactChk]));

    const ms = window.__AURA_WALLPAPER__?.getMediaState?.() || { port: 0, activeFile: '', files: [] };
    const chips = el('div', { className: 'aura-chips' });
    if (ms.files.length === 0) {
      chips.appendChild(el('span', { className: 'aura-hint', text: t.noMedia }));
    } else {
      ms.files.forEach((f) => {
        const icon = f.kind === 'video' ? '🎬 ' : '🖼 ';
        const active = (cfg.mediaFile || ms.activeFile) === f.name;
        const ch = el('button', { type: 'button', className: `aura-chip${active ? ' active' : ''}`, text: icon + f.name });
        ch.addEventListener('click', () => {
          onApply({ ...getCfg(), mediaFile: f.name });
          window.__AURA_WALLPAPER__?.syncMedia(ms.port, f.name, ms.files, getCfg().blur);
        }, { signal: ac.signal });
        chips.appendChild(ch);
      });
    }
    const nextBtn = el('button', { type: 'button', className: 'aura-btn', text: `⏭ ${t.next}` });
    nextBtn.addEventListener('click', () => {
      if (!ms.files.length) return;
      const curIdx = ms.files.findIndex((f) => f.name === (getCfg().mediaFile || ms.activeFile));
      const next = ms.files[(curIdx + 1) % ms.files.length];
      onApply({ ...getCfg(), mediaFile: next.name });
      window.__AURA_WALLPAPER__?.syncMedia(ms.port, next.name, ms.files, getCfg().blur);
    }, { signal: ac.signal });

    const fileInp = el('input', { type: 'file', accept: 'image/*,video/mp4,video/webm', style: 'display:none' });
    fileInp.addEventListener('change', async () => {
      const f = fileInp.files?.[0];
      if (f && window.__AURA_WALLPAPER__) await window.__AURA_WALLPAPER__.processWallpaper(f, getCfg().blur);
      fileInp.value = '';
    }, { signal: ac.signal });

    const upBtn = el('button', { type: 'button', className: 'aura-btn', text: t.upload });
    upBtn.addEventListener('click', () => fileInp.click(), { signal: ac.signal });
    const clrBtn = el('button', { type: 'button', className: 'aura-btn', text: t.clear });
    clrBtn.addEventListener('click', () => {
      onApply({ ...getCfg(), mediaFile: '' });
      window.__AURA_WALLPAPER__?.clearWallpaper();
      buildModal(presets, getCfg, onApply);
    }, { signal: ac.signal });
    const rstBtn = el('button', { type: 'button', className: 'aura-btn', text: t.reset });
    rstBtn.addEventListener('click', async () => {
      await window.__AURA_WALLPAPER__?.clearWallpaper();
      onApply({ themeId: presets[0].id, dim: 35, accent: 100, blur: 0, textBold: 65, rotateMin: 0, compact: false, lang, mediaFile: '', rotateMedia: 'auto' });
      buildModal(presets, getCfg, onApply);
    }, { signal: ac.signal });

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
    destroy();
    ac = new AbortController();
    const open = () => buildModal(presets, getCfg, onApply);
    mountTrigger(open);
    setTimeout(() => {
      const btn = document.getElementById('aura-trigger-btn');
      const tb = document.querySelector('.monaco-workbench .part.titlebar .titlebar-right') || document.querySelector('.monaco-workbench .part.titlebar');
      if (btn && tb && btn.classList.contains('aura-floating')) { btn.classList.remove('aura-floating'); tb.prepend(btn); }
    }, 1500);
    document.addEventListener('keydown', (e) => {
      if (e.ctrlKey && e.shiftKey && e.altKey && e.key.toLowerCase() === 't') {
        e.preventDefault();
        if (document.getElementById('aura-modal-backdrop')) closeModal(); else open();
      } else if (e.key === 'Escape') closeModal();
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
