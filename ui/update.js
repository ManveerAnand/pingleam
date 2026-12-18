(() => {
  'use strict';

  const STORAGE_THEME = 'pingleam.theme';
  const SVG_NS = 'http://www.w3.org/2000/svg';
  const params = new URLSearchParams(window.location.search);
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  const forcedColors = matchMedia('(forced-colors: active)');
  const systemLight = matchMedia('(prefers-color-scheme: light)');

  const tauri = window.__TAURI__ || null;
  const tauriInvoke = tauri && tauri.core && typeof tauri.core.invoke === 'function'
    ? tauri.core.invoke
    : null;
  const tauriListen = tauri && tauri.event && typeof tauri.event.listen === 'function'
    ? tauri.event.listen
    : null;

  function storageGet(key) {
    try {
      return window.localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  async function invokeCommand(name, args) {
    if (!tauriInvoke) return null;
    try {
      return await tauriInvoke(name, args);
    } catch {
      return null;
    }
  }

  function loadStylesheet() {
    if (document.querySelector('link[href="update.css"]')) {
      return Promise.resolve();
    }
    return new Promise(resolve => {
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.href = 'update.css';
      link.addEventListener('load', resolve, { once: true });
      link.addEventListener('error', resolve, { once: true });
      document.head.appendChild(link);
    });
  }

  function makeCrossIcon() {
    const svg = document.createElementNS(SVG_NS, 'svg');
    svg.setAttribute('width', '14');
    svg.setAttribute('height', '14');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('aria-hidden', 'true');
    const path = document.createElementNS(SVG_NS, 'path');
    path.setAttribute('d', 'M5 5l14 14M5 19 19 5');
    svg.appendChild(path);
    return svg;
  }

  // Build the dialog DOM cleanly without innerHTML.
  const card = document.createElement('section');
  card.className = 'panel update-card';
  card.id = 'view-update';
  card.setAttribute('role', 'dialog');
  card.setAttribute('aria-labelledby', 'update-title');

  const header = document.createElement('header');
  header.className = 'update-header';

  const icon = document.createElement('img');
  icon.src = 'icon.svg';
  icon.alt = '';
  icon.setAttribute('aria-hidden', 'true');
  icon.draggable = false;

  const title = document.createElement('h1');
  title.id = 'update-title';
  title.textContent = 'PinGleam update';

  const closeBtn = document.createElement('button');
  closeBtn.type = 'button';
  closeBtn.className = 'icon-btn close-btn update-close';
  closeBtn.id = 'update-close';
  closeBtn.setAttribute('aria-label', 'Dismiss update');
  closeBtn.appendChild(makeCrossIcon());

  header.append(icon, title, closeBtn);

  const body = document.createElement('div');
  body.className = 'update-body';

  const notesEl = document.createElement('p');
  notesEl.className = 'update-notes';
  notesEl.id = 'update-notes';
  notesEl.hidden = true;

  const progressWrap = document.createElement('div');
  progressWrap.className = 'update-progress-wrap';
  progressWrap.id = 'update-progress-wrap';
  progressWrap.hidden = true;

  const progressRow = document.createElement('div');
  progressRow.className = 'update-progress-row';

  const progressLabel = document.createElement('span');
  progressLabel.className = 'update-progress-label';
  progressLabel.id = 'update-progress-label';
  progressLabel.textContent = 'Downloading…';

  const progressPct = document.createElement('span');
  progressPct.className = 'update-progress-pct';
  progressPct.id = 'update-progress-pct';

  progressRow.append(progressLabel, progressPct);

  const progressTrack = document.createElement('div');
  progressTrack.className = 'update-progress-track';
  progressTrack.id = 'update-progress';
  progressTrack.setAttribute('role', 'progressbar');
  progressTrack.setAttribute('aria-label', 'Update progress');
  progressTrack.setAttribute('aria-valuemin', '0');
  progressTrack.setAttribute('aria-valuemax', '100');
  progressTrack.setAttribute('aria-valuenow', '0');

  const progressFill = document.createElement('div');
  progressFill.className = 'update-progress-fill';
  progressFill.id = 'update-progress-fill';
  progressTrack.appendChild(progressFill);

  progressWrap.append(progressRow, progressTrack);

  const errorEl = document.createElement('p');
  errorEl.className = 'update-error';
  errorEl.id = 'update-error';
  errorEl.hidden = true;

  body.append(notesEl, progressWrap, errorEl);

  const actions = document.createElement('footer');
  actions.className = 'update-actions';
  actions.id = 'update-actions';

  const primaryBtn = document.createElement('button');
  primaryBtn.type = 'button';
  primaryBtn.className = 'update-primary';
  primaryBtn.id = 'update-primary';
  primaryBtn.textContent = 'Update now';

  const laterBtn = document.createElement('button');
  laterBtn.type = 'button';
  laterBtn.className = 'update-secondary';
  laterBtn.id = 'update-later';
  laterBtn.textContent = 'Later';

  actions.append(primaryBtn, laterBtn);

  const liveRegion = document.createElement('div');
  liveRegion.id = 'update-live';
  liveRegion.className = 'sr-only';
  liveRegion.setAttribute('role', 'status');
  liveRegion.setAttribute('aria-live', 'polite');
  liveRegion.setAttribute('aria-atomic', 'true');

  card.append(header, body, actions, liveRegion);
  document.body.replaceChildren(card);

  let lastAnnounced = '';
  let lastBucket = -1;
  let lastPhase = '';
  let lastHeight = 0;

  function announce(text) {
    if (!text || text === lastAnnounced) return;
    lastAnnounced = text;
    liveRegion.textContent = text;
  }

  async function updateMaterial() {
    const dark = document.documentElement.dataset.theme === 'dark';
    const enabled = await invokeCommand('set_material', { dark });
    document.documentElement.classList.toggle('acrylic', !forcedColors.matches && enabled === true);
  }

  function resolveTheme() {
    const explicit = params.get('theme');
    if (explicit === 'dark' || explicit === 'light') return explicit;
    const saved = storageGet(STORAGE_THEME);
    if (saved === 'dark' || saved === 'light') return saved;
    return systemLight.matches ? 'light' : 'dark';
  }

  async function applyTheme() {
    document.documentElement.dataset.theme = resolveTheme();
    await updateMaterial();
  }

  async function fitCard() {
    let content = 0;
    for (const child of card.children) {
      if (child.hidden || child === liveRegion) continue;
      const style = getComputedStyle(child);
      content += Math.max(child.offsetHeight, child.scrollHeight)
        + parseFloat(style.marginTop) + parseFloat(style.marginBottom);
    }
    content = Math.ceil(content);
    if (content > 0 && content !== lastHeight) {
      lastHeight = content;
      await invokeCommand('fit_panel', { content });
    }
  }

  function playEnter() {
    if (reducedMotion.matches) {
      card.classList.remove('entering');
      return;
    }
    card.classList.remove('entering');
    void card.offsetWidth;
    card.classList.add('entering');
  }

  card.addEventListener('animationend', () => {
    card.classList.remove('entering');
  });

  function render(state) {
    if (!state || typeof state !== 'object') return;
    const version = String(state.version || '').trim();
    const notes = String(state.notes || '').trim();
    const phase = String(state.phase || 'ready');
    const busy = phase === 'downloading' || phase === 'restarting';

    title.textContent = version ? `PinGleam ${version} is ready` : 'PinGleam update is ready';
    document.title = title.textContent;

    const showNotes = phase === 'ready' && notes.length > 0;
    notesEl.textContent = showNotes ? notes : '';
    notesEl.hidden = !showNotes;

    const showProgress = phase === 'downloading' || phase === 'restarting';
    progressWrap.hidden = !showProgress;

    const showError = phase === 'error';
    const errText = showError
      ? (String(state.message || '').trim() || 'Couldn’t install the update.')
      : '';
    errorEl.textContent = errText;
    errorEl.hidden = !showError;

    body.hidden = !showNotes && !showProgress && !showError;
    closeBtn.hidden = busy;
    actions.hidden = busy;

    if (showNotes) {
      card.setAttribute('aria-describedby', 'update-notes');
    } else if (showError) {
      card.setAttribute('aria-describedby', 'update-error');
    } else {
      card.removeAttribute('aria-describedby');
    }

    if (phase === 'downloading') {
      const hasPercent = typeof state.percent === 'number' && Number.isFinite(state.percent);
      const pct = hasPercent ? Math.max(0, Math.min(100, Math.round(state.percent))) : null;
      progressLabel.textContent = 'Downloading…';
      if (pct !== null) {
        progressTrack.classList.remove('indeterminate');
        progressTrack.setAttribute('aria-valuenow', String(pct));
        progressTrack.setAttribute('aria-valuetext', `Downloading ${pct} percent`);
        progressFill.style.setProperty('--progress', `${pct}%`);
        progressPct.textContent = `${pct}%`;
        progressPct.hidden = false;
        const bucket = pct === 100 ? 4 : Math.floor(pct / 25);
        if (lastPhase !== 'downloading' || bucket > lastBucket) {
          lastBucket = bucket;
          announce(`Downloading update, ${pct} percent`);
        }
      } else {
        progressTrack.classList.add('indeterminate');
        progressTrack.removeAttribute('aria-valuenow');
        progressTrack.setAttribute('aria-valuetext', 'Downloading update');
        progressFill.style.removeProperty('--progress');
        progressPct.textContent = '';
        progressPct.hidden = true;
        if (lastPhase !== 'downloading') {
          announce('Downloading update');
        }
      }
    } else if (phase === 'restarting') {
      progressTrack.classList.remove('indeterminate');
      progressTrack.setAttribute('aria-valuenow', '100');
      progressTrack.setAttribute('aria-valuetext', 'Restarting');
      progressFill.style.setProperty('--progress', '100%');
      progressLabel.textContent = 'Restarting…';
      progressPct.textContent = '';
      progressPct.hidden = true;
      announce('Restarting to finish the update');
    } else if (phase === 'error') {
      lastBucket = -1;
      primaryBtn.textContent = 'Retry';
      announce(errText);
    } else {
      lastBucket = -1;
      primaryBtn.textContent = 'Update now';
    }

    lastPhase = phase;
    fitCard();
  }

  primaryBtn.addEventListener('click', () => {
    invokeCommand('update_action', { command: 'install' });
  });

  laterBtn.addEventListener('click', () => {
    invokeCommand('update_action', { command: 'later' });
  });

  closeBtn.addEventListener('click', () => {
    invokeCommand('update_action', { command: 'later' });
  });

  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && !closeBtn.hidden) {
      e.preventDefault();
      invokeCommand('update_action', { command: 'later' });
    }
  });

  window.addEventListener('storage', e => {
    if (!e.key || e.key === STORAGE_THEME) applyTheme();
  });
  systemLight.addEventListener('change', () => applyTheme());
  forcedColors.addEventListener('change', () => updateMaterial());
  window.addEventListener('resize', () => fitCard());

  async function init() {
    await loadStylesheet();
    await applyTheme();
    if (tauriListen) {
      await tauriListen('update-state', event => render(event.payload));
      await tauriListen('update-show', () => playEnter());
      await tauriListen('material-changed', event => {
        document.documentElement.classList.toggle('acrylic', !forcedColors.matches && event.payload === true);
      });
    }
    const initial = await invokeCommand('update_action', { command: 'init' });
    if (initial) {
      render(initial);
    }
    await fitCard();
    await invokeCommand('update_action', { command: 'loaded' });
  }

  init();
})();
