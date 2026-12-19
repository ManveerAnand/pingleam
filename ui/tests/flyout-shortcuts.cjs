// NODE_PATH=%TEMP%/pg-uitest/node_modules node ui/tests/flyout-shortcuts.cjs
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');

async function audit(page) {
  await page.addScriptTag({ content: axe.source });
  assert.deepEqual(await page.evaluate(async () => (await axe.run(document)).violations), []);
}

async function check(browser, theme, forcedColors = 'none') {
  const context = await browser.newContext({
    deviceScaleFactor: 2, reducedMotion: 'reduce', forcedColors, viewport: { width: 380, height: 540 }
  });
  context.setDefaultTimeout(5000);
  await context.addInitScript({ path: path.join(__dirname, '../dev-mock.js') });
  const errors = [];
  const board = await context.newPage();
  const flyout = await context.newPage();
  for (const [page, view] of [[board, 'main'], [flyout, 'flyout']]) {
    page.on('pageerror', error => errors.push(error));
    const url = pathToFileURL(path.join(__dirname, '../index.html'));
    url.search = new URLSearchParams({ view, theme });
    await page.goto(url.href);
    await page.evaluate(async () => {
      const rows = await window.__TAURI__.core.invoke('list_pinned');
      window.__PINGLEAM_MOCK__.setRows(rows.slice(0, 1));
    });
  }
  // Rust broadcasts each successful edit to both WebViews. Forward the
  // actual mock event from the editor to the already-mounted tray window.
  await board.exposeFunction('sendToFlyout', payload =>
    flyout.evaluate(keys => window.__PINGLEAM_MOCK__.emit('hotkeys-changed', keys), payload));
  await board.evaluate(() => window.__TAURI__.event.listen('hotkeys-changed', event => {
    window.delivered = window.sendToFlyout(event.payload);
  }));
  const change = async (action, combo) => {
    await board.locator(`button.shortcut-keys[data-action="${action}"]`).click();
    await board.keyboard.press(combo);
    await board.evaluate(() => window.delivered);
  };

  const height = await flyout.evaluate(() => window.__PINGLEAM_MOCK__.height);
  await flyout.setViewportSize({ width: 320, height });
  await audit(flyout);
  if (forcedColors === 'none') {
    await flyout.screenshot({ path: path.join(__dirname, '../shots/flyout-shortcuts', theme + '.png') });
  }
  const button = flyout.getByRole('button', { name: 'Shortcuts', exact: true });
  await flyout.keyboard.press('Tab');
  assert(await button.evaluate(el => el.matches(':focus-visible') && el.nextElementSibling.id === 'flyout-open-board'));
  assert.equal(await flyout.locator('#tooltip:visible').textContent(), 'Shortcuts');
  await flyout.keyboard.press('Enter');
  await board.locator('#view-onboarding button.shortcut-keys:focus').waitFor();
  assert.deepEqual(await flyout.evaluate(() => window.__PINGLEAM_MOCK__.callLog
    .map(entry => entry.cmd).slice(-2)), ['open_main', 'hide_flyout']);
  await change('picker', 'Alt+F6');
  await change('increase', 'Control+ArrowUp');
  await change('decrease', 'Control+ArrowDown');
  await change('unpinAll', 'Alt+F7');
  for (const [step, hint] of [[1, 'Alt F6'], [2, 'Ctrl ↑/↓'], [3, 'Alt F7']]) {
    await board.locator(`.ob-dot[data-step="${step}"]`).click();
    assert.equal(await board.locator('#ob-hint').textContent(), hint);
  }
  await board.locator('#ob-skip').click();

  await button.click();
  await board.locator('#view-shortcuts button.shortcut-keys:focus').waitFor();
  await audit(board);
  await flyout.locator('#flyout-peek-btn').hover();
  await change('peek', 'Alt+F8');
  assert.equal(await flyout.locator('#tooltip:visible').textContent(), 'Peek · Alt+F8');
  await change('picker', 'Alt+F9');
  await change('unpinAll', 'Alt+F10');
  await change('toggle', 'Control+F6');
  await change('unpin', 'Control+F7');
  await change('increase', 'Alt+ArrowUp');
  await change('decrease', 'Alt+ArrowDown');
  for (const [page, view] of [[board, 'board'], [flyout, 'flyout']]) {
    for (const [selector, label, key] of [
      ['.pick', 'Pick a window', 'Alt+F9'], ['.peek-btn', 'Peek', 'Alt+F8'],
      ['.unpin-all', 'Unpin all', 'Alt+F10'], ['.ghost-btn', 'Click-through', 'Ctrl+F6'],
      ['.unpin-btn', 'Unpin', 'Ctrl+F7'], ['.opacity-slider', 'Opacity', 'Alt+↑/↓']
    ]) {
      const control = page.locator(`#view-${view} ${selector}`);
      assert.equal(await control.getAttribute('data-tooltip'), `${label} · ${key}`);
      assert.equal(await control.getAttribute('aria-description'), key);
    }
    await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([]));
  }
  await change('pin', 'Control+F8');
  for (const [page, view] of [[board, 'board'], [flyout, 'flyout']]) {
    assert.equal(await page.locator(`#${view}-hint`).textContent(), 'or press Ctrl F8 on any window');
  }
  await change('pin', 'Delete');
  await board.keyboard.press('Escape');
  assert(await board.locator('#board-shortcuts-btn:focus').count());
  assert(await board.locator('#board-hint').isHidden());
  assert(await flyout.locator('#flyout-hint').isHidden());
  assert.deepEqual(errors, []);
  await context.close();
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    await check(browser, 'dark');
    await check(browser, 'light');
    await check(browser, 'dark', 'active');
    console.log('Flyout navigation, live shortcuts in both windows, onboarding and axe passed');
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
