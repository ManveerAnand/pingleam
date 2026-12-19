// NODE_PATH=%TEMP%/pg-uitest/node_modules node ui/tests/shortcuts.cjs
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');

async function audit(page) {
  const violations = await page.evaluate(async () => (await axe.run(document)).violations);
  assert.deepEqual(violations, []);
  assert(await page.locator('main:visible').evaluate(panel => panel.scrollWidth <= panel.clientWidth));
}

async function capture(page, name) {
  const height = await page.evaluate(() => window.__PINGLEAM_MOCK__.height);
  await page.setViewportSize({ width: 380, height });
  await page.mouse.move(0, 0);
  await page.screenshot({ path: path.join(__dirname, '../shots/shortcuts', name + '.png') });
}

async function run(browser, theme, forcedColors = 'none') {
  const page = await browser.newPage({
    reducedMotion: 'reduce', forcedColors, viewport: { width: 380, height: 520 }, deviceScaleFactor: 2
  });
  const errors = [];
  page.on('pageerror', e => errors.push(e));
  const mock = require('node:fs').readFileSync(path.join(__dirname, '../dev-mock.js'), 'utf8');
  await page.addInitScript({ content: `${mock}
      const invoke = window.__TAURI__.core.invoke;
      window.__TAURI__.core.invoke = async (cmd, args) => {
        if (cmd === 'set_hotkey' && args.accelerator === 'Alt+F9') throw Error('In use by another app');
        return invoke(cmd, args);
      };
  ` });
  const url = pathToFileURL(path.join(__dirname, '../index.html'));
  url.searchParams.set('theme', theme);
  await page.goto(url.href);
  await page.addScriptTag({ content: axe.source });
  const keys = name => page.locator(`.shortcut-keys[data-action="${name}"]`);
  const press = key => page.keyboard.press(key);
  const click = selector => page.locator(selector).click();
  const change = async (name, combo) => {
    await keys(name).click();
    assert.equal(await keys(name).getAttribute('aria-pressed'), 'true');
    await press(combo);
    assert.equal(await keys(name).getAttribute('aria-pressed'), 'false');
  };
  const help = () => page.locator('#shortcut-help').textContent();

  for (let i = 0; i < 3; i++) await click('#ob-next');
  assert.equal(await page.locator('#ob-next').textContent(), 'Keep these');
  assert.equal(await page.locator('.shortcut-row').count(), 8);
  assert.equal(await page.locator('button.shortcut-keys').count(), 0);
  assert.deepEqual(await keys('pin').locator('kbd').allTextContents(), ['Ctrl', 'Alt', 'Shift', 'P']);
  if (forcedColors === 'none') await capture(page, 'onboarding-' + theme);
  await audit(page);
  if (theme === 'dark') {
    await click('#ob-change');
    assert.equal(await page.locator('button.shortcut-keys').count(), 8);
    await press('Enter');
    await press('Control+ArrowRight');
    assert.equal(await keys('picker').textContent(), 'Ctrl →');
    await click('[data-step="1"].ob-dot');
    assert.equal(await page.locator('#ob-hint').textContent(), 'Ctrl →');
    await click('[data-step="4"].ob-dot');
  }
  await click('#ob-next');
  assert.equal(await page.evaluate(() => localStorage.getItem('pingleam.onboardingDone')), '1');
  await page.reload();
  await page.addScriptTag({ content: axe.source });
  await page.locator('#view-board').waitFor();
  await page.locator('#board-shortcuts-btn').press('Enter');
  if (forcedColors === 'none') await capture(page, 'settings-' + theme);
  await audit(page);
  await press('Enter');
  assert.equal(await keys('picker').getAttribute('aria-pressed'), 'true');
  await audit(page);
  await press('Escape');
  assert.equal(await keys('picker').getAttribute('aria-pressed'), 'false');
  assert(await page.locator('#view-shortcuts').isVisible());
  await keys('pin').click();
  await press('Tab');
  assert(await page.locator('.shortcut-reset:focus').count());
  await keys('pin').click();
  await page.evaluate(() => window.dispatchEvent(new Event('blur')));
  assert.equal(await keys('pin').getAttribute('aria-pressed'), 'false');
  await keys('pin').click();
  await page.evaluate(() => window.__PINGLEAM_MOCK__.emit('recorder-ended'));
  assert.equal(await keys('pin').getAttribute('aria-pressed'), 'false');
  await change('pin', 'x');
  assert.equal(await help(), 'Add Ctrl, Alt or Win');
  await change('pin', 'Control+Alt+Shift+U');
  assert.match(await help(), /Already used/);
  await keys('pin').click();
  await page.evaluate(() => window.__PINGLEAM_MOCK__.emit('shortcut-recorded', 'Ctrl+Alt+Shift+U'));
  assert.match(await help(), /Already used/);
  await change('pin', 'Alt+F9');
  assert.equal(await help(), 'In use by another app');
  assert.equal(await keys('pin').textContent(), 'Ctrl Alt Shift P');
  await change('unpinAll', 'Delete');
  assert.equal(await help(), 'Unpin all needs a shortcut');
  assert.equal(await keys('unpinAll').textContent(), 'Ctrl Alt Shift Backspace');
  await audit(page);
  await change('pin', 'Control+Alt+F7');
  assert.deepEqual(await keys('pin').locator('kbd').allTextContents(), ['Ctrl', 'Alt', 'F7']);
  await change('pin', 'Backspace');
  assert.equal(await keys('pin').textContent(), 'None');
  await click('[aria-label="Reset Pin in front"]');
  assert.equal(await keys('pin').textContent(), 'Ctrl Alt Shift P');
  await change('picker', 'Delete');
  await change('toggle', 'Alt+F8');
  await change('increase', 'Control+ArrowUp');
  await press('Escape');
  assert(await page.locator('#board-shortcuts-btn:focus').count());
  assert.equal(await page.locator('#board-pick-btn').getAttribute('data-tooltip'), 'Pick a window');
  assert.equal(await page.locator('.ghost-btn').first().getAttribute('aria-description'), 'Alt+F8');
  assert.match(await page.locator('.opacity-slider').first().getAttribute('data-tooltip'), /Ctrl\+↑/);
  await click('#board-shortcuts-btn');
  await click('#reset-all');
  assert.equal(await keys('picker').textContent(), 'Ctrl Alt Shift W');
  assert.equal(await keys('toggle').textContent(), 'Ctrl Alt Shift T');
  await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
  await audit(page);
  const counts = await page.evaluate(() => {
    const calls = window.__PINGLEAM_MOCK__.callLog;
    return ['pause_hotkeys', 'resume_hotkeys'].map(cmd => calls.filter(c => c.cmd === cmd).length);
  });
  assert(counts[0] > 0);
  assert.equal(counts[0], counts[1]);
  // The flyout receives the native event even though a different WebView
  // issued the edit. Verify the already-mounted buttons and card update.
  url.searchParams.set('view', 'flyout');
  await page.goto(url.href);
  await page.locator('#view-flyout .pinned-card').first().waitFor();
  await page.evaluate(async () => {
    const original = await window.__TAURI__.core.invoke('get_hotkeys');
    window.__PINGLEAM_MOCK__.emit('hotkeys-changed', {
      ...original, unpin: '', clickThrough: 'Alt+F6', peek: 'Win+Shift+Y'
    });
  });
  assert.equal(await page.locator('#flyout-peek-btn').getAttribute('data-tooltip'), 'Peek · Win+Shift+Y');
  assert.equal(await page.locator('.ghost-btn').first().getAttribute('aria-description'), 'Alt+F6');
  assert.equal(await page.locator('.unpin-btn').first().getAttribute('data-tooltip'), 'Unpin');
  assert.deepEqual(errors, []);
  await page.close();
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    await run(browser, 'dark');
    await run(browser, 'light');
    await run(browser, 'dark', 'active');
    console.log('Shortcut settings, onboarding, keyboard, errors, forced colors, 150% and axe passed');
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
