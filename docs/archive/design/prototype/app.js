/* ==========================================================================
   Pinner Glass UI Prototype — Interactive Controller (No Build Step)
   ========================================================================== */
(() => {
  'use strict';

  /* Custom crisp app icons (inline SVG, no external assets) */
  const APP_ICONS = {
    obsidian: {
      bg: 'linear-gradient(135deg, #9333EA, #6D28D9)',
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none"><path d="M12 2.8 18.8 8l-2.3 12.2L12 21.4l-4.5-1.2L5.2 8 12 2.8Z" fill="#F5F3FF" fill-opacity="0.92"/><path d="M12 2.8v18.6M5.2 8l6.8 4.4L18.8 8" stroke="#6D28D9" stroke-width="1.3" stroke-linejoin="round"/></svg>`
    },
    pdf: {
      bg: 'linear-gradient(135deg, #F43F5E, #BE123C)',
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none"><path d="M6.5 3.5h7.6l4.4 4.4v12.6a1.5 1.5 0 0 1-1.5 1.5H6.5A1.5 1.5 0 0 1 5 20.5V5a1.5 1.5 0 0 1 1.5-1.5Z" fill="#FFF1F2" fill-opacity="0.94"/><path d="M14 3.5v4.5h4.5M8.5 13h7M8.5 16.5h4.5" stroke="#BE123C" stroke-width="1.6" stroke-linecap="round"/></svg>`
    },
    notepad: {
      bg: 'linear-gradient(135deg, #38BDF8, #0284C7)',
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none"><rect x="4.5" y="4" width="15" height="16" rx="2.5" fill="#F0F9FF" fill-opacity="0.95"/><path d="M8.5 9.5h7M8.5 13h7M8.5 16.5h4.5" stroke="#0284C7" stroke-width="1.7" stroke-linecap="round"/></svg>`
    },
    meet: {
      bg: 'linear-gradient(135deg, #22C55E, #15803D)',
      svg: `<svg width="15" height="15" viewBox="0 0 24 24" fill="none"><rect x="3.5" y="6.5" width="11.5" height="11" rx="2.4" fill="#F0FDF4" fill-opacity="0.95"/><path d="M15 10.2 20.5 7v10L15 13.8v-3.6Z" fill="#BBF7D0"/></svg>`
    }
  };

  /* Control icons */
  const ICON_GHOST = `<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 4l13 7-5.6 1.6L10.4 18 5 4Z"/><path d="M15.5 15.5l4 4M19.5 15.5l-4 4" stroke-dasharray="1.5 0"/></svg>`;
  const ICON_UNPIN = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>`;
  const ICON_OPACITY = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 1 0 16V4Z" fill="currentColor" stroke="none"/></svg>`;

  /* Default fake window dataset */
  const INITIAL_WINDOWS = [
    { id: 'obsidian', app: 'obsidian', title: 'Keynote Script', fullTitle: 'Keynote Script — Obsidian', pinned: true, opacity: 82, clickThrough: false },
    { id: 'pdf', app: 'pdf', title: 'Q4 Metrics.pdf', fullTitle: 'Q4 Metrics.pdf', pinned: true, opacity: 64, clickThrough: true },
    { id: 'notepad', app: 'notepad', title: 'Call Notes', fullTitle: 'Call Notes — Notepad', pinned: true, opacity: 92, clickThrough: false },
    { id: 'meet', app: 'meet', title: 'Meet — Product Review', fullTitle: 'Meet — Product Review', pinned: false, opacity: 85, clickThrough: false }
  ];

  const ONBOARDING_STEPS = {
    1: { title: 'Pick any window', keycap: 'Ctrl+Shift+P' },
    2: { title: 'Fade & click through', keycap: '20% – 100%' },
    3: { title: 'Always one tap out', keycap: 'Ctrl+Shift+Esc' }
  };

  /* App State */
  const state = {
    view: 'board', // board | empty | flyout | picker | onboarding
    previousView: 'board',
    theme: 'dark',
    onboardingStep: 1,
    pickerTargetId: 'obsidian',
    windows: INITIAL_WINDOWS.map((w) => ({ ...w }))
  };

  /* DOM references */
  const els = {
    root: document.documentElement,
    stage: document.getElementById('desktop-stage'),
    srStatus: document.getElementById('sr-status'),
    viewBoard: document.getElementById('view-board'),
    viewFlyout: document.getElementById('view-flyout'),
    viewPicker: document.getElementById('view-picker'),
    viewOnboarding: document.getElementById('view-onboarding'),
    boardCount: document.getElementById('board-count'),
    boardPrimarySlot: document.getElementById('board-primary-slot'),
    boardCardList: document.getElementById('board-card-list'),
    boardEmptyState: document.getElementById('board-empty-state'),
    boardPickBtn: document.getElementById('board-pick-btn'),
    emptyPickBtn: document.getElementById('empty-pick-btn'),
    boardUnpinAll: document.getElementById('board-unpin-all'),
    boardThemeBtn: document.getElementById('board-theme-btn'),
    flyoutCountLabel: document.getElementById('flyout-count-label'),
    flyoutCardList: document.getElementById('flyout-card-list'),
    flyoutOpenBoard: document.getElementById('flyout-open-board'),
    flyoutPickBtn: document.getElementById('flyout-pick-btn'),
    flyoutUnpinAll: document.getElementById('flyout-unpin-all'),
    pickerFrame: document.getElementById('picker-frame'),
    pickerChip: document.getElementById('picker-chip'),
    pickerChipIcon: document.getElementById('picker-chip-icon'),
    pickerChipTitle: document.getElementById('picker-chip-title'),
    pickerCancelBtn: document.getElementById('picker-cancel-btn'),
    obStage: document.getElementById('ob-stage'),
    obTitle: document.getElementById('ob-title'),
    obKeycapSlot: document.getElementById('ob-keycap-slot'),
    obSkip: document.getElementById('ob-skip'),
    obNext: document.getElementById('ob-next'),
    obDots: Array.from(document.querySelectorAll('.ob-dot')),
    protoTabs: Array.from(document.querySelectorAll('.proto-tab')),
    protoThemeBtn: document.getElementById('proto-theme-btn'),
    protoThemeLabel: document.getElementById('proto-theme-label'),
    simWins: Array.from(document.querySelectorAll('.sim-win'))
  };

  function announce(message) {
    els.srStatus.textContent = '';
    requestAnimationFrame(() => {
      els.srStatus.textContent = message;
    });
  }

  function getPinnedWindows() {
    return state.windows.filter((w) => w.pinned);
  }

  /* ========================================================================
     Theme Management
     ======================================================================== */
  function setTheme(theme) {
    state.theme = theme === 'light' ? 'light' : 'dark';
    els.root.setAttribute('data-theme', state.theme);
    els.protoThemeLabel.textContent = state.theme === 'dark' ? 'Dark' : 'Light';
  }

  function toggleTheme() {
    setTheme(state.theme === 'dark' ? 'light' : 'dark');
    announce(`Switched to ${state.theme} glass theme`);
  }

  /* ========================================================================
     Simulated Desktop Windows Sync
     ======================================================================== */
  function syncDesktopWindows() {
    els.simWins.forEach((node) => {
      const id = node.dataset.winId;
      const win = state.windows.find((w) => w.id === id);
      if (!win) return;

      const isPicker = state.view === 'picker';
      node.classList.toggle('is-pinned', win.pinned);
      node.classList.toggle('is-ghost', win.pinned && win.clickThrough);

      if (isPicker) {
        node.style.opacity = '1';
      } else if (win.pinned) {
        node.style.opacity = (win.opacity / 100).toFixed(2);
      } else {
        node.style.opacity = '0.92';
      }
    });
  }

  /* ========================================================================
     Card Rendering (shared structure for Main Board & Compact Tray Flyout)
     ======================================================================== */
  function createCardElement(win, compact = false) {
    const iconMeta = APP_ICONS[win.app] || APP_ICONS.notepad;
    const card = document.createElement('article');
    card.className = `pinned-card${win.clickThrough ? ' is-ghost' : ''}`;
    card.setAttribute('role', 'listitem');
    card.dataset.winId = win.id;

    const pct = Math.round(((win.opacity - 20) / 80) * 100);
    const ghostLabel = win.clickThrough ? 'Click-through on' : 'Click-through';

    card.innerHTML = `
      <div class="card-top">
        <span class="app-badge" style="--app-bg:${iconMeta.bg}" aria-hidden="true">${iconMeta.svg}</span>
        <div class="card-title-wrap">
          <span class="card-title" title="${win.fullTitle}">${win.title}</span>
        </div>
        <div class="card-actions">
          <button
            type="button"
            class="icon-btn ghost-btn"
            aria-pressed="${win.clickThrough ? 'true' : 'false'}"
            aria-label="${ghostLabel} for ${win.title}"
            data-tooltip="${ghostLabel}"
          >${ICON_GHOST}</button>
          <button
            type="button"
            class="icon-btn unpin-btn"
            aria-label="Unpin ${win.title}"
            data-tooltip="Unpin"
          >${ICON_UNPIN}</button>
        </div>
      </div>
      <div class="card-slider-row">
        <span class="slider-icon" aria-hidden="true">${ICON_OPACITY}</span>
        <input
          type="range"
          class="opacity-slider"
          min="20"
          max="100"
          step="1"
          value="${win.opacity}"
          style="--val:${pct}%"
          aria-label="Opacity for ${win.title}"
          aria-valuetext="${win.opacity}%"
        />
        <span class="opacity-value">${win.opacity}%</span>
      </div>
    `;

    /* Click-through toggle */
    const ghostBtn = card.querySelector('.ghost-btn');
    ghostBtn.addEventListener('click', () => {
      win.clickThrough = !win.clickThrough;
      renderLists();
      syncDesktopWindows();
      announce(`${win.title} click-through ${win.clickThrough ? 'enabled' : 'disabled'}`);
    });

    /* Unpin single window */
    const unpinBtn = card.querySelector('.unpin-btn');
    unpinBtn.addEventListener('click', () => {
      card.classList.add('is-removing');
      window.setTimeout(() => {
        win.pinned = false;
        win.clickThrough = false;
        renderLists();
        syncDesktopWindows();
        announce(`Unpinned ${win.title}`);
      }, 150);
    });

    /* Live opacity slider */
    const slider = card.querySelector('.opacity-slider');
    const readout = card.querySelector('.opacity-value');
    slider.addEventListener('input', (e) => {
      const value = Number(e.target.value);
      win.opacity = value;
      const fillPct = Math.round(((value - 20) / 80) * 100);
      slider.style.setProperty('--val', `${fillPct}%`);
      slider.setAttribute('aria-valuetext', `${value}%`);
      readout.textContent = `${value}%`;
      syncDesktopWindows();

      /* Keep counterpart slider synced between board and flyout */
      document.querySelectorAll(`.pinned-card[data-win-id="${win.id}"]`).forEach((otherCard) => {
        if (otherCard === card) return;
        const otherSlider = otherCard.querySelector('.opacity-slider');
        const otherReadout = otherCard.querySelector('.opacity-value');
        if (otherSlider) {
          otherSlider.value = String(value);
          otherSlider.style.setProperty('--val', `${fillPct}%`);
        }
        if (otherReadout) otherReadout.textContent = `${value}%`;
      });
    });

    return card;
  }

  function renderLists() {
    const pinned = getPinnedWindows();
    const isEmpty = pinned.length === 0;

    /* Main Board state */
    els.boardCount.textContent = String(pinned.length);
    els.boardUnpinAll.disabled = isEmpty;
    els.boardPrimarySlot.hidden = isEmpty;
    els.boardCardList.hidden = isEmpty;
    els.boardEmptyState.hidden = !isEmpty;

    els.boardCardList.innerHTML = '';
    pinned.forEach((win) => {
      els.boardCardList.appendChild(createCardElement(win, false));
    });

    /* Tray Flyout state */
    els.flyoutCountLabel.textContent = isEmpty ? 'No pins' : `${pinned.length} pinned`;
    els.flyoutUnpinAll.disabled = isEmpty;
    els.flyoutCardList.innerHTML = '';

    if (isEmpty) {
      const emptyMsg = document.createElement('div');
      emptyMsg.className = 'flyout-empty-inline';
      emptyMsg.textContent = 'No pinned windows';
      els.flyoutCardList.appendChild(emptyMsg);
    } else {
      pinned.forEach((win) => {
        els.flyoutCardList.appendChild(createCardElement(win, true));
      });
    }

    /* Update prototype dock highlight if user emptied board interactively */
    if (state.view === 'board' || state.view === 'empty') {
      const effectiveView = isEmpty ? 'empty' : 'board';
      els.protoTabs.forEach((tab) => {
        tab.setAttribute('aria-selected', String(tab.dataset.view === effectiveView));
      });
    }
  }

  /* ========================================================================
     Actions: Unpin All & Picker
     ======================================================================== */
  function unpinAll() {
    const pinned = getPinnedWindows();
    if (pinned.length === 0) return;
    state.windows.forEach((w) => {
      w.pinned = false;
      w.clickThrough = false;
    });
    renderLists();
    syncDesktopWindows();
    announce('Unpinned all windows');
  }

  function positionPickerOn(winId, instant = false) {
    const targetEl = document.querySelector(`.sim-win[data-win-id="${winId}"]`);
    const winData = state.windows.find((w) => w.id === winId);
    if (!targetEl || !winData) return;

    state.pickerTargetId = winId;
    if (instant) {
      els.pickerFrame.classList.add('no-transition');
      els.pickerChip.classList.add('no-transition');
    }

    const rect = targetEl.getBoundingClientRect();
    const pad = 4;

    els.pickerFrame.style.left = `${Math.round(rect.left - pad)}px`;
    els.pickerFrame.style.top = `${Math.round(rect.top - pad)}px`;
    els.pickerFrame.style.width = `${Math.round(rect.width + pad * 2)}px`;
    els.pickerFrame.style.height = `${Math.round(rect.height + pad * 2)}px`;

    const iconMeta = APP_ICONS[winData.app] || APP_ICONS.notepad;
    els.pickerChipIcon.style.background = iconMeta.bg;
    els.pickerChipIcon.innerHTML = iconMeta.svg;
    els.pickerChipTitle.textContent = winData.title;

    /* Place floating glass chip cleanly above the top-left of the outlined window */
    const chipHeight = 36;
    const preferTop = rect.top - chipHeight - 14;
    const chipTop = preferTop >= 14 ? preferTop : rect.bottom + 14;
    const chipLeft = Math.max(16, Math.min(Math.round(rect.left), window.innerWidth - 310));

    els.pickerChip.style.left = `${chipLeft}px`;
    els.pickerChip.style.top = `${Math.round(chipTop)}px`;

    if (instant) {
      /* Force layout before re-enabling spring transitions */
      void els.pickerFrame.offsetWidth;
      requestAnimationFrame(() => {
        els.pickerFrame.classList.remove('no-transition');
        els.pickerChip.classList.remove('no-transition');
      });
    }
  }

  function confirmPick(winId) {
    const win = state.windows.find((w) => w.id === winId);
    if (!win) return;
    win.pinned = true;
    /* Move newly picked window to top of list */
    state.windows = [win, ...state.windows.filter((w) => w.id !== win.id)];
    setView(state.previousView === 'flyout' ? 'flyout' : 'board');
    announce(`Pinned ${win.title}`);
  }

  /* ========================================================================
     Onboarding Steps
     ======================================================================== */
  function setOnboardingStep(step) {
    const clamped = Math.max(1, Math.min(3, Number(step) || 1));
    state.onboardingStep = clamped;
    const meta = ONBOARDING_STEPS[clamped];

    els.obStage.setAttribute('data-step', String(clamped));
    els.obTitle.textContent = meta.title;
    els.obKeycapSlot.innerHTML = `<kbd class="keycap">${meta.keycap}</kbd>`;
    els.obNext.textContent = clamped === 3 ? 'Start' : 'Next';

    els.obDots.forEach((dot) => {
      dot.setAttribute('aria-selected', String(Number(dot.dataset.step) === clamped));
    });
  }

  /* ========================================================================
     View Switching
     ======================================================================== */
  function setView(viewName, options = {}) {
    if (viewName === 'picker' && state.view !== 'picker') {
      state.previousView = state.view === 'flyout' ? 'flyout' : 'board';
    }

    if (viewName === 'empty') {
      state.windows.forEach((w) => {
        w.pinned = false;
        w.clickThrough = false;
      });
    } else if ((viewName === 'board' || viewName === 'flyout') && getPinnedWindows().length === 0 && options.restoreIfEmpty) {
      state.windows = INITIAL_WINDOWS.map((w) => ({ ...w }));
    }

    state.view = viewName;
    els.stage.setAttribute('data-view', viewName);

    const showBoard = viewName === 'board' || viewName === 'empty';
    els.viewBoard.hidden = !showBoard;
    els.viewFlyout.hidden = viewName !== 'flyout';
    els.viewPicker.hidden = viewName !== 'picker';
    els.viewOnboarding.hidden = viewName !== 'onboarding';

    els.protoTabs.forEach((tab) => {
      tab.setAttribute('aria-selected', String(tab.dataset.view === viewName));
    });

    renderLists();
    syncDesktopWindows();

    if (viewName === 'picker') {
      requestAnimationFrame(() => positionPickerOn(state.pickerTargetId, true));
    }

    if (viewName === 'onboarding') {
      setOnboardingStep(options.step || state.onboardingStep);
    }
  }

  /* ========================================================================
     Event Listeners & Keyboard Navigation
     ======================================================================== */
  els.boardThemeBtn.addEventListener('click', toggleTheme);
  els.protoThemeBtn.addEventListener('click', toggleTheme);

  els.boardPickBtn.addEventListener('click', () => setView('picker'));
  els.emptyPickBtn.addEventListener('click', () => setView('picker'));
  els.flyoutPickBtn.addEventListener('click', () => setView('picker'));
  els.flyoutOpenBoard.addEventListener('click', () => setView('board'));

  els.boardUnpinAll.addEventListener('click', unpinAll);
  els.flyoutUnpinAll.addEventListener('click', unpinAll);

  els.pickerCancelBtn.addEventListener('click', () => {
    setView(state.previousView || 'board');
  });

  els.simWins.forEach((winNode) => {
    winNode.addEventListener('mouseenter', () => {
      if (state.view === 'picker') {
        positionPickerOn(winNode.dataset.winId);
      }
    });
    winNode.addEventListener('click', () => {
      if (state.view === 'picker') {
        confirmPick(winNode.dataset.winId);
      }
    });
  });

  els.obSkip.addEventListener('click', () => setView('board', { restoreIfEmpty: true }));
  els.obNext.addEventListener('click', () => {
    if (state.onboardingStep < 3) {
      setOnboardingStep(state.onboardingStep + 1);
    } else {
      setView('board', { restoreIfEmpty: true });
    }
  });

  els.obDots.forEach((dot) => {
    dot.addEventListener('click', () => setOnboardingStep(Number(dot.dataset.step)));
  });

  els.protoTabs.forEach((tab) => {
    tab.addEventListener('click', () => {
      const targetView = tab.dataset.view;
      setView(targetView, { restoreIfEmpty: targetView === 'board' || targetView === 'flyout' });
    });
  });

  /* Global keyboard shortcuts */
  window.addEventListener('keydown', (e) => {
    const inSlider = document.activeElement && document.activeElement.tagName === 'INPUT';

    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'p') {
      e.preventDefault();
      setView('picker');
      return;
    }

    if (e.ctrlKey && e.shiftKey && e.key === 'Escape') {
      e.preventDefault();
      unpinAll();
      return;
    }

    if (state.view === 'picker') {
      const ids = state.windows.map((w) => w.id);
      const idx = ids.indexOf(state.pickerTargetId);

      if (e.key === 'Escape') {
        e.preventDefault();
        setView(state.previousView || 'board');
      } else if (e.key === 'ArrowRight' || e.key === 'ArrowDown') {
        e.preventDefault();
        positionPickerOn(ids[(idx + 1) % ids.length]);
      } else if (e.key === 'ArrowLeft' || e.key === 'ArrowUp') {
        e.preventDefault();
        positionPickerOn(ids[(idx - 1 + ids.length) % ids.length]);
      } else if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        confirmPick(state.pickerTargetId);
      }
      return;
    }

    if (state.view === 'onboarding') {
      if (e.key === 'ArrowRight') {
        e.preventDefault();
        setOnboardingStep(Math.min(3, state.onboardingStep + 1));
      } else if (e.key === 'ArrowLeft') {
        e.preventDefault();
        setOnboardingStep(Math.max(1, state.onboardingStep - 1));
      } else if (e.key === 'Escape') {
        e.preventDefault();
        setView('board', { restoreIfEmpty: true });
      }
      return;
    }

    if (!inSlider && e.key === 'Escape' && state.view === 'flyout') {
      setView('board');
    }
  });

  window.addEventListener('resize', () => {
    if (state.view === 'picker') {
      positionPickerOn(state.pickerTargetId, true);
    }
  });

  if (typeof ResizeObserver !== 'undefined') {
    const ro = new ResizeObserver(() => {
      if (state.view === 'picker') {
        positionPickerOn(state.pickerTargetId, true);
      }
    });
    ro.observe(els.stage);
  }

  window.addEventListener('load', () => {
    if (state.view === 'picker') {
      positionPickerOn(state.pickerTargetId, true);
    }
  });

  /* ========================================================================
     Initialization from URL Parameters (supports clean screenshot capture)
     ======================================================================== */
  function init() {
    const params = new URLSearchParams(window.location.search);

    if (params.get('shot') === '1') {
      document.body.classList.add('shot-mode');
    }

    const themeParam = params.get('theme');
    if (themeParam === 'light' || themeParam === 'dark') {
      setTheme(themeParam);
    } else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches) {
      setTheme('light');
    } else {
      setTheme('dark');
    }

    const targetParam = params.get('target');
    if (targetParam && state.windows.some((w) => w.id === targetParam)) {
      state.pickerTargetId = targetParam;
    }

    const stepParam = Number(params.get('step'));
    if (stepParam >= 1 && stepParam <= 3) {
      state.onboardingStep = stepParam;
    }

    const viewParam = params.get('view') || 'board';
    const validViews = ['board', 'empty', 'flyout', 'picker', 'onboarding'];
    setView(validViews.includes(viewParam) ? viewParam : 'board', { step: state.onboardingStep });
  }

  init();
})();
