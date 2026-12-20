// Run with "node ui/tests/a11y.cjs" and Playwright + Chromium + axe-core available.
// Uses only headless Chromium DOM events. No Tauri process or OS input is involved.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');
const { windows } = require('../../src-tauri/tauri.conf.json').app;

const mockSource = fs.readFileSync(path.resolve(__dirname, '../dev-mock.js'), 'utf8');
const appCss = fs.readFileSync(path.resolve(__dirname, '../app.css'), 'utf8');
const mainUrl = pathToFileURL(path.resolve(__dirname, '../index.html'));
const pickerUrl = pathToFileURL(path.resolve(__dirname, '../picker/index.html'));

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

async function waitStatus(page, expected) {
  await page.waitForFunction(
    text => (document.getElementById('sr-status')?.textContent || '').trim() === text,
    expected,
    { timeout: 2000 }
  );
}

async function createPanelPage(browser, { forcedColors = 'none', reducedMotion = 'reduce', onboarding = false } = {}) {
  const context = await browser.newContext({ forcedColors, reducedMotion });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', err => errors.push(err));
  await page.addInitScript({ content: mockSource });
  if (!onboarding) {
    await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
  } else {
    await page.addInitScript(() => localStorage.removeItem('pingleam.onboardingDone'));
  }
  return { context, page, errors };
}

async function checkAxeMatrix(browser) {
  const configs = [
    { theme: 'dark', forcedColors: 'none', name: 'dark' },
    { theme: 'light', forcedColors: 'none', name: 'light' },
    { theme: 'dark', forcedColors: 'active', name: 'forced-colors-dark' },
    { theme: 'light', forcedColors: 'active', name: 'forced-colors-light' }
  ];

  for (const cfg of configs) {
    for (const win of windows) {
      const { context, page, errors } = await createPanelPage(browser, {
        forcedColors: cfg.forcedColors
      });
      try {
        await page.setViewportSize({ width: win.width, height: 560 });
        const url = new URL(mainUrl.href);
        const search = { view: win.label, theme: cfg.theme };
        if (cfg.forcedColors === 'active') search.acrylic = 'preview';
        url.search = new URLSearchParams(search);
        await page.goto(url.href);
        await page.waitForSelector('.pinned-card');

        const isForced = cfg.forcedColors === 'active';
        const hasAcrylic = await page.evaluate(() => document.documentElement.classList.contains('acrylic'));
        assert.equal(hasAcrylic, false, `${win.label} ${cfg.name} opaque fallback active`);

        // Check with 3 pins
        const passesPopulated = await runAxe(page, `${win.label} ${cfg.name} populated`, {
          skipColorContrast: isForced
        });
        assert(passesPopulated > 0);

        // Check forced-colors visible borders, switch contrast, focus ring, and slider track/thumb rules
        if (isForced) {
          const slider = page.locator('.panel:not([hidden]) .opacity-slider').first();
          await slider.focus();
          const fcStyles = await page.evaluate(() => {
            const body = getComputedStyle(document.body);
            const btn = getComputedStyle(document.querySelector('.panel:not([hidden]) button'));
            const sw = getComputedStyle(document.querySelector('.panel:not([hidden]) .off-record .switch'));
            const sliderEl = document.querySelector('.panel:not([hidden]) .opacity-slider');
            const sliderRect = sliderEl.getBoundingClientRect();
            const sliderStyle = getComputedStyle(sliderEl);
            return {
              matches: matchMedia('(forced-colors: active)').matches,
              bodyBorder: parseFloat(body.borderTopWidth),
              btnBorder: parseFloat(btn.borderTopWidth),
              switchBorder: parseFloat(sw.borderTopWidth),
              sliderHeight: sliderRect.height,
              sliderOutline: parseFloat(sliderStyle.outlineWidth)
            };
          });
          assert(fcStyles.matches, 'forced-colors media query matches');
          assert(fcStyles.bodyBorder >= 1, 'body border visible in forced colors');
          assert(fcStyles.btnBorder >= 1, 'button border visible in forced colors');
          assert(fcStyles.switchBorder >= 1, 'switch border visible in forced colors');
          assert(fcStyles.sliderHeight >= 16, 'slider rendered with visible height');
          assert(fcStyles.sliderOutline >= 2, 'focused slider shows visible focus ring in forced colors');
          const forcedBlock = appCss.slice(appCss.indexOf('@media (forced-colors: active)'));
          assert(forcedBlock.includes('::-webkit-slider-runnable-track'), 'forced-colors track style defined');
          assert(forcedBlock.includes('::-webkit-slider-thumb'), 'forced-colors thumb style defined');
        }

        // Check with error toast visible
        await page.evaluate(() => window.__PINGLEAM_MOCK__.triggerError('Admin window cannot be pinned.'));
        await page.waitForSelector('#toast:not([hidden])');
        await runAxe(page, `${win.label} ${cfg.name} toast`, { skipColorContrast: isForced });
        await page.click('#toast-close');

        // Check with remembered active row + dimmed closed remembered row
        await page.evaluate(() => {
          window.__PINGLEAM_MOCK__.setRemembered([
            { exe: 'Obsidian.exe', name: 'Obsidian', icon: '', opacity: 82, clickThrough: false, offRecord: false, chromium: true },
            { exe: 'C:\\Windows\\System32\\calc.exe', name: 'Calculator', icon: '', opacity: 70, clickThrough: true, offRecord: false, chromium: false }
          ]);
        });
        await page.waitForSelector('.remembered-card');
        await runAxe(page, `${win.label} ${cfg.name} remembered`, { skipColorContrast: isForced });

        // Check with Restart live icon, busy and failed states
        await page.evaluate(() => {
          window.__PINGLEAM_MOCK__.setRows([
            { hwnd: 701, title: 'ChatGPT', exe: 'ChatGPT.exe', icon: '', opacity: 80, clickThrough: false, offRecord: true, remembered: false, canRestartLive: true },
            { hwnd: 702, title: 'Claude', exe: 'Claude.exe', icon: '', opacity: 80, clickThrough: false, offRecord: true, remembered: false, canRestartLive: true, restartState: 'closing', restarting: true }
          ]);
        });
        await page.waitForSelector('.restart-live-btn.is-busy');
        await runAxe(page, `${win.label} ${cfg.name} restart-live`, { skipColorContrast: isForced });
        await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([
          { hwnd: 702, title: 'Claude', exe: 'Claude.exe', opacity: 80, offRecord: true,
            restarting: true, restartState: 'failed', restartError: "Couldn't restart app." }
        ]));
        await runAxe(page, `${win.label} ${cfg.name} restart-error`, { skipColorContrast: isForced });

        // Check empty state (with dimmed remembered row, then completely empty)
        await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([]));
        await runAxe(page, `${win.label} ${cfg.name} empty-with-remembered`, { skipColorContrast: isForced });
        await page.evaluate(() => window.__PINGLEAM_MOCK__.setRemembered([]));
        await runAxe(page, `${win.label} ${cfg.name} empty`, { skipColorContrast: isForced });
        assert.deepEqual(errors, []);
      } finally {
        await context.close();
      }
    }

    // Check onboarding view in all themes + forced colors
    const { context, page, errors } = await createPanelPage(browser, {
      forcedColors: cfg.forcedColors,
      onboarding: true
    });
    try {
      await page.setViewportSize({ width: 380, height: 340 });
      const url = new URL(mainUrl.href);
      url.search = new URLSearchParams({ view: 'main', theme: cfg.theme });
      await page.goto(url.href);
      await page.waitForSelector('#view-onboarding:not([hidden])');
      await runAxe(page, `onboarding ${cfg.name}`, { skipColorContrast: cfg.forcedColors === 'active' });
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  }
  console.log('axe matrix passed (main, flyout, onboarding x dark, light, forced-colors)');
}

async function checkScreenReaderAndKeyboard(browser) {
  const { context, page, errors } = await createPanelPage(browser);
  try {
    await page.setViewportSize({ width: 380, height: 560 });
    const url = new URL(mainUrl.href);
    url.search = new URLSearchParams({ view: 'main', theme: 'dark' });
    await page.goto(url.href);
    await page.waitForSelector('.pinned-card');

    // 1. Every visible icon button has an accessible name; rows are listitems named by window title
    const ariaAudit = await page.evaluate(() => {
      const panel = document.querySelector('#view-board');
      const buttons = Array.from(panel.querySelectorAll('button')).filter(b => !b.hidden && b.offsetWidth > 0);
      const unnamed = buttons.filter(b => {
        const label = (b.getAttribute('aria-label') || b.textContent || '').trim();
        return !label;
      });
      const items = Array.from(panel.querySelectorAll('[role="listitem"]')).map(item => {
        const labelledBy = item.getAttribute('aria-labelledby');
        const name = labelledBy ? (document.getElementById(labelledBy)?.textContent || '').trim() : '';
        return {
          tabIndex: item.tabIndex,
          name
        };
      });
      const sliders = Array.from(panel.querySelectorAll('input[type="range"]')).map(s => ({
        value: s.value,
        valuetext: s.getAttribute('aria-valuetext'),
        label: s.getAttribute('aria-label')
      }));
      const switches = Array.from(panel.querySelectorAll('[role="switch"]')).map(s => ({
        cls: s.className,
        checked: s.getAttribute('aria-checked'),
        hasPressed: s.hasAttribute('aria-pressed'),
        label: s.getAttribute('aria-label')
      }));
      return { unnamedCount: unnamed.length, items, sliders, switches };
    });

    assert.equal(ariaAudit.unnamedCount, 0, 'every button must have an accessible name');
    assert.deepEqual(ariaAudit.items, [
      { tabIndex: 0, name: 'Keynote Script — Obsidian' },
      { tabIndex: 0, name: 'Q4 Metrics.pdf' },
      { tabIndex: 0, name: 'Call Notes — Notepad' }
    ]);
    assert.equal(ariaAudit.sliders[1].valuetext, 'Opacity 64 percent');
    assert(ariaAudit.sliders.every(s => /^Opacity \d+ percent$/.test(s.valuetext)));
    assert.equal(ariaAudit.switches.length, 9, '3 remember + 3 click-through + 3 off-record switches');
    assert(ariaAudit.switches.every(s => (s.checked === 'true' || s.checked === 'false') && !s.hasPressed));

    // 2. Full tab order visits interactive controls with visible focus
    const visited = [];
    for (let i = 0; i < 20; i++) {
      await page.keyboard.press('Tab');
      const active = await page.evaluate(() => {
        const el = document.activeElement;
        if (!el || el === document.body) return null;
        const style = getComputedStyle(el);
        return {
          tag: el.tagName,
          id: el.id || el.className,
          outlineWidth: parseFloat(style.outlineWidth),
          outlineStyle: style.outlineStyle
        };
      });
      if (active) {
        assert(active.outlineWidth >= 2 && active.outlineStyle !== 'none',
          `visible focus ring on ${active.tag}.${active.id}`);
        visited.push(active.id);
      }
    }
    assert(visited.includes('board-theme-btn'));
    assert(visited.includes('board-pick-btn'));
    assert(visited.includes('pinned-card'));
    assert(visited.includes('opacity-slider'));

    // 3. Slider keyboard controls: ArrowRight/Left/Up/Down, PageUp/PageDown, Home, End
    const slider = page.locator('.pinned-card').nth(1).locator('.opacity-slider');
    await slider.focus();
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 64 percent');
    await page.keyboard.press('ArrowRight');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 65 percent');
    await page.keyboard.press('ArrowUp');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 66 percent');
    await page.keyboard.press('ArrowLeft');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 65 percent');
    await page.keyboard.press('ArrowDown');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 64 percent');
    await page.keyboard.press('PageUp');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 74 percent');
    await page.keyboard.press('PageDown');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 64 percent');
    await page.keyboard.press('Home');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 15 percent');
    await page.keyboard.press('End');
    assert.equal(await slider.getAttribute('aria-valuetext'), 'Opacity 100 percent');

    // 4. Live region announcements: Off-record on/off, Click-through on/off, Pin, Delete unpin, Unpin all
    const firstOffRecord = page.locator('.pinned-card').first().locator('.off-record');
    await firstOffRecord.click();
    await waitStatus(page, 'Off-record on');
    await firstOffRecord.click();
    await waitStatus(page, 'Off-record off');

    const firstGhost = page.locator('.pinned-card').first().locator('.ghost-btn');
    await firstGhost.click();
    await waitStatus(page, 'Click-through on');

    const firstRemember = page.locator('.pinned-card').first().locator('.remember-btn');
    await firstRemember.click();
    await waitStatus(page, 'Remember on');
    await firstRemember.click();
    await waitStatus(page, 'Remember off');

    // Pick a window -> announces Pinned <title>
    await page.click('#board-pick-btn');
    await waitStatus(page, 'Pinned Untitled — Notepad');

    // Delete on a focused row unpins it, announces Unpinned, and keeps focus inside the list
    const firstCard = page.locator('.pinned-card').first();
    await firstCard.focus();
    await page.keyboard.press('Delete');
    await waitStatus(page, 'Unpinned');
    assert.equal(await page.locator('.pinned-card').count(), 3);
    const focusAfterDelete = await page.evaluate(() => document.activeElement?.className || '');
    assert.equal(focusAfterDelete, 'pinned-card', 'focus moves cleanly to the next row after Delete');

    // Unpin all announces All windows unpinned
    await page.click('#board-unpin-all');
    await waitStatus(page, 'All windows unpinned');
    assert.equal(await page.locator('.pinned-card').count(), 0);

    // Dimmed remembered card supports Delete to forget and moves focus back to Pick
    await page.evaluate(() => {
      window.__PINGLEAM_MOCK__.setRemembered([
        { exe: 'Notepad.exe', name: 'Notepad', icon: '', opacity: 80, clickThrough: false, offRecord: false }
      ]);
    });
    const dimmedCard = page.locator('.remembered-card').first();
    await dimmedCard.focus();
    await page.keyboard.press('Delete');
    await waitStatus(page, 'Remember off');
    assert.equal(await page.locator('.remembered-card').count(), 0);
    const focusAfterForget = await page.evaluate(() => document.activeElement?.id || '');
    assert.equal(focusAfterForget, 'board-pick-btn');

    // 5. Reduced motion respected
    const reducedCheck = await page.evaluate(() => {
      const btn = getComputedStyle(document.querySelector('#board-pick-btn'));
      return btn.transitionDuration;
    });
    assert.equal(reducedCheck, '0s');

    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }

  // 6. Escape closes flyout
  const flyout = await createPanelPage(browser);
  try {
    await flyout.page.setViewportSize({ width: 320, height: 420 });
    const url = new URL(mainUrl.href);
    url.search = new URLSearchParams({ view: 'flyout', theme: 'light' });
    await flyout.page.goto(url.href);
    await flyout.page.waitForSelector('.pinned-card');
    await flyout.page.keyboard.press('Escape');
    const hid = await flyout.page.evaluate(() =>
      window.__PINGLEAM_MOCK__.callLog.some(entry => entry.cmd === 'hide_flyout')
    );
    assert(hid, 'Escape in flyout invokes hide_flyout');
    assert.deepEqual(flyout.errors, []);
  } finally {
    await flyout.context.close();
  }

  console.log('screen reader, ARIA, keyboard, live region, and Escape checks passed');
}

async function checkTextScaling150(browser) {
  for (const win of windows) {
    const { context, page, errors } = await createPanelPage(browser);
    try {
      await page.setViewportSize({ width: win.width, height: 560 });
      const url = new URL(mainUrl.href);
      url.search = new URLSearchParams({ view: win.label, theme: 'dark' });
      await page.goto(url.href);
      await page.waitForSelector('.pinned-card');

      // Emulate Windows Text Size 150% (scales root rem from 16px to 24px).
      await page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
      await page.evaluate(() => window.dispatchEvent(new Event('focus')));
      const height = await page.evaluate(() => window.__PINGLEAM_MOCK__.height || 560);
      await page.setViewportSize({ width: win.width, height: Math.min(700, height) });

      const metrics = await page.evaluate(() => {
        const panel = document.querySelector('.panel:not([hidden])');
        const clipped = [];
        for (const el of panel.querySelectorAll('button, .opacity-value, .hint')) {
          if (el.hidden || el.offsetWidth === 0) continue;
          const style = getComputedStyle(el);
          if (style.overflow === 'hidden' && el.scrollHeight > el.clientHeight + 1) {
            clipped.push({ text: el.textContent.trim(), h: el.clientHeight, sh: el.scrollHeight });
          }
          if (el.scrollWidth > el.clientWidth + 1 && !el.classList.contains('card-title')) {
            clipped.push({ text: el.textContent.trim(), w: el.clientWidth, sw: el.scrollWidth });
          }
        }
        return {
          bodyFontSize: parseFloat(getComputedStyle(document.body).fontSize),
          horizontalOverflow: panel.scrollWidth > innerWidth,
          clipped
        };
      });

      assert(metrics.bodyFontSize >= 20, `${win.label} font scales to 150% (got ${metrics.bodyFontSize})`);
      assert.equal(metrics.horizontalOverflow, false, `${win.label} has no horizontal overflow at 150%`);
      assert.deepEqual(metrics.clipped, [], `${win.label} has no clipped controls at 150%`);
      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  }

  // Also check onboarding at 150% text size
  const ob = await createPanelPage(browser, { onboarding: true });
  try {
    await ob.page.setViewportSize({ width: 380, height: 420 });
    const url = new URL(mainUrl.href);
    url.search = new URLSearchParams({ view: 'main', theme: 'light' });
    await ob.page.goto(url.href);
    await ob.page.waitForSelector('#view-onboarding:not([hidden])');
    await ob.page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
    const obMetrics = await ob.page.evaluate(() => {
      const panel = document.querySelector('#view-onboarding');
      return {
        overflow: panel.scrollWidth > innerWidth,
        nextClipped: document.querySelector('#ob-next').scrollHeight > document.querySelector('#ob-next').clientHeight + 1
      };
    });
    assert.deepEqual(obMetrics, { overflow: false, nextClipped: false });
    assert.deepEqual(ob.errors, []);
  } finally {
    await ob.context.close();
  }
  console.log('150% text scaling checks passed (main, flyout, and onboarding)');
}

async function checkPickerAccessibility(browser) {
  const configs = [
    { theme: 'dark', forcedColors: 'none', name: 'dark' },
    { theme: 'light', forcedColors: 'none', name: 'light' },
    { theme: 'dark', forcedColors: 'active', name: 'forced-colors' }
  ];

  for (const cfg of configs) {
    const context = await browser.newContext({
      forcedColors: cfg.forcedColors,
      reducedMotion: 'reduce'
    });
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', err => errors.push(err));
    await page.addInitScript(theme => {
      localStorage.setItem('pingleam.theme', theme);
      window.__PICKER_CALLS__ = [];
      window.__TAURI__ = {
        core: {
          async invoke(cmd, args) {
            window.__PICKER_CALLS__.push({ cmd, args: args || null });
          }
        }
      };
    }, cfg.theme);

    try {
      await page.setViewportSize({ width: 1280, height: 720 });
      await page.goto(pickerUrl.href);
      await page.waitForSelector('#cancel-btn');

      // Simulate candidate selection painted from Rust
      await page.evaluate(() => {
        window.paintPicker([
          { left: 120, top: 100, width: 640, height: 420 },
          { title: 'Notepad', icon: null, keyboard: true, index: 1, total: 3 },
          'Notepad, 1 of 3'
        ]);
      });
      await waitStatus(page, 'Notepad, 1 of 3');
      assert.equal(await page.locator('#chip-action').textContent(), 'Enter');

      // Run axe-core on picker overlay
      await runAxe(page, `picker ${cfg.name}`, {
        skipColorContrast: cfg.forcedColors === 'active'
      });

      if (cfg.forcedColors === 'active') {
        const fc = await page.evaluate(() => ({
          bodyBg: getComputedStyle(document.body).backgroundColor,
          frameBorder: parseFloat(getComputedStyle(document.querySelector('#frame')).borderTopWidth),
          chipBorder: parseFloat(getComputedStyle(document.querySelector('#chip')).borderTopWidth),
          btnBorder: parseFloat(getComputedStyle(document.querySelector('#cancel-btn')).borderTopWidth)
        }));
        assert.equal(fc.bodyBg, 'rgba(0, 0, 0, 0)', 'picker overlay stays transparent in forced colors');
        assert(fc.frameBorder >= 2 && fc.chipBorder >= 2 && fc.btnBorder >= 2);
      }

      // Keyboard cycling, Enter to confirm, Escape to cancel
      await page.keyboard.press('Tab');
      await page.keyboard.press('Shift+Tab');
      await page.keyboard.press('ArrowDown');
      await page.keyboard.press('ArrowUp');
      await page.keyboard.press('ArrowRight');
      await page.keyboard.press('ArrowLeft');
      await page.keyboard.press('Enter');
      await page.keyboard.press('Escape');

      const calls = await page.evaluate(() => window.__PICKER_CALLS__);
      assert.deepEqual(calls, [
        { cmd: 'picker_key', args: { action: 'next' } },
        { cmd: 'picker_key', args: { action: 'prev' } },
        { cmd: 'picker_key', args: { action: 'next' } },
        { cmd: 'picker_key', args: { action: 'prev' } },
        { cmd: 'picker_key', args: { action: 'next' } },
        { cmd: 'picker_key', args: { action: 'prev' } },
        { cmd: 'picker_key', args: { action: 'confirm' } },
        { cmd: 'finish_picker', args: { click: null } }
      ]);

      // Verify outline moves and announcement updates on second candidate
      await page.evaluate(() => {
        window.paintPicker([
          { left: 300, top: 180, width: 500, height: 340 },
          { title: 'Obsidian', icon: null, keyboard: true, index: 2, total: 3 },
          'Obsidian, 2 of 3'
        ]);
      });
      await waitStatus(page, 'Obsidian, 2 of 3');
      const frameLeft = await page.locator('#frame').evaluate(el => el.style.left);
      assert.equal(frameLeft, '300px');

      // Reduced motion disables pulse animation
      const anim = await page.locator('#frame').evaluate(el => getComputedStyle(el).animationName);
      assert.equal(anim, 'none');

      // 150% text scaling on picker chip and cancel button
      await page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
      const chipClip = await page.evaluate(() => {
        const chip = document.querySelector('#chip');
        const btn = document.querySelector('#cancel-btn');
        return {
          chipClipped: chip.scrollHeight > chip.clientHeight + 1,
          btnClipped: btn.scrollHeight > btn.clientHeight + 1
        };
      });
      assert.deepEqual(chipClip, { chipClipped: false, btnClipped: false });

      assert.deepEqual(errors, []);
    } finally {
      await context.close();
    }
  }
  console.log('picker accessibility, keyboard cycling, forced-colors, and 150% checks passed');
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    await checkAxeMatrix(browser);
    await checkScreenReaderAndKeyboard(browser);
    await checkTextScaling150(browser);
    await checkPickerAccessibility(browser);
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
