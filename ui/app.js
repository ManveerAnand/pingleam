(() => {
  'use strict';

  const STORAGE_THEME = 'pingleam.theme';
  const STORAGE_ONBOARDING = 'pingleam.onboardingDone';
  const MIN_OPACITY = 15;
  const MAX_OPACITY = 100;
  const TOAST_MS = 4500;

  const SVG_NS = 'http://www.w3.org/2000/svg';

  const params = new URLSearchParams(window.location.search);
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
    hotkeys: null,
    onboardingStep: 1,
    showingOnboarding: false,
    toastTimer: 0,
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
    brandName: document.getElementById('brand-name'),
    obBrandName: document.getElementById('ob-brand-name'),
    boardCount: document.getElementById('board-count'),
    boardThemeBtn: document.getElementById('board-theme-btn'),
    boardHideBtn: document.getElementById('board-hide-btn'),
    boardPrimarySlot: document.getElementById('board-primary-slot'),
    boardPickBtn: document.getElementById('board-pick-btn'),
    boardPickKbd: document.getElementById('board-pick-kbd'),
    boardCardList: document.getElementById('board-card-list'),
    boardEmptyState: document.getElementById('board-empty-state'),
    emptyPickBtn: document.getElementById('empty-pick-btn'),
    emptyPickKbd: document.getElementById('empty-pick-kbd'),
    boardUnpinAll: document.getElementById('board-unpin-all'),
    boardUnpinAllKbd: document.getElementById('board-unpin-all-kbd'),
    flyoutCountLabel: document.getElementById('flyout-count-label'),
    flyoutOpenBoard: document.getElementById('flyout-open-board'),
    flyoutCardList: document.getElementById('flyout-card-list'),
    flyoutPickBtn: document.getElementById('flyout-pick-btn'),
    flyoutUnpinAll: document.getElementById('flyout-unpin-all'),
    obStage: document.getElementById('ob-stage'),
    obStepPill: document.getElementById('ob-step-pill'),
    obTitle: document.getElementById('ob-title'),
    obKeycapSlot: document.getElementById('ob-keycap-slot'),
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
    if (!els.srStatus) return;
    els.srStatus.textContent = '';
    requestAnimationFrame(() => {
      els.srStatus.textContent = message;
    });
  }

  function effectiveTheme() {
    const explicit = els.root.getAttribute('data-theme');
    if (explicit === 'light' || explicit === 'dark') return explicit;
    if (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches) {
      return 'light';
    }
    return 'dark';
  }

  function applyTheme(theme, persist) {
    if (theme === 'light' || theme === 'dark') {
      els.root.setAttribute('data-theme', theme);
      if (persist) storageSet(STORAGE_THEME, theme);
    } else {
      els.root.removeAttribute('data-theme');
    }
    updateThemeButtonState();
  }

  function updateThemeButtonState() {
    if (!els.boardThemeBtn) return;
    const current = effectiveTheme();
    const next = current === 'dark' ? 'light' : 'dark';
    els.boardThemeBtn.setAttribute('aria-label', `Switch to ${next} theme`);
    els.boardThemeBtn.setAttribute('data-tooltip', next === 'light' ? 'Light glass' : 'Dark glass');
  }

  function toggleTheme() {
    const next = effectiveTheme() === 'dark' ? 'light' : 'dark';
    applyTheme(next, true);
    announce(`Switched to ${next} Orchid glass`);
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
      opacityUp: formatKey(raw.opacityUp || raw.increase || ''),
      opacityDown: formatKey(raw.opacityDown || raw.decrease || ''),
      clickThrough: formatKey(raw.clickThrough || raw.toggle || ''),
      unpinAll: formatKey(raw.unpinAll || '')
    };
  }

  function applyHotkeysToChrome() {
    const hk = state.hotkeys;
    const pickKey = hk ? (hk.picker || hk.pin) : '';
    const unpinAllKey = hk ? hk.unpinAll : '';

    els.boardPickKbd.textContent = pickKey;
    els.emptyPickKbd.textContent = pickKey;
    els.boardUnpinAllKbd.textContent = unpinAllKey;

    els.flyoutPickBtn.title = pickKey ? `Pick a window (${pickKey})` : 'Pick a window';
    els.flyoutUnpinAll.title = unpinAllKey ? `Unpin all (${unpinAllKey})` : 'Unpin all';

    if (state.showingOnboarding) {
      renderOnboardingStep(state.onboardingStep);
    }

    // Update tooltips on already-rendered cards without rebuilding DOM.
    updateAllCardHotkeys();
  }

  function getCardTooltipLabels(title, clickThrough) {
    const hk = state.hotkeys;
    const toggleKey = hk ? hk.clickThrough : '';
    const unpinKey = hk ? hk.unpin : '';
    const opacityKeys = hk ? formatKeyPair(hk.opacityUp, hk.opacityDown) : '';

    const ghostBase = clickThrough ? 'Click-through on' : 'Click-through';
    const ghostTip = toggleKey ? `${ghostBase} · ${toggleKey}` : ghostBase;
    const ghostAria = toggleKey
      ? `${ghostBase} for ${title} (${toggleKey})`
      : `${ghostBase} for ${title}`;

    const unpinTip = unpinKey ? `Unpin · ${unpinKey}` : 'Unpin';
    const unpinAria = unpinKey
      ? `Unpin ${title} (${unpinKey})`
      : `Unpin ${title}`;

    const opacityTip = opacityKeys ? `Opacity · ${opacityKeys}` : 'Opacity';
    const opacityAria = opacityKeys
      ? `Opacity for ${title} (${opacityKeys})`
      : `Opacity for ${title}`;

    return { ghostTip, ghostAria, unpinTip, unpinAria, opacityTip, opacityAria };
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

  function makeOpacityIcon() {
    return createSvg(14, 14, '0 0 24 24', [
      { tag: 'circle', attrs: { cx: 12, cy: 12, r: 8 } },
      { tag: 'path', attrs: { d: 'M12 4a8 8 0 0 1 0 16V4Z', fill: 'currentColor', stroke: 'none' } }
    ], { strokeWidth: 1.8 });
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
    const title = (row.title && row.title.trim()) ? row.title.trim() : (row.exe || 'Window');
    const opacity = clampOpacity(row.opacity);
    const clickThrough = Boolean(row.clickThrough);

    const card = document.createElement('article');
    card.className = 'pinned-card';
    card.setAttribute('role', 'listitem');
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
    titleWrap.appendChild(titleEl);

    const actions = document.createElement('div');
    actions.className = 'card-actions';

    const ghostBtn = document.createElement('button');
    ghostBtn.type = 'button';
    ghostBtn.className = 'icon-btn ghost-btn';
    ghostBtn.appendChild(makeGhostIcon());

    const unpinBtn = document.createElement('button');
    unpinBtn.type = 'button';
    unpinBtn.className = 'icon-btn unpin-btn';
    unpinBtn.appendChild(makeUnpinIcon());

    actions.append(ghostBtn, unpinBtn);
    top.append(badge, titleWrap, actions);

    const sliderRow = document.createElement('div');
    sliderRow.className = 'card-slider-row';

    const sliderIcon = document.createElement('span');
    sliderIcon.className = 'slider-icon';
    sliderIcon.appendChild(makeOpacityIcon());

    const slider = document.createElement('input');
    slider.type = 'range';
    slider.className = 'opacity-slider';
    slider.min = String(MIN_OPACITY);
    slider.max = String(MAX_OPACITY);
    slider.step = '1';

    const readout = document.createElement('span');
    readout.className = 'opacity-value';

    sliderRow.append(sliderIcon, slider, readout);
    card.append(top, sliderRow);

    card._refs = { badge, titleEl, ghostBtn, unpinBtn, sliderIcon, slider, readout };
    card._row = { hwnd, title, clickThrough, opacity };

    ghostBtn.addEventListener('click', () => {
      invokeCommand('toggle_click_through', { hwnd });
    });

    unpinBtn.addEventListener('click', () => {
      invokeCommand('unpin', { hwnd });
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

    slider.addEventListener('input', () => {
      const val = clampOpacity(slider.value);
      slider.style.setProperty('--val', `${opacityToPercent(val)}%`);
      slider.setAttribute('aria-valuetext', `${val}%`);
      readout.textContent = `${val}%`;
      card._row.opacity = val;
      sendOpacity(hwnd, val);
    });

    updateCard(card, row);
    return card;
  }

  function updateCard(card, row) {
    const refs = card._refs;
    const hwnd = Number(row.hwnd);
    const title = (row.title && row.title.trim()) ? row.title.trim() : (row.exe || 'Window');
    const opacity = clampOpacity(row.opacity);
    const clickThrough = Boolean(row.clickThrough);

    card._row = { hwnd, title, clickThrough, opacity };
    card.classList.toggle('is-ghost', clickThrough);

    setAppBadgeIcon(refs.badge, row.icon);

    refs.titleEl.textContent = title;
    refs.titleEl.title = row.exe && row.title && row.title !== row.exe
      ? `${row.title} (${row.exe})`
      : title;

    refs.ghostBtn.setAttribute('aria-pressed', clickThrough ? 'true' : 'false');

    const labels = getCardTooltipLabels(title, clickThrough);
    refs.ghostBtn.setAttribute('data-tooltip', labels.ghostTip);
    refs.ghostBtn.setAttribute('aria-label', labels.ghostAria);
    refs.unpinBtn.setAttribute('data-tooltip', labels.unpinTip);
    refs.unpinBtn.setAttribute('aria-label', labels.unpinAria);
    refs.sliderIcon.title = labels.opacityTip;
    refs.slider.title = labels.opacityTip;
    refs.slider.setAttribute('aria-label', labels.opacityAria);

    if (!state.draggingHwnds.has(hwnd)) {
      refs.slider.value = String(opacity);
      refs.slider.style.setProperty('--val', `${opacityToPercent(opacity)}%`);
      refs.slider.setAttribute('aria-valuetext', `${opacity}%`);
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
      child._refs.unpinBtn.setAttribute('data-tooltip', labels.unpinTip);
      child._refs.unpinBtn.setAttribute('aria-label', labels.unpinAria);
      child._refs.sliderIcon.title = labels.opacityTip;
      child._refs.slider.title = labels.opacityTip;
      child._refs.slider.setAttribute('aria-label', labels.opacityAria);
    }
  }

  function reconcileCardList(listEl, rows) {
    const existing = new Map();
    for (const child of Array.from(listEl.children)) {
      if (child.dataset && child.dataset.hwnd) {
        existing.set(child.dataset.hwnd, child);
      } else {
        child.remove();
      }
    }

    const activeKeys = new Set();
    rows.forEach((row, index) => {
      const key = String(row.hwnd);
      activeKeys.add(key);
      let card = existing.get(key);
      if (card) {
        updateCard(card, row);
      } else {
        card = buildCard(row);
      }
      const currentAtIndex = listEl.children[index];
      if (currentAtIndex !== card) {
        listEl.insertBefore(card, currentAtIndex || null);
      }
    });

    for (const [key, card] of existing.entries()) {
      if (!activeKeys.has(key)) {
        card.remove();
      }
    }
  }

  function renderRows(rows) {
    const list = Array.isArray(rows) ? rows : [];
    state.rows = list;
    const count = list.length;
    const isEmpty = count === 0;

    if (isFlyout) {
      els.flyoutCountLabel.textContent = isEmpty ? 'No pins' : `${count} pinned`;
      els.flyoutUnpinAll.disabled = isEmpty;

      if (isEmpty) {
        els.flyoutCardList.replaceChildren();
        const emptyMsg = document.createElement('div');
        emptyMsg.className = 'flyout-empty-inline';
        emptyMsg.textContent = 'No pinned windows';
        els.flyoutCardList.appendChild(emptyMsg);
      } else {
        reconcileCardList(els.flyoutCardList, list);
      }
      return;
    }

    els.boardCount.textContent = count === 1 ? '1 PIN' : `${count} PINS`;
    els.boardUnpinAll.disabled = isEmpty;
    els.boardPrimarySlot.hidden = isEmpty;
    els.boardCardList.hidden = isEmpty;
    els.boardEmptyState.hidden = !isEmpty;

    reconcileCardList(els.boardCardList, list);
  }

  /* ------------------------------------------------------------------------
     First-Run 3-Step Onboarding (Main View Only, Shown Once)
     ------------------------------------------------------------------------ */
  function onboardingKeycapsFor(step) {
    const hk = state.hotkeys;
    if (!hk) return [];
    if (step === 1) {
      const keys = [];
      if (hk.picker) keys.push(hk.picker);
      if (hk.pin && hk.pin !== hk.picker) keys.push(hk.pin);
      return keys;
    }
    if (step === 2) {
      const keys = [];
      const opacityPair = formatKeyPair(hk.opacityUp, hk.opacityDown);
      if (opacityPair) keys.push(opacityPair);
      if (hk.clickThrough) keys.push(hk.clickThrough);
      return keys;
    }
    const keys = [];
    if (hk.unpin) keys.push(hk.unpin);
    if (hk.unpinAll) keys.push(hk.unpinAll);
    return keys;
  }

  const ONBOARDING_TITLES = {
    1: 'Pick any window',
    2: 'Fade & click through',
    3: 'Unpin anytime'
  };

  function renderOnboardingStep(step) {
    const clamped = Math.max(1, Math.min(3, Number(step) || 1));
    state.onboardingStep = clamped;
    els.obStage.setAttribute('data-step', String(clamped));
    els.obStepPill.textContent = `${clamped} / 3`;
    els.obTitle.textContent = ONBOARDING_TITLES[clamped];
    els.obNext.textContent = clamped === 3 ? 'Start' : 'Next';

    els.obKeycapSlot.replaceChildren();
    for (const label of onboardingKeycapsFor(clamped)) {
      const kbd = document.createElement('kbd');
      kbd.className = 'keycap';
      kbd.textContent = label;
      els.obKeycapSlot.appendChild(kbd);
    }

    els.obDots.forEach(dot => {
      dot.setAttribute('aria-selected', String(Number(dot.dataset.step) === clamped));
    });
  }

  function finishOnboarding() {
    storageSet(STORAGE_ONBOARDING, '1');
    state.showingOnboarding = false;
    els.viewOnboarding.hidden = true;
    els.viewBoard.hidden = false;
    const focusTarget = els.boardEmptyState.hidden ? els.boardPickBtn : els.emptyPickBtn;
    if (focusTarget) focusTarget.focus();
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

  function unpinAll() {
    if (state.rows.length === 0) return;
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
    els.boardThemeBtn.addEventListener('click', toggleTheme);
    els.boardHideBtn.addEventListener('click', hideMainWindow);
    els.boardPickBtn.addEventListener('click', startPicker);
    els.emptyPickBtn.addEventListener('click', startPicker);
    els.boardUnpinAll.addEventListener('click', unpinAll);

    els.flyoutOpenBoard.addEventListener('click', expandFromFlyout);
    els.flyoutPickBtn.addEventListener('click', startPicker);
    els.flyoutUnpinAll.addEventListener('click', unpinAll);

    els.obSkip.addEventListener('click', finishOnboarding);
    els.obNext.addEventListener('click', () => {
      if (state.onboardingStep < 3) {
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
          renderOnboardingStep(Math.min(3, state.onboardingStep + 1));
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
        if (isFlyout) {
          invokeCommand('hide_flyout', undefined, { silent: true });
        } else {
          hideMainWindow();
        }
      }
    });

    if (isFlyout) {
      window.addEventListener('blur', () => {
        invokeCommand('hide_flyout', undefined, { silent: true });
      });
    }

    if (window.matchMedia) {
      const mql = window.matchMedia('(prefers-color-scheme: light)');
      if (typeof mql.addEventListener === 'function') {
        mql.addEventListener('change', updateThemeButtonState);
      }
    }

    window.addEventListener('storage', e => {
      if (e.key === STORAGE_THEME) {
        applyTheme(e.newValue, false);
      }
    });
  }

  async function initTauri() {
    if (tauriListen) {
      try {
        await tauriListen('pins-changed', event => {
          renderRows(event && event.payload);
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
    }

    const [rows, hotkeysRaw, productName] = await Promise.all([
      invokeCommand('list_pinned', undefined, { silent: true }),
      invokeCommand('get_hotkeys', undefined, { silent: true }),
      invokeCommand('product_name', undefined, { silent: true })
    ]);

    if (typeof productName === 'string' && productName.trim() && productName.trim() !== 'Pinner') {
      const name = productName.trim();
      document.title = name;
      els.brandName.textContent = name;
      els.obBrandName.textContent = name;
    }

    state.hotkeys = normalizeHotkeys(hotkeysRaw);
    applyHotkeysToChrome();
    renderRows(rows || []);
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
    renderRows([]);
    initTauri();
  }

  init();
})();
