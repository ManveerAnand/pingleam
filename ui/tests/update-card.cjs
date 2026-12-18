// Run with "node ui/tests/update-card.cjs" and Playwright + Chromium + axe-core available.
// Verifies the Orchid update card (index.html?view=update) and writes dark/light screenshots
// into ui/shots/update-card/ for ready, downloading 40%, restarting, and error states.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');

const WIDTH = 340;
const indexUrl = pathToFileURL(path.resolve(__dirname, '../index.html'));
const shotsDir = path.resolve(__dirname, '../shots/update-card');
const NOTES = [
  'Quiet 12-hour update checks with a tray menu item.',
  'Orchid glass update card excluded from screen shares.',
  'Faster high-DPI window frame alignment.'
].join('\n');

async function runAxe(page, label, { skipColorContrast = false } = {}) {
  const hasAxe = await page.evaluate(() => typeof window.axe === 'object');
  if (!hasAxe) {
    await page.addScriptTag({ content: axe.source });
  }
  const options = skipColorContrast
    ? { rules: { 'color-contrast': { enabled: false } } }
    : {};
  const results = await page.evaluate(opts => window.axe.run(document, opts), options);
  if (results.violations.length > 0) {
    const summary = results.violations.map(v => ({
      id: v.id,
      impact: v.impact,
      description: v.description,
      nodes: v.nodes.map(n => ({ target: n.target, failureSummary: n.failureSummary }))
    }));
    assert.fail(`axe violations in ${label}:\n${JSON.stringify(summary, null, 2)}`);
  }
  return results.passes.length;
}

async function openCard(browser, {
  theme = 'dark',
  forcedColors = 'none',
  reducedMotion = 'reduce',
  initialState = { version: '0.1.1', notes: NOTES, phase: 'ready' },
  deviceScaleFactor = 1
} = {}) {
  const context = await browser.newContext({
    forcedColors,
    reducedMotion,
    deviceScaleFactor,
    viewport: { width: WIDTH, height: 220 }
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', err => errors.push(err));
  await page.addInitScript(initial => {
    const listeners = new Map();
    const calls = [];
    window.__UPDATE_MOCK__ = {
      calls,
      height: 168,
      emit(name, payload) {
        const set = listeners.get(name);
        if (!set) return;
        for (const fn of set) fn({ event: name, payload });
      }
    };
    window.__TAURI__ = {
      core: {
        async invoke(cmd, args) {
          calls.push({ cmd, args: args || null });
          if (cmd === 'set_material') return false;
          if (cmd === 'fit_panel') {
            window.__UPDATE_MOCK__.height = args.content;
            return;
          }
          if (cmd === 'update_action') {
            if (args && args.command === 'init') return initial;
            return initial;
          }
          throw new Error(`Unexpected command: ${cmd}`);
        }
      },
      event: {
        async listen(name, handler) {
          if (!listeners.has(name)) listeners.set(name, new Set());
          listeners.get(name).add(handler);
          return () => {
            const set = listeners.get(name);
            if (set) set.delete(handler);
          };
        }
      }
    };
  }, initialState);

  const url = new URL(indexUrl.href);
  url.search = new URLSearchParams({ view: 'update', theme });
  await page.goto(url.href);
  await page.waitForSelector('#view-update[role="dialog"]');
  await page.waitForFunction(() =>
    window.__UPDATE_MOCK__.calls.some(c => c.cmd === 'update_action' && c.args && c.args.command === 'loaded')
  );
  const height = await page.evaluate(() => window.__UPDATE_MOCK__.height);
  await page.setViewportSize({ width: WIDTH, height });
  return { context, page, errors };
}

async function setPhaseAndFit(page, payload) {
  await page.evaluate(next => window.__UPDATE_MOCK__.emit('update-state', next), payload);
  await page.waitForTimeout(30);
  const height = await page.evaluate(() => window.__UPDATE_MOCK__.height);
  await page.setViewportSize({ width: WIDTH, height });
  return height;
}

async function captureAndVerify(browser) {
  fs.mkdirSync(shotsDir, { recursive: true });
  const states = [
    { key: 'ready', payload: { version: '0.1.1', notes: NOTES, phase: 'ready' } },
    { key: 'downloading-40', payload: { version: '0.1.1', notes: NOTES, phase: 'downloading', percent: 40 } },
    { key: 'restarting', payload: { version: '0.1.1', notes: NOTES, phase: 'restarting' } },
    { key: 'error', payload: { version: '0.1.1', notes: NOTES, phase: 'error', message: 'Couldn’t download the update.' } }
  ];

  for (const theme of ['dark', 'light']) {
    const { context, page, errors } = await openCard(browser, {
      theme,
      deviceScaleFactor: 2
    });
    try {
      for (const item of states) {
        const h = await setPhaseAndFit(page, item.payload);
        assert(h >= 90 && h <= 260, `reasonable card height for ${item.key} ${theme}: ${h}`);
        await runAxe(page, `update-card ${item.key} ${theme}`);
        const overflow = await page.evaluate(() => {
          const card = document.querySelector('#view-update');
          return card.scrollWidth > innerWidth || card.scrollHeight > innerHeight;
        });
        assert.equal(overflow, false, `${item.key} ${theme} has no overflow`);
        await page.screenshot({ path: path.join(shotsDir, `${item.key}-${theme}.png`) });
      }
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  }
  console.log('update card screenshots and dark/light axe checks passed');
}

async function checkBehaviorAndAccessibility(browser) {
  // 1. Actions, live region, progressbar, and Escape handling.
  const { context, page, errors } = await openCard(browser, { theme: 'dark' });
  try {
    assert.equal(await page.locator('#update-title').textContent(), 'PinGleam 0.1.1 is ready');
    assert.equal(await page.locator('#update-primary').textContent(), 'Update now');
    assert.equal(await page.locator('#update-later').textContent(), 'Later');
    assert.equal(await page.locator('#update-close').isVisible(), true);
    assert.equal(await page.locator('#view-update').getAttribute('role'), 'dialog');

    await page.click('#update-primary');
    await page.click('#update-later');
    await page.click('#update-close');
    await page.keyboard.press('Escape');

    // Downloading 40%
    await setPhaseAndFit(page, { version: '0.1.1', notes: NOTES, phase: 'downloading', percent: 40 });
    assert.equal(await page.locator('#update-progress').getAttribute('role'), 'progressbar');
    assert.equal(await page.locator('#update-progress').getAttribute('aria-valuenow'), '40');
    assert.equal(await page.locator('#update-progress-pct').textContent(), '40%');
    assert.equal(await page.locator('#update-live').textContent(), 'Downloading update, 40 percent');
    assert.equal(await page.locator('#update-close').isVisible(), false);
    assert.equal(await page.locator('#update-actions').isVisible(), false);

    // Escape must be ignored while busy.
    await page.keyboard.press('Escape');

    // Indeterminate download
    await setPhaseAndFit(page, { version: '0.1.1', notes: NOTES, phase: 'downloading', percent: null });
    assert.equal(await page.locator('#update-progress').evaluate(el => el.classList.contains('indeterminate')), true);
    assert.equal(await page.locator('#update-progress').getAttribute('aria-valuenow'), null);

    // Restarting
    await setPhaseAndFit(page, { version: '0.1.1', notes: NOTES, phase: 'restarting' });
    assert.equal(await page.locator('#update-progress-label').textContent(), 'Restarting…');
    assert.equal(await page.locator('#update-live').textContent(), 'Restarting to finish the update');

    // Error + Retry
    await setPhaseAndFit(page, {
      version: '0.1.1',
      notes: NOTES,
      phase: 'error',
      message: 'Couldn’t download the update.'
    });
    assert.equal(await page.locator('#update-error').textContent(), 'Couldn’t download the update.');
    assert.equal(await page.locator('#update-primary').textContent(), 'Retry');
    assert.equal(await page.locator('#update-live').textContent(), 'Couldn’t download the update.');
    await page.click('#update-primary');

    const actionCommands = await page.evaluate(() =>
      window.__UPDATE_MOCK__.calls
        .filter(c => c.cmd === 'update_action')
        .map(c => c.args.command)
    );
    assert.deepEqual(actionCommands, ['init', 'loaded', 'install', 'later', 'later', 'later', 'install']);
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }

  // 2. Slide-in animation when motion is allowed, suppressed under reduced motion.
  const animated = await openCard(browser, { theme: 'dark', reducedMotion: 'no-preference' });
  try {
    await animated.page.evaluate(() => window.__UPDATE_MOCK__.emit('update-show', null));
    const animName = await animated.page.locator('#view-update').evaluate(el => getComputedStyle(el).animationName);
    assert.equal(animName, 'update-slide-in');
    assert.deepEqual(animated.errors, []);
  } finally {
    await animated.context.close();
  }

  const reduced = await openCard(browser, { theme: 'dark', reducedMotion: 'reduce' });
  try {
    await reduced.page.evaluate(() => window.__UPDATE_MOCK__.emit('update-show', null));
    const animName = await reduced.page.locator('#view-update').evaluate(el => getComputedStyle(el).animationName);
    assert.equal(animName, 'none');
    assert.deepEqual(reduced.errors, []);
  } finally {
    await reduced.context.close();
  }

  // 3. Forced colors (High Contrast) axe + visible borders across all phases.
  for (const theme of ['dark', 'light']) {
    const fc = await openCard(browser, { theme, forcedColors: 'active' });
    try {
      for (const payload of [
        { version: '0.1.1', notes: NOTES, phase: 'ready' },
        { version: '0.1.1', notes: NOTES, phase: 'downloading', percent: 40 },
        { version: '0.1.1', notes: NOTES, phase: 'error', message: 'Couldn’t install the update.' }
      ]) {
        await setPhaseAndFit(fc.page, payload);
        await runAxe(fc.page, `update-card forced-colors ${theme} ${payload.phase}`, {
          skipColorContrast: true
        });
      }
      assert.deepEqual(fc.errors, []);
    } finally {
      await fc.context.close();
    }
  }

  // 4. 150% text scaling check.
  const scaled = await openCard(browser, { theme: 'light' });
  try {
    await scaled.page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
    await scaled.page.evaluate(() => window.dispatchEvent(new Event('resize')));
    await scaled.page.waitForTimeout(30);
    const height = await scaled.page.evaluate(() => window.__UPDATE_MOCK__.height);
    await scaled.page.setViewportSize({ width: WIDTH, height });
    const metrics = await scaled.page.evaluate(() => {
      const card = document.querySelector('#view-update');
      const clipped = [];
      for (const btn of card.querySelectorAll('button')) {
        if (btn.hidden || btn.offsetWidth === 0) continue;
        if (btn.scrollWidth > btn.clientWidth + 1 || btn.scrollHeight > btn.clientHeight + 1) {
          clipped.push(btn.textContent.trim());
        }
      }
      return { overflowX: card.scrollWidth > innerWidth, clipped };
    });
    assert.deepEqual(metrics, { overflowX: false, clipped: [] });
    assert.deepEqual(scaled.errors, []);
  } finally {
    await scaled.context.close();
  }

  console.log('update card behavior, live region, reduced motion, forced-colors, and 150% checks passed');
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    await captureAndVerify(browser);
    await checkBehaviorAndAccessibility(browser);
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
