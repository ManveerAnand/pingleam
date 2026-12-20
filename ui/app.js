(() => {
  'use strict';

  const STORAGE_THEME = 'pingleam.theme';
  const STORAGE_ONBOARDING = 'pingleam.onboardingDone';
  const MIN_OPACITY = 15;
  const MAX_OPACITY = 100;
  const OPACITY_PAGE_STEP = 10;
  const TOAST_MS = 4500;
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const forcedColors = matchMedia('(forced-colors: active)');

  const SVG_NS = 'http://www.w3.org/2000/svg';

  const params = new URLSearchParams(window.location.search);
  if (params.get('view') === 'update') {
    const script = document.createElement('script');
    script.src = 'update.js';
    document.body.replaceChildren(script);
    return;
  }
  const isFlyout = params.get('view') === 'flyout';

  const tauri = window.__TAURI__ || null;
  const tauriInvoke = tauri && tauri.core && typeof tauri.core.invoke === 'function'
    ? tauri.core.invoke
    : null;
  const tauriListen = tauri && tauri.event && typeof tauri.event.listen === 'function'
    ? tauri.event.listen
    : null;
  const tauriWindow = tauri && tauri.window && typeof tauri.window.getCurrentWindow === 'function'
    ? tauri.window.getCurrentWindow()
    : null;

  const state = {
    rows: [],
    remembered: [],
    latestRows: [],
    latestRemembered: [],
    inactiveRemembered: [],
    hasLoaded: false,
    peeking: false,
    lastAction: null,
    hotkeys: null,
    onboardingStep: 1,
    showingOnboarding: false,
    toastTimer: 0,
    announceRaf: 0,
    draggingHwnds: new Set(),
    opacityInFlight: new Set(),
    opacityPending: new Map()
  };

  const els = {
    root: document.documentElement,
    srStatus: document.getElementById('sr-status'),
    viewBoard: document.getElementById('view-board'),
    viewOnboarding: document.getElementById('view-onboarding'),
    viewFlyout: document.getElementById('view-flyout'),
    tooltip: document.getElementById('tooltip'),
    hint: document.getElementById(isFlyout ? 'flyout-hint' : 'board-hint'),
    boardCount: document.getElementById('board-count'),
    boardThemeBtn: document.getElementById('board-theme-btn'),
    boardHideBtn: document.getElementById('board-hide-btn'),
    boardPickBtn: document.getElementById('board-pick-btn'),
    boardCardList: document.getElementById('board-card-list'),
    boardPeekBtn: document.getElementById('board-peek-btn'),
    boardUnpinAll: document.getElementById('board-unpin-all'),
    boardSupport: document.getElementById('board-support-btn'),
    flyoutCountLabel: document.getElementById('flyout-count-label'),
    flyoutOpenBoard: document.getElementById('flyout-open-board'),
    flyoutCardList: document.getElementById('flyout-card-list'),
    flyoutPickBtn: document.getElementById('flyout-pick-btn'),
    flyoutPeekBtn: document.getElementById('flyout-peek-btn'),
    flyoutUnpinAll: document.getElementById('flyout-unpin-all'),
    obStage: document.getElementById('ob-stage'),
    obStepPill: document.getElementById('ob-step-pill'),
    obTitle: document.getElementById('ob-title'),
    obHint: document.getElementById('ob-hint'),
    obSkip: document.getElementById('ob-skip'),
    obNext: document.getElementById('ob-next'),
    obDots: Array.from(document.querySelectorAll('.ob-dot')),
    toast: document.getElementById('toast'),
    toastText: document.getElementById('toast-text'),
    toastClose: document.getElementById('toast-close')
  };

  /* ------------------------------------------------------------------------
     Helpers: Storage, Theme, Announcements, Toast
     ------------------------------------------------------------------------ */
  function storageGet(key) {
    try {
      return window.localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function storageSet(key, value) {
    try {
      window.localStorage.setItem(key, value);
    } catch {
      // Ignore storage failures in restricted WebView contexts.
    }
  }

  function announce(message) {
    if (!els.srStatus || !message) return;
    if (state.announceRaf) {
      cancelAnimationFrame(state.announceRaf);
      state.announceRaf = 0;
    }
    els.srStatus.textContent = '';
    state.announceRaf = requestAnimationFrame(() => {
      state.announceRaf = 0;
      els.srStatus.textContent = message;
    });
  }

  const systemLight = matchMedia('(prefers-color-scheme: light)');
  let preferredTheme;

  async function updateMaterial() {
    const dark = els.root.dataset.theme === 'dark';
    const enabled = await invokeCommand('set_material', { dark }, { silent: true });
    els.root.classList.toggle('acrylic', !forcedColors.matches && enabled === true);
  }

  function applyTheme(theme, persist) {
    preferredTheme = theme === 'dark' || theme === 'light' ? theme : null;
    const current = preferredTheme || (systemLight.matches ? 'light' : 'dark');
    els.root.dataset.theme = current;
    if (persist) storageSet(STORAGE_THEME, current);
    const next = current === 'dark' ? 'light' : 'dark';
    const label = `Switch to ${next} theme`;
    els.boardThemeBtn.setAttribute('aria-label', label);
    els.boardThemeBtn.dataset.tooltip = label;
    updateMaterial();
    positionTooltip();
  }

  function toggleTheme() {
    const next = els.root.dataset.theme === 'dark' ? 'light' : 'dark';
    applyTheme(next, true);
    announce(next === 'dark' ? 'Dark theme' : 'Light theme');
  }

  function showToast(message) {
    const text = String(message || '').trim();
    if (!text) return;
    if (state.toastTimer) {
      window.clearTimeout(state.toastTimer);
      state.toastTimer = 0;
    }
    els.toastText.textContent = text;
    els.toast.hidden = false;
    state.toastTimer = window.setTimeout(hideToast, TOAST_MS);
  }

  function hideToast() {
    if (state.toastTimer) {
      window.clearTimeout(state.toastTimer);
      state.toastTimer = 0;
    }
    els.toast.hidden = true;
  }

  function errorMessage(err) {
    if (!err) return 'Action failed.';
    if (typeof err === 'string') return err;
    if (typeof err.message === 'string') return err.message;
    return String(err);
  }

  async function invokeCommand(name, args, { silent = false } = {}) {
    if (!tauriInvoke) return null;
    try {
      return await tauriInvoke(name, args);
    } catch (err) {
      if (!silent) showToast(errorMessage(err));
      return null;
    }
  }

  /* ------------------------------------------------------------------------
     Hotkey Formatting (always populated from get_hotkeys, never hard-coded)
     ------------------------------------------------------------------------ */
  function formatKey(raw) {
    if (!raw || typeof raw !== 'string') return '';
    return raw
      .replace(/\bcontrol\b/gi, 'Ctrl')
      .replace(/\bsuper\b/gi, 'Win')
      .replace(/\b(?:Key|Digit)([A-Z0-9])\b/g, '$1')
      .replace(/\bArrowUp\b/g, '↑')
      .replace(/\bArrowDown\b/g, '↓')
      .replace(/\bArrowLeft\b/g, '←')
      .replace(/\bArrowRight\b/g, '→');
  }

  function formatKeyPair(upRaw, downRaw) {
    const up = formatKey(upRaw);
    const down = formatKey(downRaw);
    if (!up && !down) return '';
    if (!up) return down;
    if (!down) return up;

    const upParts = up.split('+');
    const downParts = down.split('+');
    if (
      upParts.length > 1 &&
      upParts.length === downParts.length &&
      upParts.slice(0, -1).join('+') === downParts.slice(0, -1).join('+')
    ) {
      const prefix = upParts.slice(0, -1).join('+');
      return `${prefix}+${upParts[upParts.length - 1]}/${downParts[downParts.length - 1]}`;
    }
    return `${up} / ${down}`;
  }

  function normalizeHotkeys(raw) {
    if (!raw || typeof raw !== 'object') return null;
    return {
      picker: formatKey(raw.picker || ''),
      pin: formatKey(raw.pin || ''),
      unpin: formatKey(raw.unpin || ''),
      increase: formatKey(raw.opacityUp || raw.increase || ''),
      decrease: formatKey(raw.opacityDown || raw.decrease || ''),
      toggle: formatKey(raw.clickThrough || raw.toggle || ''),
      unpinAll: formatKey(raw.unpinAll || ''),
      peek: formatKey(raw.peek || '')
    };
  }

  function applyHotkeysToChrome() {
    const hk = state.hotkeys;
    const pickKey = hk ? hk.picker : '';
    const unpinAllKey = hk ? hk.unpinAll : '';
    const peekKey = hk ? hk.peek : '';

    const shortcut = (text, key) => key ? `${text} · ${key}` : text;
    for (const button of [els.boardPickBtn, els.flyoutPickBtn]) {
      button.dataset.tooltip = shortcut('Pick a window', pickKey);
      button.setAttribute('aria-description', pickKey);
    }
    for (const button of [els.boardPeekBtn, els.flyoutPeekBtn]) {
      button.dataset.tooltip = shortcut('Peek', peekKey);
      button.setAttribute('aria-description', peekKey);
    }
    for (const button of [els.boardUnpinAll, els.flyoutUnpinAll]) {
      button.dataset.tooltip = shortcut('Unpin all', unpinAllKey);
      button.setAttribute('aria-description', unpinAllKey);
    }
    els.hint.textContent = hk && hk.pin ? `or press ${hk.pin.replaceAll('+', ' ')} on any window` : '';

    els.hint.hidden = state.rows.length > 0 || !els.hint.textContent;
    if (state.showingOnboarding && state.onboardingStep !== 4) {
      renderOnboardingStep(state.onboardingStep);
    }

    // Update tooltips on already-rendered cards without rebuilding DOM.
    updateAllCardHotkeys();
  }

  function getCardTooltipLabels(title, clickThrough) {
    const hk = state.hotkeys;
    const toggleKey = hk ? hk.toggle : '';
    const unpinKey = hk ? hk.unpin : '';
    const opacityKeys = hk ? formatKeyPair(hk.increase, hk.decrease) : '';

    const ghostBase = clickThrough ? 'Click-through on' : 'Click-through';
    const ghostTip = toggleKey ? `${ghostBase} · ${toggleKey}` : ghostBase;
    const ghostAria = `Click-through for ${title}`;

    const unpinTip = unpinKey ? `Unpin · ${unpinKey}` : 'Unpin';
    const unpinAria = `Unpin ${title}`;

    const opacityTip = opacityKeys ? `Opacity · ${opacityKeys}` : 'Opacity';
    const opacityAria = `Opacity for ${title}`;

    return {
      ghostTip,
      ghostAria,
      ghostDesc: toggleKey,
      unpinTip,
      unpinAria,
      unpinDesc: unpinKey,
      opacityTip,
      opacityAria,
      opacityDesc: opacityKeys
    };
  }

  function rowTitle(row) {
    return (row && row.title && row.title.trim()) ? row.title.trim() : ((row && row.exe) || 'Window');
  }

  function exeFileName(exe) {
    const trimmed = String(exe || '').trim();
    const parts = trimmed.split(/[\\/]/);
    return parts[parts.length - 1] || trimmed;
  }

  function exeMatches(ruleExe, windowExe) {
    const rule = String(ruleExe || '').trim().replaceAll('/', '\\').toLowerCase();
    const target = String(windowExe || '').trim().replaceAll('/', '\\').toLowerCase();
    if (!rule || !target) return false;
    if (rule.includes('\\')) return rule === target;
    return rule === exeFileName(target);
  }

  function ruleName(rule) {
    if (rule && rule.name && rule.name.trim()) return rule.name.trim();
    const file = exeFileName(rule && rule.exe);
    return file.replace(/\.[^.]+$/, '') || file || 'App';
  }

  function getInactiveRemembered(rows, remembered) {
    if (!Array.isArray(remembered) || remembered.length === 0) return [];
    return remembered.filter(rule => !rows.some(row => exeMatches(rule.exe, row.exe)));
  }

  function sliderValueText(opacity) {
    return `Opacity ${opacity} percent`;
  }

  /* ------------------------------------------------------------------------
     SVG Icon Factories (CSP-safe, zero innerHTML with untrusted data)
     ------------------------------------------------------------------------ */
  function createSvg(width, height, viewBox, paths, extra = {}) {
    const svg = document.createElementNS(SVG_NS, 'svg');
    svg.setAttribute('width', String(width));
    svg.setAttribute('height', String(height));
    svg.setAttribute('viewBox', viewBox);
    svg.setAttribute('fill', extra.fill || 'none');
    if (extra.stroke !== false) {
      svg.setAttribute('stroke', 'currentColor');
      svg.setAttribute('stroke-width', String(extra.strokeWidth || 1.9));
      svg.setAttribute('stroke-linecap', 'round');
      svg.setAttribute('stroke-linejoin', 'round');
    }
    svg.setAttribute('aria-hidden', 'true');
    if (extra.className) svg.setAttribute('class', extra.className);

    for (const def of paths) {
      const node = document.createElementNS(SVG_NS, def.tag);
      for (const [k, v] of Object.entries(def.attrs)) {
        node.setAttribute(k, String(v));
      }
      svg.appendChild(node);
    }
    return svg;
  }

  function makeRememberIcon() {
    return createSvg(15, 15, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M6 4h12a1 1 0 0 1 1 1v15.5l-7-4.2-7 4.2V5a1 1 0 0 1 1-1Z' } }
    ], { strokeWidth: 1.85 });
  }

  function makeGhostIcon() {
    return createSvg(15, 15, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M5 4l13 7-5.6 1.6L10.4 18 5 4Z' } },
      { tag: 'path', attrs: { d: 'M15.5 15.5l4 4M19.5 15.5l-4 4' } }
    ], { strokeWidth: 1.85 });
  }

  function makeUnpinIcon() {
    return createSvg(13, 13, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M18 6 6 18M6 6l12 12' } }
    ], { strokeWidth: 2 });
  }

  function makeOffRecordSwitch() {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'off-record';
    button.setAttribute('role', 'switch');
    button.setAttribute('aria-checked', 'false');
    button.dataset.tooltip = 'Windows leaves this out of screen shares and recordings. Cameras and phones still see it.';
    button.setAttribute('aria-description', button.dataset.tooltip);
    const icon = createSvg(15, 15, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M3 3l18 18M8 4h11a2 2 0 0 1 2 2v10M3 7v9a2 2 0 0 0 2 2h11M9 21h6' } }
    ]);
    const toggle = document.createElement('span');
    toggle.className = 'switch';
    button.append(icon, 'Off-record', toggle);
    return button;
  }

  function makeTouchButton() {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'icon-btn touch-btn';
    button.dataset.tooltip = 'Bring the real window back to edit. It shows in shares while it is out.';
    button.setAttribute('aria-description', button.dataset.tooltip);
    button.appendChild(createSvg(16, 16, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M4 16 16.5 3.5a2.8 2.8 0 0 1 4 4L8 20l-5 1 1-5ZM14 6l4 4' } }
    ]));
    return button;
  }

  function makeRestartIcon() {
    return createSvg(15, 15, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M20 11a8 8 0 1 0 2 5.3M20 4v7h-7' } }
    ], { strokeWidth: 1.85 });
  }

  function makeRestartLiveButton() {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'icon-btn restart-live-btn';
    button.hidden = true;
    button.dataset.tooltip = 'Make live';
    const label = document.createElement('span');
    label.textContent = 'Make live';
    button.append(makeRestartIcon(), label);
    return button;
  }

  function makeOpenAppIcon() {
    return createSvg(15, 15, '0 0 24 24', [
      { tag: 'path', attrs: { d: 'M14 5h5v5M10 14 19 5M19 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4' } }
    ], { strokeWidth: 1.85 });
  }

  function makeFallbackAppIcon() {
    return createSvg(15, 15, '0 0 24 24', [
      { tag: 'rect', attrs: { x: 3.5, y: 4.5, width: 17, height: 15, rx: 3 } },
      { tag: 'path', attrs: { d: 'M3.5 9.5h17' } }
    ], { strokeWidth: 1.8, className: 'app-badge-fallback' });
  }

  /* ------------------------------------------------------------------------
     Live Opacity Throttling (smooth drag, zero IPC queue buildup)
     ------------------------------------------------------------------------ */
  function sendOpacity(hwnd, opacity) {
    state.opacityPending.set(hwnd, opacity);
    if (state.opacityInFlight.has(hwnd)) return;
    flushOpacity(hwnd);
  }

  async function flushOpacity(hwnd) {
    if (!state.opacityPending.has(hwnd)) return;
    const next = state.opacityPending.get(hwnd);
    state.opacityPending.delete(hwnd);
    state.opacityInFlight.add(hwnd);
    try {
      await invokeCommand('set_opacity', { hwnd, opacity: next });
    } finally {
      state.opacityInFlight.delete(hwnd);
      if (state.opacityPending.has(hwnd)) {
        flushOpacity(hwnd);
      }
    }
  }

  /* ------------------------------------------------------------------------
     Pinned Window Card Creation & In-Place Reconciliation
     ------------------------------------------------------------------------ */
  function clampOpacity(val) {
    const n = Math.round(Number(val));
    if (!Number.isFinite(n)) return 80;
    return Math.max(MIN_OPACITY, Math.min(MAX_OPACITY, n));
  }

  function opacityToPercent(val) {
    const clamped = clampOpacity(val);
    return Math.round(((clamped - MIN_OPACITY) / (MAX_OPACITY - MIN_OPACITY)) * 100);
  }

  function setAppBadgeIcon(badge, iconUrl) {
    const safeUrl = typeof iconUrl === 'string' && iconUrl.startsWith('data:image/')
      ? iconUrl
      : '';
    if (badge.dataset.iconUrl === safeUrl && badge.childElementCount > 0) return;
    badge.dataset.iconUrl = safeUrl;
    badge.replaceChildren();

    if (safeUrl) {
      const img = document.createElement('img');
      img.className = 'app-badge-img';
      img.alt = '';
      img.width = 20;
      img.height = 20;
      img.draggable = false;
      img.src = safeUrl;
      img.addEventListener('error', () => {
        badge.replaceChildren(makeFallbackAppIcon());
      }, { once: true });
      badge.appendChild(img);
    } else {
      badge.appendChild(makeFallbackAppIcon());
    }
  }

  function buildCard(row) {
    const hwnd = Number(row.hwnd);
    const titleId = `${isFlyout ? 'flyout' : 'board'}-card-title-${hwnd}`;

    const card = document.createElement('div');
    card.className = 'pinned-card';
    card.setAttribute('role', 'listitem');
    card.setAttribute('tabindex', '0');
    card.setAttribute('aria-labelledby', titleId);
    card.setAttribute('aria-keyshortcuts', 'Delete');
    card.dataset.hwnd = String(hwnd);

    const top = document.createElement('div');
    top.className = 'card-top';

    const badge = document.createElement('span');
    badge.className = 'app-badge';
    badge.setAttribute('aria-hidden', 'true');

    const titleWrap = document.createElement('div');
    titleWrap.className = 'card-title-wrap';
    const titleEl = document.createElement('span');
    titleEl.className = 'card-title';
    titleEl.id = titleId;
    titleWrap.appendChild(titleEl);

    const actions = document.createElement('div');
    actions.className = 'card-actions';

    const rememberBtn = document.createElement('button');
    rememberBtn.type = 'button';
    rememberBtn.className = 'icon-btn remember-btn';
    rememberBtn.setAttribute('role', 'switch');
    rememberBtn.setAttribute('aria-checked', 'false');
    rememberBtn.appendChild(makeRememberIcon());

    const ghostBtn = document.createElement('button');
    ghostBtn.type = 'button';
    ghostBtn.className = 'icon-btn ghost-btn';
    ghostBtn.setAttribute('role', 'switch');
    ghostBtn.setAttribute('aria-checked', 'false');
    ghostBtn.appendChild(makeGhostIcon());

    const unpinBtn = document.createElement('button');
    unpinBtn.type = 'button';
    unpinBtn.className = 'icon-btn unpin-btn';
    unpinBtn.appendChild(makeUnpinIcon());

    const touchBtn = makeTouchButton();
    actions.append(touchBtn, rememberBtn, ghostBtn, unpinBtn);
    top.append(badge, titleWrap, actions);

    const sliderRow = document.createElement('div');
    sliderRow.className = 'card-slider-row';

    const slider = document.createElement('input');
    slider.type = 'range';
    slider.className = 'opacity-slider';
    slider.min = String(MIN_OPACITY);
    slider.max = String(MAX_OPACITY);
    slider.step = '1';

    const readout = document.createElement('span');
    readout.className = 'opacity-value';
    readout.setAttribute('aria-hidden', 'true');

    sliderRow.append(slider, readout);
    const offRecordRow = document.createElement('div');
    offRecordRow.className = 'card-off-record-row';
    const offRecordBtn = makeOffRecordSwitch();
    const restartBtn = makeRestartLiveButton();
    offRecordRow.append(offRecordBtn, restartBtn);
    const restartError = document.createElement('div');
    restartError.className = 'restart-error';
    restartError.setAttribute('role', 'status');
    restartError.hidden = true;
    const liveConfirm = document.createElement('div');
    liveConfirm.className = 'live-confirm';
    liveConfirm.hidden = true;
    liveConfirm.setAttribute('role', 'group');
    const liveConfirmLabel = document.createElement('span');
    const liveConfirmBtn = document.createElement('button');
    liveConfirmBtn.type = 'button';
    liveConfirmBtn.className = 'live-confirm-btn';
    liveConfirmBtn.textContent = 'Restart';
    const liveCancelBtn = document.createElement('button');
    liveCancelBtn.type = 'button';
    liveCancelBtn.className = 'live-cancel-btn';
    liveCancelBtn.textContent = 'Not now';
    liveConfirm.append(liveConfirmLabel, liveConfirmBtn, liveCancelBtn);
    card.append(top, sliderRow, offRecordRow, liveConfirm, restartError);

    card._refs = {
      badge,
      titleEl,
      rememberBtn,
      ghostBtn,
      unpinBtn,
      sliderRow,
      slider,
      readout,
      offRecordBtn,
      restartBtn,
      restartError,
      liveConfirm,
      liveConfirmLabel,
      liveConfirmBtn,
      liveCancelBtn,
      touchBtn
    };

    // Only a confirmed row may indicate exclusion. Both actions can change
    // the host, so serialize them without disabling click-through or opacity.
    async function changeHost(command, args) {
      if (offRecordBtn.hasAttribute('aria-busy')) return;
      offRecordBtn.setAttribute('aria-busy', 'true');
      try {
        await invokeCommand(command, args);
      } finally {
        offRecordBtn.removeAttribute('aria-busy');
      }
    }
    offRecordBtn.addEventListener('click', () => {
      if (card._row.restarting) return;
      changeHost('set_off_record', { hwnd, on: !card._row.offRecord });
    });
    touchBtn.addEventListener('click', () => {
      if (card._row.offRecord && !card._row.restarting) changeHost('touch_source', { hwnd });
    });
    async function restartLive() {
      if (card._row.restartState || offRecordBtn.hasAttribute('aria-busy')) return;
      const previous = { ...card._row };
      updateCard(card, { ...previous, restartState: 'closing', restarting: true, offRecord: false });
      try {
        await tauriInvoke('restart_live', { hwnd });
      } catch (err) {
        updateCard(card, { ...previous, restartError: "Couldn't restart app." });
      }
    }
    restartBtn.addEventListener('click', restartLive);
    liveConfirmBtn.addEventListener('click', restartLive);
    liveCancelBtn.addEventListener('click', () => {
      changeHost('decline_live_restart', { hwnd });
    });

    rememberBtn.addEventListener('click', () => {
      if (card._row.restarting) return;
      invokeCommand('set_remember', { hwnd, on: !card._row.remembered });
    });

    ghostBtn.addEventListener('click', () => {
      if (card._row.restarting) return;
      invokeCommand('toggle_click_through', { hwnd });
    });

    unpinBtn.addEventListener('click', () => {
      if (card._row.restartState === 'failed') {
        invokeCommand('cancel_restart', { hwnd });
        return;
      }
      state.lastAction = 'unpin';
      invokeCommand('unpin', { hwnd });
    });

    card.addEventListener('keydown', e => {
      if (e.key === 'Delete') {
        e.preventDefault();
        if (card._row.restartState === 'failed') {
          invokeCommand('cancel_restart', { hwnd });
          return;
        }
        state.lastAction = 'unpin';
        invokeCommand('unpin', { hwnd });
      }
    });

    const endDrag = () => {
      state.draggingHwnds.delete(hwnd);
    };
    slider.addEventListener('pointerdown', () => {
      state.draggingHwnds.add(hwnd);
    });
    slider.addEventListener('pointerup', endDrag);
    slider.addEventListener('pointercancel', endDrag);
    slider.addEventListener('blur', endDrag);

    function commitOpacity(raw) {
      const val = clampOpacity(raw);
      slider.value = String(val);
      slider.style.setProperty('--val', `${opacityToPercent(val)}%`);
      slider.setAttribute('aria-valuetext', sliderValueText(val));
      readout.textContent = `${val}%`;
      card._row.opacity = val;
      sendOpacity(hwnd, val);
    }

    slider.addEventListener('input', () => {
      commitOpacity(slider.value);
    });

    slider.addEventListener('keydown', e => {
      const current = clampOpacity(slider.value);
      let next = null;
      if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next = current + 1;
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next = current - 1;
      else if (e.key === 'PageUp') next = current + OPACITY_PAGE_STEP;
      else if (e.key === 'PageDown') next = current - OPACITY_PAGE_STEP;
      else if (e.key === 'Home') next = MIN_OPACITY;
      else if (e.key === 'End') next = MAX_OPACITY;
      if (next === null) return;
      e.preventDefault();
      const clamped = clampOpacity(next);
      if (clamped !== current) commitOpacity(clamped);
    });

    updateCard(card, row);
    return card;
  }

  function updateCard(card, row) {
    const refs = card._refs;
    const hwnd = Number(row.hwnd);
    const title = rowTitle(row);
    const opacity = clampOpacity(row.opacity);
    const clickThrough = Boolean(row.clickThrough);

    const offRecord = row.offRecord === true;
    const remembered = row.remembered === true;
    const restartState = typeof row.restartState === 'string' ? row.restartState : null;
    const restarting = row.restarting === true;
    const canRestartLive = row.canRestartLive === true || restartState !== null;
    card._row = {
      ...row,
      hwnd,
      title,
      clickThrough,
      opacity,
      offRecord,
      remembered,
      canRestartLive,
      restartState,
      restarting,
      restartError: row.restartError || null
    };
    card.classList.toggle('is-restarting', restarting);

    setAppBadgeIcon(refs.badge, row.icon);

    refs.titleEl.textContent = title;
    refs.titleEl.title = row.exe && row.title && row.title !== row.exe
      ? `${row.title} (${row.exe})`
      : title;

    refs.rememberBtn.hidden = restarting;
    refs.ghostBtn.hidden = restarting;
    refs.sliderRow.hidden = restarting;

    refs.rememberBtn.setAttribute('aria-checked', String(remembered));
    refs.rememberBtn.setAttribute('aria-label', `Remember ${title}`);
    refs.rememberBtn.dataset.tooltip = remembered
      ? 'Remembered · Click to forget'
      : 'Remember · Auto-pin when it opens';

    refs.ghostBtn.setAttribute('aria-checked', String(clickThrough));
    refs.offRecordBtn.disabled = restarting;
    refs.offRecordBtn.setAttribute('aria-label', `Off-record for ${title}`);
    refs.offRecordBtn.setAttribute('aria-checked', String(offRecord));
    refs.touchBtn.setAttribute('aria-label', `Touch to edit ${title}`);
    refs.touchBtn.hidden = !offRecord || restarting;

    const failed = restartState === 'failed';
    const needsConsent = row.liveConsentRequired === true && offRecord && !restarting;
    refs.liveConfirm.hidden = !needsConsent;
    const appName = row.liveAppName || title;
    refs.liveConfirmLabel.textContent = `Live typing restarts ${appName}`;
    refs.liveConfirm.setAttribute('aria-label', `Live typing restarts ${appName}`);
    refs.liveConfirmBtn.setAttribute('aria-label', `Restart ${appName}`);
    refs.liveCancelBtn.setAttribute('aria-label', `Not now, keep ${appName} running`);
    refs.restartError.textContent = row.restartError || '';
    refs.restartError.hidden = !row.restartError;
    const isBusy = restartState === 'closing' || restartState === 'relaunching' || restartState === 'recovering';
    refs.restartBtn.hidden = !(canRestartLive && (offRecord || restarting)) || failed || needsConsent;
    refs.restartBtn.className = isBusy ? 'restart-live-btn is-busy' : 'restart-live-btn';
    refs.restartBtn.disabled = isBusy;
    refs.unpinBtn.disabled = false;
    if (isBusy) refs.restartBtn.setAttribute('aria-busy', 'true');
    else refs.restartBtn.removeAttribute('aria-busy');
    refs.restartBtn.dataset.tooltip = isBusy ? 'Restarting…' : `Copy won't update as you type. Restarts ${appName}`;
    refs.restartBtn.lastChild.textContent = isBusy ? 'Restarting…' : 'Make live';
    refs.restartBtn.setAttribute('aria-label', isBusy ? `Restarting… ${title}` : `Make live, restarts ${appName}`);

    const labels = getCardTooltipLabels(title, clickThrough);
    refs.ghostBtn.setAttribute('data-tooltip', labels.ghostTip);
    refs.ghostBtn.setAttribute('aria-label', labels.ghostAria);
    if (labels.ghostDesc) refs.ghostBtn.setAttribute('aria-description', labels.ghostDesc);
    else refs.ghostBtn.removeAttribute('aria-description');
    if (restarting) {
      refs.unpinBtn.setAttribute('data-tooltip', failed ? 'Dismiss' : 'Unpin');
      refs.unpinBtn.setAttribute('aria-label', failed ? `Dismiss restart error for ${title}` : `Unpin ${title}`);
      refs.unpinBtn.removeAttribute('aria-description');
    } else {
      refs.unpinBtn.setAttribute('data-tooltip', labels.unpinTip);
      refs.unpinBtn.setAttribute('aria-label', labels.unpinAria);
      if (labels.unpinDesc) refs.unpinBtn.setAttribute('aria-description', labels.unpinDesc);
      else refs.unpinBtn.removeAttribute('aria-description');
    }

    refs.slider.dataset.tooltip = labels.opacityTip;
    refs.slider.setAttribute('aria-label', labels.opacityAria);
    if (labels.opacityDesc) refs.slider.setAttribute('aria-description', labels.opacityDesc);
    else refs.slider.removeAttribute('aria-description');

    if (!state.draggingHwnds.has(hwnd)) {
      refs.slider.value = String(opacity);
      refs.slider.style.setProperty('--val', `${opacityToPercent(opacity)}%`);
      refs.slider.setAttribute('aria-valuetext', sliderValueText(opacity));
      refs.readout.textContent = `${opacity}%`;
    }
  }

  function updateAllCardHotkeys() {
    const listEl = isFlyout ? els.flyoutCardList : els.boardCardList;
    if (!listEl) return;
    for (const child of listEl.children) {
      if (!child._refs || !child._row) continue;
      const labels = getCardTooltipLabels(child._row.title, child._row.clickThrough);
      child._refs.ghostBtn.setAttribute('data-tooltip', labels.ghostTip);
      child._refs.ghostBtn.setAttribute('aria-label', labels.ghostAria);
      if (labels.ghostDesc) child._refs.ghostBtn.setAttribute('aria-description', labels.ghostDesc);
      else child._refs.ghostBtn.removeAttribute('aria-description');
      child._refs.unpinBtn.setAttribute('data-tooltip', labels.unpinTip);
      child._refs.unpinBtn.setAttribute('aria-label', labels.unpinAria);
      if (labels.unpinDesc) child._refs.unpinBtn.setAttribute('aria-description', labels.unpinDesc);
      else child._refs.unpinBtn.removeAttribute('aria-description');

      child._refs.slider.dataset.tooltip = labels.opacityTip;
      child._refs.slider.setAttribute('aria-label', labels.opacityAria);
      if (labels.opacityDesc) child._refs.slider.setAttribute('aria-description', labels.opacityDesc);
      else child._refs.slider.removeAttribute('aria-description');
    }
  }

  let rememberedCardSeq = 0;
  function buildRememberedCard(rule) {
    const titleId = `${isFlyout ? 'flyout' : 'board'}-remembered-title-${++rememberedCardSeq}`;

    const card = document.createElement('div');
    card.className = 'remembered-card';
    card.setAttribute('role', 'listitem');
    card.setAttribute('tabindex', '0');
    card.setAttribute('aria-labelledby', titleId);
    card.setAttribute('aria-keyshortcuts', 'Delete');
    card.dataset.exe = String(rule.exe || '');

    const top = document.createElement('div');
    top.className = 'card-top';

    const badge = document.createElement('span');
    badge.className = 'app-badge';
    badge.setAttribute('aria-hidden', 'true');

    const titleWrap = document.createElement('div');
    titleWrap.className = 'card-title-wrap';
    const titleEl = document.createElement('span');
    titleEl.className = 'card-title';
    titleEl.id = titleId;
    titleWrap.appendChild(titleEl);

    const meta = document.createElement('span');
    meta.className = 'remembered-meta';
    meta.setAttribute('aria-hidden', 'true');

    const actions = document.createElement('div');
    actions.className = 'card-actions';

    const openBtn = document.createElement('button');
    openBtn.type = 'button';
    openBtn.className = 'icon-btn open-app-btn';
    openBtn.dataset.tooltip = 'Open';
    openBtn.appendChild(makeOpenAppIcon());

    const rememberBtn = document.createElement('button');
    rememberBtn.type = 'button';
    rememberBtn.className = 'icon-btn remember-btn';
    rememberBtn.setAttribute('role', 'switch');
    rememberBtn.setAttribute('aria-checked', 'true');
    rememberBtn.dataset.tooltip = 'Remembered · Click to forget';
    rememberBtn.appendChild(makeRememberIcon());

    actions.append(openBtn, rememberBtn);
    top.append(badge, titleWrap, meta, actions);
    card.appendChild(top);

    card._refs = { badge, titleEl, meta, openBtn, rememberBtn };

    const openApp = () => {
      invokeCommand('open_remembered', { exe: card._rule.exe });
    };
    const forget = () => {
      state.lastAction = 'forget';
      invokeCommand('forget_app', { exe: card._rule.exe });
    };
    openBtn.addEventListener('click', openApp);
    rememberBtn.addEventListener('click', forget);
    card.addEventListener('keydown', e => {
      if (e.key === 'Delete') {
        e.preventDefault();
        forget();
      }
    });

    updateRememberedCard(card, rule);
    return card;
  }

  function updateRememberedCard(card, rule) {
    const refs = card._refs;
    const name = ruleName(rule);
    const opacity = clampOpacity(rule.opacity);
    card._rule = {
      exe: String(rule.exe || ''),
      name,
      opacity,
      clickThrough: Boolean(rule.clickThrough),
      offRecord: Boolean(rule.offRecord),
      chromium: Boolean(rule.chromium)
    };
    card.dataset.exe = card._rule.exe;
    setAppBadgeIcon(refs.badge, rule.icon);
    refs.titleEl.textContent = name;
    refs.titleEl.title = card._rule.exe || name;
    refs.meta.textContent = `${opacity}%`;
    refs.openBtn.dataset.tooltip = card._rule.offRecord && card._rule.chromium ? 'Open live' : 'Open';
    refs.openBtn.setAttribute('aria-label', `Open ${name}`);
    refs.rememberBtn.setAttribute('aria-checked', 'true');
    refs.rememberBtn.setAttribute('aria-label', `Remember ${name}`);
  }

  function announceRowDiff(prevRows, nextRows, prevInactive, nextInactive) {
    if (!state.hasLoaded) return;
    const action = state.lastAction;
    state.lastAction = null;
    if (prevRows.length > 0 && nextRows.length === 0) {
      announce(prevRows.length > 1 || action === 'unpin-all' ? 'All windows unpinned' : 'Unpinned');
      return;
    }
    const prevByHwnd = new Map(prevRows.map(r => [Number(r.hwnd), r]));
    const nextByHwnd = new Map(nextRows.map(r => [Number(r.hwnd), r]));
    const added = nextRows.filter(r => !prevByHwnd.has(Number(r.hwnd)));
    if (added.length === 1) {
      announce(`Pinned ${rowTitle(added[0])}`);
      return;
    }
    if (added.length > 1) {
      announce(`Pinned ${added.length} windows`);
      return;
    }
    const removed = prevRows.filter(r => !nextByHwnd.has(Number(r.hwnd)));
    if (removed.length > 0) {
      announce('Unpinned');
      return;
    }
    for (const next of nextRows) {
      const prev = prevByHwnd.get(Number(next.hwnd));
      if (!prev) continue;
      if (Boolean(prev.remembered) !== Boolean(next.remembered)) {
        announce(next.remembered ? 'Remember on' : 'Remember off');
        return;
      }
      if (Boolean(prev.offRecord) !== Boolean(next.offRecord)) {
        announce(next.offRecord ? 'Off-record on' : 'Off-record off');
        return;
      }
      if (Boolean(prev.clickThrough) !== Boolean(next.clickThrough)) {
        announce(next.clickThrough ? 'Click-through on' : 'Click-through off');
        return;
      }
      if ((prev.restartState || null) !== (next.restartState || null) && next.restartState) {
        if (next.restartState === 'closing') announce('Restarting');
        else if (next.restartState === 'relaunching') announce('Relaunching');
        return;
      }
    }
    if (prevInactive.length > nextInactive.length) {
      announce('Remember off');
    }
  }

  function reconcileCardList(listEl, rows, inactive, animate) {
    const existingPinned = new Map();
    const existingRemembered = new Map();
    for (const child of Array.from(listEl.children)) {
      if (child.dataset && child.dataset.hwnd) {
        existingPinned.set(child.dataset.hwnd, child);
      } else if (child.dataset && child.dataset.exe) {
        existingRemembered.set(child.dataset.exe.toLowerCase(), child);
      } else {
        child.remove();
      }
    }

    const activePinnedKeys = new Set();
    let position = 0;
    rows.forEach(row => {
      const key = String(row.hwnd);
      activePinnedKeys.add(key);
      let card = existingPinned.get(key);
      if (card) {
        updateCard(card, row);
      } else {
        card = buildCard(row);
      }
      const currentAtIndex = listEl.children[position];
      if (currentAtIndex !== card) {
        listEl.insertBefore(card, currentAtIndex || null);
        if (animate && !existingPinned.has(key)) {
          card.animate([{ opacity: 0 }, { opacity: 1 }], 140);
        }
      }
      position += 1;
    });

    const activeRememberedKeys = new Set();
    inactive.forEach(rule => {
      const key = String(rule.exe || '').toLowerCase();
      activeRememberedKeys.add(key);
      let card = existingRemembered.get(key);
      if (card) {
        updateRememberedCard(card, rule);
      } else {
        card = buildRememberedCard(rule);
      }
      const currentAtIndex = listEl.children[position];
      if (currentAtIndex !== card) {
        listEl.insertBefore(card, currentAtIndex || null);
      }
      position += 1;
    });

    for (const [key, card] of existingPinned.entries()) {
      if (!activePinnedKeys.has(key)) {
        card.remove();
      }
    }
    for (const [key, card] of existingRemembered.entries()) {
      if (!activeRememberedKeys.has(key)) {
        card.remove();
      }
    }
  }

  let renderVersion = 0;
  async function renderState(rowsInput, rememberedInput) {
    const version = ++renderVersion;
    const list = Array.isArray(rowsInput) ? rowsInput : state.latestRows;
    const remembered = Array.isArray(rememberedInput) ? rememberedInput : state.latestRemembered;
    state.latestRows = list;
    state.latestRemembered = remembered;
    const inactive = getInactiveRemembered(list, remembered);
    const count = list.length;
    const isEmpty = count === 0;
    const listEmpty = isEmpty && inactive.length === 0;

    const panel = isFlyout ? els.viewFlyout : els.viewBoard;
    const label = isFlyout ? els.flyoutCountLabel : els.boardCount;
    const cards = isFlyout ? els.flyoutCardList : els.boardCardList;
    const peek = isFlyout ? els.flyoutPeekBtn : els.boardPeekBtn;
    const unpin = isFlyout ? els.flyoutUnpinAll : els.boardUnpinAll;
    const animate = version > 1 && !reducedMotion.matches && document.hasFocus() && !panel.hidden;
    if (animate && count < state.rows.length) {
      const kept = new Set(list.map(row => String(row.hwnd)));
      const removed = Array.from(cards.children).filter(
        card => card.dataset.hwnd && !kept.has(card.dataset.hwnd)
      );
      if (removed.length > 0) {
        hideTooltip();
        await Promise.all(
          removed.map(card => card.animate([{ opacity: 1 }, { opacity: 0 }], 140).finished.catch(() => {}))
        );
        // A newer pin event owns the list if it arrived during the fade.
        if (version !== renderVersion) return;
      }
    }
    const activeHwnds = new Set(list.map(row => Number(row.hwnd)));
    for (const hwnd of Array.from(state.draggingHwnds)) {
      if (!activeHwnds.has(hwnd)) state.draggingHwnds.delete(hwnd);
    }
    for (const hwnd of Array.from(state.opacityPending.keys())) {
      if (!activeHwnds.has(hwnd)) state.opacityPending.delete(hwnd);
    }
    const prevRows = state.rows;
    const prevInactive = state.inactiveRemembered;
    const focusedCard = document.activeElement && document.activeElement.closest('.pinned-card, .remembered-card');
    const focusedIndex = focusedCard && focusedCard.parentElement === cards
      ? Array.from(cards.children).indexOf(focusedCard)
      : -1;
    const focusedHwnd = focusedCard ? focusedCard.dataset.hwnd || null : null;
    const focusedExe = focusedCard ? (focusedCard.dataset.exe || '').toLowerCase() || null : null;
    const resized =
      prevRows.length !== count ||
      prevInactive.length !== inactive.length ||
      lastHeight === 0 ||
      version === 1;
    state.rows = list;
    state.remembered = remembered;
    state.inactiveRemembered = inactive;
    panel.classList.toggle('empty', isEmpty);
    if (isEmpty) {
      label.textContent = '';
      label.setAttribute('aria-label', document.title || 'PinGleam');
    } else {
      label.removeAttribute('aria-label');
      label.textContent = `${count} pinned`;
    }
    els.hint.hidden = !isEmpty || !els.hint.textContent;
    peek.hidden = isEmpty;
    unpin.hidden = isEmpty;
    if (isEmpty && state.peeking) setPeekingUi(false);
    if (!isFlyout) unpin.parentElement.hidden = isEmpty;
    cards.hidden = listEmpty;
    reconcileCardList(cards, list, inactive, animate);
    const lostPinnedFocus = focusedHwnd && !list.some(r => String(r.hwnd) === focusedHwnd);
    const lostRememberedFocus = focusedExe && !inactive.some(r => String(r.exe || '').toLowerCase() === focusedExe);
    if (lostPinnedFocus || lostRememberedFocus) {
      if (cards.children.length > 0) {
        const target = cards.children[Math.min(focusedIndex, cards.children.length - 1)];
        target.focus();
      } else {
        (isFlyout ? els.flyoutPickBtn : els.boardPickBtn).focus();
      }
    }
    if (!panel.hidden) announceRowDiff(prevRows, list, prevInactive, inactive);
    state.hasLoaded = true;
    if (resized) fitPanel();
    positionTooltip();
  }

  // Header, actions and footer have intrinsic heights. The list can shrink
  // but never grows past its content, even in a previously taller window.
  let lastHeight = 0;
  function fitPanel() {
    const panel = !shortcutsView.hidden ? shortcutsView : state.showingOnboarding ? els.viewOnboarding : isFlyout ? els.viewFlyout : els.viewBoard;
    let content = 0;
    for (const child of panel.children) {
      if (child.hidden) continue;
      const style = getComputedStyle(child);
      content += Math.max(child.offsetHeight, child.scrollHeight)
        + parseFloat(style.marginTop) + parseFloat(style.marginBottom);
    }
    content = Math.ceil(content);
    if (content > 0 && content !== lastHeight) {
      lastHeight = content;
      invokeCommand('fit_panel', { content });
    }
  }

  // A single viewport-level tooltip escapes both stacking contexts and
  // scrolling list clips. Position after measuring the wrapped text.
  let anchor;
  function hideTooltip() {
    anchor = null;
    els.tooltip.hidden = true;
  }

  function positionTooltip() {
    if (!anchor) return;
    if (!anchor.isConnected || !anchor.offsetWidth) return hideTooltip();
    const tip = els.tooltip;
    tip.hidden = false;
    tip.textContent = anchor.dataset.tooltip;
    const { width, height } = tip.getBoundingClientRect();
    const rect = anchor.getBoundingClientRect();
    const gap = 6;
    const inset = 8;
    const above = rect.top - gap - height;
    const below = rect.bottom + gap;
    const maxY = innerHeight - inset - height;
    const preferBelow = anchor.dataset.tooltipPos === 'below';
    const y = (preferBelow && below <= maxY) || above < inset ? below : above;
    const x = rect.left + (rect.width - width) / 2;
    tip.style.left = Math.max(inset, Math.min(x, innerWidth - inset - width)) + 'px';
    tip.style.top = Math.max(inset, Math.min(y, maxY)) + 'px';
  }

  function bindTooltips() {
    function show(event) {
      anchor = event.target.closest('[data-tooltip]');
      if (!anchor) return hideTooltip();
      positionTooltip();
    }
    document.addEventListener('pointerover', show);
    document.addEventListener('focusin', event => {
      if (event.target.matches(':focus-visible')) show(event);
    });
    document.addEventListener('pointerout', event => {
      if (anchor && !anchor.contains(event.relatedTarget)) hideTooltip();
    });
    document.addEventListener('focusout', hideTooltip);
    document.addEventListener('pointerdown', hideTooltip);
    document.addEventListener('scroll', hideTooltip, true);
    window.addEventListener('resize', positionTooltip);
    window.addEventListener('blur', hideTooltip);
  }

  const shortcutsView = document.getElementById('view-shortcuts');
  const shortcutsButton = document.getElementById('board-shortcuts-btn');
  const editor = document.getElementById('shortcut-editor');
  const shortcutRows = document.getElementById('shortcut-rows');
  const help = document.getElementById('shortcut-help');
  const changeButton = document.getElementById('ob-change');
  const icon = d => createSvg(16, 16, '0 0 24 24', [{ tag: 'path', attrs: { d } }]);
  const shortcuts = [
    ['picker', 'Pick a window', () => icon('M3 9V4h5m8 0h5v5m0 6v5h-5M8 20H3v-5M9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0')],
    ['pin', 'Pin in front', () => icon('M8 3h8m-7 0-1 8-3 3v1h14v-1l-3-3-1-8m-3 12v6')],
    ['unpin', 'Unpin', makeUnpinIcon],
    ['increase', 'Opacity up', () => icon('M12 20V4m-7 7 7-7 7 7')],
    ['decrease', 'Opacity down', () => icon('M12 4v16m-7-7 7 7 7-7')],
    ['toggle', 'Click-through', makeGhostIcon],
    ['peek', 'Peek (hold)', () => icon('M2 12Q12-3 22 12 12 27 2 12ZM9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0')],
    ['unpinAll', 'Unpin all', () => icon('M3 7V3h14M3 10h10v10H3ZM6 13l4 4m0-4-4 4M18 7h3v10h-3')]
  ];
  const defaultHelp = 'Choose a shortcut to change it';
  let recording = null;
  let saving = false;
  let defaults;

  function feedback(text, error = false) {
    help.textContent = text;
    help.classList.toggle('error', error);
    fitPanel();
  }

  function showKeys() {
    for (const keys of shortcutRows.querySelectorAll('.shortcut-keys')) {
      const { action, label } = keys.dataset;
      const value = state.hotkeys?.[action] || '';
      const listening = keys === recording;
      if (keys.tagName === 'BUTTON') {
        keys.setAttribute('aria-pressed', String(listening));
        keys.setAttribute('aria-label', `${label} shortcut, ${listening ? 'Press keys…' : value.replaceAll('+', ' ') || 'None'}`);
      }
      keys.textContent = listening ? 'Press keys…' : value ? '' : 'None';
      if (!listening && value) {
        for (const part of value.split('+')) {
          const cap = document.createElement('kbd');
          cap.textContent = part;
          if (keys.childElementCount) keys.append(' ');
          keys.append(cap);
        }
      }
    }
  }

  function stopRecording() {
    if (!recording) return;
    recording = null;
    invokeCommand('resume_hotkeys');
    showKeys();
    feedback(defaultHelp);
  }

  async function startRecording(button) {
    if (saving || recording === button) return;
    stopRecording();
    recording = button;
    showKeys();
    feedback(button.dataset.action === 'unpinAll' ? 'Ctrl, Alt or Win + key · Esc cancels' : 'Ctrl, Alt or Win + key · Del clears · Esc cancels');
    try {
      await tauriInvoke('pause_hotkeys');
    } catch (err) {
      if (recording !== button) return;
      stopRecording();
      feedback(errorMessage(err), true);
    }
  }

  async function saveShortcut(action, accelerator) {
    if (saving) return;
    saving = true;
    stopRecording();
    try {
      const raw = action ? await tauriInvoke('set_hotkey', { action, accelerator })
                         : await tauriInvoke('reset_hotkeys');
      updateHotkeys(raw);
      const label = shortcuts.find(([id]) => id === action)?.[1];
      feedback(action ? `${label} · ${state.hotkeys[action] || 'None'}` : 'Shortcuts reset');
    } catch (err) {
      feedback(errorMessage(err), true);
    } finally {
      saving = false;
    }
  }

  function recordKey(e) {
    if (!recording) return;
    if (e.key === 'Tab' && !e.ctrlKey && !e.altKey && !e.metaKey) {
      stopRecording();
      return;
    }
    e.preventDefault();
    e.stopPropagation();
    if (e.repeat || ['Control', 'Alt', 'AltGraph', 'Shift', 'Meta'].includes(e.key)) return;
    if (e.key === 'Escape') return stopRecording();
    const mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Win'].filter(Boolean);
    const clear = !mods.length && (e.key === 'Backspace' || e.key === 'Delete');
    const key = e.code.replace(/^(Key|Digit)([A-Z0-9])$/, '$2');
    saveShortcut(recording.dataset.action, clear ? null : [...mods, key].join('+'));
  }

  function buildEditor(editable) {
    stopRecording();
    shortcutRows.replaceChildren();
    document.getElementById('shortcut-tools').hidden = !editable;
    for (const [action, label, makeIcon] of shortcuts) {
      const row = document.createElement('div');
      row.className = 'shortcut-row';
      const name = document.createElement('span');
      name.className = 'shortcut-label';
      name.append(makeIcon(), label);
      const keys = document.createElement(editable ? 'button' : 'span');
      keys.className = 'shortcut-keys';
      keys.dataset.action = action;
      keys.dataset.label = label;
      row.append(name, keys);
      if (editable) {
        keys.setAttribute('aria-describedby', help.id);
        keys.addEventListener('click', () => startRecording(keys));
        keys.addEventListener('blur', stopRecording);
        const reset = document.createElement('button');
        reset.className = 'icon-btn shortcut-reset';
        reset.dataset.tooltip = `Reset ${label}`;
        reset.setAttribute('aria-label', reset.dataset.tooltip);
        reset.append(icon('M4 4v6h6M4 10a8 8 0 1 1 1 7'));
        reset.addEventListener('click', () => {
          if (defaults?.[action]) saveShortcut(action, defaults[action]);
        });
        row.append(reset);
      }
      shortcutRows.append(row);
    }
    showKeys();
    feedback(defaultHelp);
  }

  function openSettings() {
    if (state.showingOnboarding) {
      renderOnboardingStep(4);
      changeButton.click();
      return;
    }
    els.viewBoard.hidden = true;
    shortcutsView.hidden = false;
    shortcutsView.append(editor);
    editor.hidden = false;
    buildEditor(true);
    shortcutRows.querySelector('button').focus();
  }

  function closeSettings() {
    stopRecording();
    shortcutsView.hidden = true;
    els.viewBoard.hidden = false;
    fitPanel();
    shortcutsButton.focus();
  }

  function updateHotkeys(raw) {
    defaults = raw?.defaults;
    state.hotkeys = normalizeHotkeys(raw);
    applyHotkeysToChrome();
    showKeys();
    positionTooltip();
    fitPanel();
  }

  /* ------------------------------------------------------------------------
     First-Run Onboarding (Main View Only, Shown Once)
     ------------------------------------------------------------------------ */
  const ONBOARDING_TITLES = {
    1: 'Pick any window',
    2: 'Fade & click through',
    3: 'Unpin anytime',
    4: 'Shortcuts'
  };

  function renderOnboardingStep(step) {
    const clamped = Math.max(1, Math.min(4, Number(step) || 1));
    state.onboardingStep = clamped;
    els.obStage.setAttribute('data-step', String(clamped));
    els.obStepPill.textContent = `${clamped} / 4`;
    els.obTitle.textContent = ONBOARDING_TITLES[clamped];
    stopRecording();
    const preview = clamped === 4;
    els.obStage.hidden = preview;
    els.obHint.hidden = preview;
    changeButton.hidden = !preview;
    els.obNext.textContent = preview ? 'Keep these' : 'Next';
    editor.hidden = !preview;
    if (preview) {
      els.obNext.parentElement.before(editor);
      buildEditor(false);
    }

    const hk = state.hotkeys;
    const shortcuts = hk && [hk.picker, formatKeyPair(hk.increase, hk.decrease), hk.unpinAll];
    els.obHint.textContent = shortcuts?.[clamped - 1]?.replaceAll('+', ' ') || '';
    els.obDots.forEach(dot => {
      dot.setAttribute('aria-current', Number(dot.dataset.step) === clamped ? 'step' : 'false');
    });
    if (state.hotkeys) fitPanel();
  }

  function finishOnboarding() {
    stopRecording();
    storageSet(STORAGE_ONBOARDING, '1');
    state.showingOnboarding = false;
    els.viewOnboarding.hidden = true;
    els.viewBoard.hidden = false;
    fitPanel();
    els.boardPickBtn.focus();
  }

  /* ------------------------------------------------------------------------
     Window Actions
     ------------------------------------------------------------------------ */
  function hideMainWindow() {
    if (tauriWindow && typeof tauriWindow.hide === 'function') {
      tauriWindow.hide().catch(() => {});
    }
  }

  function startPicker() {
    invokeCommand('start_picker');
  }

  function setPeekingUi(active) {
    state.peeking = Boolean(active);
    for (const button of [els.boardPeekBtn, els.flyoutPeekBtn]) {
      button.setAttribute('aria-pressed', String(state.peeking));
    }
  }

  function startPeek() {
    if (state.rows.length === 0 || state.peeking) return;
    setPeekingUi(true);
    invokeCommand('set_peek', { on: true });
  }

  function endPeek() {
    if (!state.peeking) return;
    setPeekingUi(false);
    invokeCommand('set_peek', { on: false }, { silent: true });
  }

  function bindPeekButton(button) {
    button.addEventListener('pointerdown', e => {
      if (e.button !== 0) return;
      if (typeof button.setPointerCapture === 'function') {
        try { button.setPointerCapture(e.pointerId); } catch {}
      }
      startPeek();
    });
    button.addEventListener('pointerup', endPeek);
    button.addEventListener('pointercancel', endPeek);
    button.addEventListener('lostpointercapture', endPeek);
    button.addEventListener('blur', endPeek);
    button.addEventListener('keydown', e => {
      if ((e.key === ' ' || e.key === 'Enter') && !e.repeat) {
        e.preventDefault();
        startPeek();
      }
    });
    button.addEventListener('keyup', e => {
      if (e.key === ' ' || e.key === 'Enter') {
        e.preventDefault();
        endPeek();
      }
    });
  }

  function unpinAll() {
    if (state.rows.length === 0) return;
    state.lastAction = 'unpin-all';
    invokeCommand('unpin_all');
  }

  async function expandFromFlyout() {
    await invokeCommand('open_main');
    await invokeCommand('hide_flyout', undefined, { silent: true });
  }

  /* ------------------------------------------------------------------------
     Event Wiring & Initialization
     ------------------------------------------------------------------------ */
  function bindEvents() {
    shortcutsButton.addEventListener('click', openSettings);
    document.getElementById('shortcuts-back').addEventListener('click', closeSettings);
    document.getElementById('reset-all').addEventListener('click', () => saveShortcut());
    changeButton.addEventListener('click', () => {
      changeButton.hidden = true;
      els.obNext.textContent = 'Done';
      buildEditor(true);
      shortcutRows.querySelector('button').focus();
    });
    window.addEventListener('keydown', recordKey, true);
    window.addEventListener('blur', stopRecording);
    window.addEventListener('pagehide', stopRecording);
    els.boardThemeBtn.addEventListener('click', toggleTheme);
    els.boardHideBtn.addEventListener('click', hideMainWindow);
    els.boardPickBtn.addEventListener('click', startPicker);
    bindTooltips();
    els.boardUnpinAll.addEventListener('click', unpinAll);
    els.boardSupport.addEventListener('click', () => invokeCommand('open_support'));
    bindPeekButton(els.boardPeekBtn);

    // Only the focused main window can record shortcuts. Both WebViews stay
    // loaded, so send the destination before bringing the board forward.
    const navigation = new BroadcastChannel('pingleam.navigation');
    if (isFlyout) {
      document.getElementById('flyout-shortcuts-btn').addEventListener('click', () => {
        navigation.postMessage('shortcuts');
        expandFromFlyout();
      });
    } else {
      navigation.onmessage = event => {
        if (event.data === 'shortcuts') openSettings();
      };
    }
    els.flyoutOpenBoard.addEventListener('click', expandFromFlyout);
    els.flyoutPickBtn.addEventListener('click', startPicker);
    els.flyoutUnpinAll.addEventListener('click', unpinAll);
    bindPeekButton(els.flyoutPeekBtn);

    els.obSkip.addEventListener('click', finishOnboarding);
    els.obNext.addEventListener('click', () => {
      if (state.onboardingStep < 4) {
        renderOnboardingStep(state.onboardingStep + 1);
      } else {
        finishOnboarding();
      }
    });
    els.obDots.forEach(dot => {
      dot.addEventListener('click', () => renderOnboardingStep(Number(dot.dataset.step)));
    });

    els.toastClose.addEventListener('click', hideToast);

    window.addEventListener('keydown', e => {
      if (state.showingOnboarding) {
        if (e.key === 'ArrowRight') {
          e.preventDefault();
          renderOnboardingStep(Math.min(4, state.onboardingStep + 1));
        } else if (e.key === 'ArrowLeft') {
          e.preventDefault();
          renderOnboardingStep(Math.max(1, state.onboardingStep - 1));
        } else if (e.key === 'Escape') {
          e.preventDefault();
          finishOnboarding();
        }
        return;
      }

      if (e.key === 'Escape') {
        e.preventDefault();
        if (!shortcutsView.hidden) {
          closeSettings();
        } else if (isFlyout) {
          invokeCommand('hide_flyout', undefined, { silent: true });
        } else {
          hideMainWindow();
        }
      }
    });

    window.addEventListener('blur', endPeek);
    if (isFlyout) {
      window.addEventListener('blur', () => {
        invokeCommand('hide_flyout', undefined, { silent: true });
      });
    }

    systemLight.addEventListener('change', () => applyTheme(preferredTheme, false));
    forcedColors.addEventListener('change', () => updateMaterial());
    window.addEventListener('focus', () => {
      updateMaterial();
      lastHeight = 0;
      fitPanel();
    });

    window.addEventListener('storage', e => {
      if (e.key === STORAGE_THEME) {
        applyTheme(e.newValue, false);
      }
    });
  }

  async function initTauri() {
    let loading = true;
    let latestRows;
    let latestRemembered;
    let latestHotkeys;
    if (tauriListen) {
      try {
        await tauriListen('hotkeys-changed', event => {
          if (loading) latestHotkeys = event.payload;
          else updateHotkeys(event.payload);
        });
        await tauriListen('shortcut-recorded', event => {
          if (recording) saveShortcut(recording.dataset.action, event.payload);
        });
        await tauriListen('recorder-ended', stopRecording);
      } catch {
        // The command response also updates the editing window.
      }

      try {
        await tauriListen('pins-changed', event => {
          const next = Array.isArray(event.payload) ? event.payload : [];
          // A slow startup snapshot must not turn a stopped host back on.
          if (loading) latestRows = next;
          else {
            state.latestRows = next;
            renderState(state.latestRows, state.latestRemembered);
          }
        });
      } catch {
        // Ignore if event permission is unavailable.
      }

      try {
        await tauriListen('remembered-changed', event => {
          const next = Array.isArray(event.payload) ? event.payload : [];
          if (loading) latestRemembered = next;
          else {
            state.latestRemembered = next;
            renderState(state.latestRows, state.latestRemembered);
          }
        });
      } catch {
        // Ignore if event permission is unavailable.
      }

      try {
        await tauriListen('pin-error', event => {
          showToast(event && event.payload ? String(event.payload) : 'Pin operation failed.');
        });
      } catch {
        // Ignore if event permission is unavailable.
      }

      try {
        await tauriListen('material-changed', event => {
          els.root.classList.toggle('acrylic', !forcedColors.matches && event && event.payload === true);
        });
      } catch {
        // Ignore if event permission is unavailable.
      }

      try {
        await tauriListen('peek-changed', event => {
          setPeekingUi(Boolean(event && event.payload));
        });
      } catch {
        // Ignore if event permission is unavailable.
      }
    }

    const [rows, remembered, hotkeysRaw, productName] = await Promise.all([
      invokeCommand('list_pinned', undefined, { silent: true }),
      invokeCommand('list_remembered', undefined, { silent: true }),
      invokeCommand('get_hotkeys', undefined, { silent: true }),
      invokeCommand('product_name', undefined, { silent: true })
    ]);

    if (typeof productName === 'string' && productName.trim() && productName.trim() !== 'Pinner') {
      const name = productName.trim();
      document.title = name;
    }

    updateHotkeys(latestHotkeys ?? hotkeysRaw);
    state.latestRows = latestRows ?? rows ?? [];
    state.latestRemembered = latestRemembered ?? remembered ?? [];
    loading = false;
    renderState(state.latestRows, state.latestRemembered);
  }

  function init() {
    const themeParam = params.get('theme');
    const savedTheme = storageGet(STORAGE_THEME);
    if (themeParam === 'light' || themeParam === 'dark') {
      applyTheme(themeParam, false);
    } else if (savedTheme === 'light' || savedTheme === 'dark') {
      applyTheme(savedTheme, false);
    } else {
      applyTheme(null, false);
    }

    if (isFlyout) {
      els.viewBoard.hidden = true;
      els.viewOnboarding.hidden = true;
      els.viewFlyout.hidden = false;
    } else {
      els.viewFlyout.hidden = true;
      const done = storageGet(STORAGE_ONBOARDING) === '1';
      if (!done) {
        state.showingOnboarding = true;
        els.viewBoard.hidden = true;
        els.viewOnboarding.hidden = false;
        renderOnboardingStep(1);
      } else {
        els.viewOnboarding.hidden = true;
        els.viewBoard.hidden = false;
      }
    }

    bindEvents();
    initTauri();
  }

  init();
})();
