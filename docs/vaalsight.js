/* VaalSight v1.0.0 (v7) — Scroll-Aware Header, Dynamic Log10 Ticks & Interactive HUD Controller */
(function () {
  'use strict';

  const livePolite = document.getElementById('live-polite');
  function announce(msg) {
    if (!livePolite) return;
    livePolite.textContent = '';
    requestAnimationFrame(() => { livePolite.textContent = msg; });
  }

  // 0. Scroll-aware Header Hairline
  const header = document.querySelector('.site-header');
  if (header) {
    const onScroll = () => header.classList.toggle('is-scrolled', window.scrollY > 8);
    window.addEventListener('scroll', onScroll, { passive: true });
    onScroll();
  }

  // 1. Language Switcher + BroadcastChannel + prerenderingchange
  const langChannel = ('BroadcastChannel' in window) ? new BroadcastChannel('vs-lang') : null;
  function syncLangUI(lang) {
    document.documentElement.dataset.lang = lang;
    document.documentElement.lang = lang === 'pt' ? 'pt-BR' : 'en';
    document.querySelectorAll('[data-l]').forEach((el) => {
      el.hidden = el.dataset.l !== lang;
    });
    document.querySelectorAll('.lang-btn').forEach((btn) => {
      btn.setAttribute('aria-pressed', String(btn.dataset.setLang === lang));
    });
    const titleAttr = lang === 'pt' ? 'data-title-pt' : 'data-title-en';
    const nextTitle = document.body.getAttribute(titleAttr);
    if (nextTitle) document.title = nextTitle;
    document.querySelectorAll('.sim-telemetry').forEach((tel) => {
      const vp = tel.closest('.sim-viewport');
      const hud = vp ? vp.querySelector('.sim-hud-wrap') : null;
      const visible = hud ? !hud.classList.contains('is-hidden') : true;
      const key = visible ? (lang === 'pt' ? 'telOnPt' : 'telOnEn') : (lang === 'pt' ? 'telOffPt' : 'telOffEn');
      if (tel.dataset[key]) tel.textContent = tel.dataset[key];
    });
  }

  function setLang(lang) {
    try { localStorage.setItem('vs-lang', lang); } catch (_) {}
    syncLangUI(lang);
    if (langChannel) langChannel.postMessage(lang);
    announce(lang === 'pt' ? 'Idioma alterado para Português.' : 'Language switched to English.');
  }

  document.querySelectorAll('.lang-btn').forEach((btn) => {
    btn.addEventListener('click', () => setLang(btn.dataset.setLang));
  });
  if (langChannel) {
    langChannel.onmessage = (e) => { if (e.data === 'pt' || e.data === 'en') syncLangUI(e.data); };
  }
  document.addEventListener('prerenderingchange', () => {
    try {
      const saved = localStorage.getItem('vs-lang');
      if (saved === 'pt' || saved === 'en') syncLangUI(saved);
    } catch (_) {}
  });
  syncLangUI(document.documentElement.dataset.lang || 'en');

  // 2. Native <dialog> Light-Dismiss Fallback
  document.querySelectorAll('dialog[closedby="any"]').forEach((dialog) => {
    if ('closedBy' in dialog) return;
    dialog.addEventListener('click', (e) => {
      const r = dialog.getBoundingClientRect();
      const inside = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
      if (!inside) dialog.close();
    });
  });

  const drawer = document.getElementById('nav-drawer');
  const menuBtn = document.getElementById('menu-trigger');
  if (drawer && menuBtn) {
    menuBtn.setAttribute('aria-expanded', 'false');
    menuBtn.addEventListener('click', () => {
      drawer.showModal();
      menuBtn.setAttribute('aria-expanded', 'true');
    });
    drawer.addEventListener('close', () => menuBtn.setAttribute('aria-expanded', 'false'));
    drawer.querySelectorAll('a').forEach((a) => a.addEventListener('click', () => drawer.close()));
  }

  // 3. 1:1 Screenshot Lightbox
  const lightbox = document.getElementById('lightbox');
  const lbImg = document.getElementById('lightbox-img');
  const lbTitle = document.getElementById('lightbox-title');
  if (lightbox && lbImg && lbTitle) {
    document.querySelectorAll('[data-inspect-src]').forEach((btn) => {
      btn.addEventListener('click', () => {
        lbImg.src = btn.dataset.inspectSrc;
        const isPt = document.documentElement.dataset.lang === 'pt';
        lbImg.alt = (isPt ? btn.dataset.inspectAltPt : btn.dataset.inspectAltEn) || btn.dataset.inspectAlt || (isPt ? 'Captura 1:1 do VaalSight' : 'VaalSight 1:1 screenshot');
        lbTitle.textContent = (isPt ? btn.dataset.inspectTitlePt : btn.dataset.inspectTitleEn) || btn.dataset.inspectTitle || (isPt ? 'Inspeção 1:1' : '1:1 Inspect');
        lightbox.showModal();
      });
    });
  }

  // 4. Alt Peek-Through on Overview
  const peekBtn = document.getElementById('peek-toggle');
  const heroFrame = document.getElementById('hero-stage-frame');
  if (peekBtn && heroFrame) {
    const setPeek = (on) => {
      heroFrame.classList.toggle('is-peeking', on);
      peekBtn.setAttribute('aria-pressed', String(on));
    };
    peekBtn.addEventListener('click', () => setPeek(!heroFrame.classList.contains('is-peeking')));
    window.addEventListener('keydown', (e) => { if (e.key === 'Alt') setPeek(true); });
    window.addEventListener('keyup', (e) => { if (e.key === 'Alt') setPeek(false); });
    window.addEventListener('blur', () => setPeek(false));
  }

  // 5. Real Interactive Hover + Keyboard (Ctrl+D / F2 / F9 / F7 / Esc) HUD Simulator on ingame.html
  function setSimHud(hudId, visible) {
    const hud = document.getElementById(hudId);
    if (!hud) return;
    hud.classList.toggle('is-hidden', !visible);
    const btn = document.querySelector(`[data-sim-toggle="${hudId}"]`);
    if (btn) btn.setAttribute('aria-pressed', String(visible));
    const tel = hud.closest('.sim-viewport')?.querySelector('.sim-telemetry');
    if (tel) {
      const isPt = document.documentElement.dataset.lang === 'pt';
      const key = visible ? (isPt ? 'telOnPt' : 'telOnEn') : (isPt ? 'telOffPt' : 'telOffEn');
      tel.textContent = tel.dataset[key] || (visible
        ? (isPt ? 'SIMULADO · 0% GPU · OVERLAY ATIVO' : 'SIMULATED · 0% GPU · OVERLAY ACTIVE')
        : (isPt ? 'OCIOSO · 0% GPU · PRONTO' : 'IDLE · 0% GPU · READY'));
    }
  }

  document.querySelectorAll('[data-sim-toggle]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const hud = document.getElementById(btn.dataset.simToggle);
      if (!hud) return;
      setSimHud(btn.dataset.simToggle, hud.classList.contains('is-hidden'));
    });
  });

  // Hover or click mock PoE 2 item target to summon HUD immediately
  document.querySelectorAll('[data-sim-summon]').forEach((target) => {
    const id = target.dataset.simSummon;
    target.addEventListener('mouseenter', () => setSimHud(id, true));
    target.addEventListener('click', () => {
      const hud = document.getElementById(id);
      if (hud) setSimHud(id, hud.classList.contains('is-hidden'));
    });
  });

  // Real physical keyboard shortcuts when a scenario panel is visible
  window.addEventListener('keydown', (e) => {
    const visiblePanel = [...document.querySelectorAll('.scenario-panel')].find((p) => !p.hidden && p.offsetParent !== null);
    if (!visiblePanel) return;
    const hud = visiblePanel.querySelector('.sim-hud-wrap');
    if (!hud) return;
    if ((((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'd') || e.key === 'F2') && (visiblePanel.id === 'panel-craft' || visiblePanel.id === 'panel-brick' || visiblePanel.id === 'panel-trade')) {
      e.preventDefault();
      setSimHud(hud.id, hud.classList.contains('is-hidden'));
    } else if (e.key === 'F9' && visiblePanel.id === 'panel-trade') {
      e.preventDefault();
      setSimHud(hud.id, hud.classList.contains('is-hidden'));
    } else if (e.key === 'F7' && visiblePanel.id === 'panel-atlas') {
      e.preventDefault();
      setSimHud(hud.id, hud.classList.contains('is-hidden'));
    } else if (e.key === 'Escape' && !document.querySelector('dialog[open]')) {
      setSimHud(hud.id, false);
    }
  });

  // 6. WAI-ARIA APG Tabs
  document.querySelectorAll('[role="tablist"]').forEach((tablist) => {
    const tabs = [...tablist.querySelectorAll('[role="tab"]')];
    const activate = (nextTab, focus) => {
      tabs.forEach((tab) => {
        const selected = tab === nextTab;
        tab.setAttribute('aria-selected', String(selected));
        tab.tabIndex = selected ? 0 : -1;
        const panel = document.getElementById(tab.getAttribute('aria-controls'));
        if (panel) panel.hidden = !selected;
      });
      if (focus) nextTab.focus();
    };
    tablist.addEventListener('click', (e) => {
      const tab = e.target.closest('[role="tab"]');
      if (tab) activate(tab, false);
    });
    tablist.addEventListener('keydown', (e) => {
      const i = tabs.indexOf(document.activeElement);
      if (i === -1) return;
      let next = null;
      if (e.key === 'ArrowRight') next = (i + 1) % tabs.length;
      else if (e.key === 'ArrowLeft') next = (i - 1 + tabs.length) % tabs.length;
      else if (e.key === 'Home') next = 0;
      else if (e.key === 'End') next = tabs.length - 1;
      if (next !== null) {
        e.preventDefault();
        activate(tabs[next], true);
      }
    });
  });

  // 7. OS Auto-Detection + Visible "detected" badge on download.html
  const ua = (navigator.userAgent || '').toLowerCase();
  const detectedOS = ua.includes('mac') ? 'mac' : (ua.includes('linux') || ua.includes('steam') ? 'linux' : 'win');
  const osTabToSelect = document.getElementById('tab-os-' + detectedOS);
  if (osTabToSelect) {
    osTabToSelect.classList.add('is-detected');
    osTabToSelect.click();
  }

  // 8. Dynamic Linear / Log10 Scale Toggle + Matching Ruler Ticks on compare.html
  const scaleBtns = document.querySelectorAll('[data-scale-mode]');
  const rulerTicks = document.getElementById('ruler-ticks');
  if (scaleBtns.length) {
    const TICKS = {
      linear: ['0 MB', '80 MB', '160 MB', '240 MB', '320 MB'],
      log: ['0.1 MB', '1 MB', '10 MB', '100 MB', '1 GB']
    };
    const applyScale = (mode) => {
      scaleBtns.forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.scaleMode === mode)));
      document.querySelectorAll('[data-lin][data-log]').forEach((bar) => {
        bar.style.width = (mode === 'log' ? bar.dataset.log : bar.dataset.lin) + '%';
      });
      if (rulerTicks && TICKS[mode]) {
        rulerTicks.innerHTML = TICKS[mode].map((t) => `<span>${t}</span>`).join('');
      }
      const isPt = document.documentElement.dataset.lang === 'pt';
      announce(mode === 'log'
        ? (isPt ? 'Escala logarítmica e régua atualizadas.' : 'Logarithmic scale and ruler ticks active.')
        : (isPt ? 'Escala linear e régua atualizadas.' : 'Linear scale and ruler ticks active.'));
    };
    scaleBtns.forEach((b) => b.addEventListener('click', () => applyScale(b.dataset.scaleMode)));
  }

  // 9. Copy-to-Clipboard
  document.querySelectorAll('[data-copy-target]').forEach((btn) => {
    let timer;
    btn.addEventListener('click', async () => {
      const target = document.getElementById(btn.dataset.copyTarget);
      if (!target) return;
      try {
        await navigator.clipboard.writeText(target.textContent.trim());
        btn.dataset.copied = 'true';
        const isPt = document.documentElement.dataset.lang === 'pt';
        announce(isPt ? 'Comando copiado para a área de transferência.' : 'Command copied to clipboard.');
        clearTimeout(timer);
        timer = setTimeout(() => { delete btn.dataset.copied; }, 2200);
      } catch (_) {}
    });
  });

  // 10. Auto-open <details> on #hash (safe against malformed selector characters)
  function openHashDetails() {
    if (!location.hash || location.hash.length < 2) return;
    try {
      const id = decodeURIComponent(location.hash.slice(1));
      const el = document.getElementById(id);
      if (el && el.tagName === 'DETAILS') el.open = true;
    } catch (_) {}
  }
  window.addEventListener('hashchange', openHashDetails);
  openHashDetails();
})();
