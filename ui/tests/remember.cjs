// Run with "node ui/tests/remember.cjs" and Playwright + Chromium + axe-core available.
// Verifies the Remember bookmark toggle and dimmed remembered-app rows and writes
// dark/light screenshots into ui/shots/remember/.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');

const mockSource = fs.readFileSync(path.resolve(__dirname, '../dev-mock.js'), 'utf8');
const indexUrl = pathToFileURL(path.resolve(__dirname, '../index.html'));
const shotsDir = path.resolve(__dirname, '../shots/remember');

async function runAxe(page, label) {
  const hasAxe = await page.evaluate(() => typeof window.axe === 'object');
  if (!hasAxe) {
    await page.addScriptTag({ content: axe.source });
  }
  const results = await page.evaluate(() => window.axe.run(document));
  if (results.violations.length > 0) {
    assert.fail(`axe violations in ${label}:\n${JSON.stringify(results.violations, null, 2)}`);
  }
}

async function capture(browser, view, width, theme) {
  const context = await browser.newContext({
    deviceScaleFactor: 2,
    reducedMotion: 'reduce',
    viewport: { width, height: 520 }
  });
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', err => errors.push(err));
  await page.addInitScript({ content: mockSource });
  await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));

  try {
    const url = new URL(indexUrl.href);
    url.search = new URLSearchParams({ view, theme });
    await page.goto(url.href);
    await page.waitForSelector('.pinned-card');

    // Keep 2 active pins (Obsidian remembered ON, SumatraPDF remembered OFF)
    // and unpin Notepad after remembering it so it renders as a dimmed row.
    await page.evaluate(async () => {
      await window.__TAURI__.core.invoke('set_remember', { hwnd: 1001, on: true });
      await window.__TAURI__.core.invoke('set_remember', { hwnd: 1003, on: true });
      await window.__TAURI__.core.invoke('unpin', { hwnd: 1003 });
    });
    await page.waitForSelector('.remembered-card');

    const height = await page.evaluate(() => window.__PINGLEAM_MOCK__.height);
    await page.setViewportSize({ width, height });

    assert.equal(await page.locator('.pinned-card').count(), 2);
    assert.equal(await page.locator('.remembered-card').count(), 1);
    assert.equal(
      await page.locator('.pinned-card').first().locator('.remember-btn').getAttribute('aria-checked'),
      'true'
    );
    assert.equal(
      await page.locator('.pinned-card').nth(1).locator('.remember-btn').getAttribute('aria-checked'),
      'false'
    );
    assert.equal(
      await page.locator('.remembered-card .remember-btn').getAttribute('aria-checked'),
      'true'
    );

    await runAxe(page, `${view}-${theme}`);
    const file = path.join(shotsDir, `${view === 'main' ? 'board' : view}-${theme}.png`);
    await page.screenshot({ path: file });
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }
}

(async () => {
  fs.mkdirSync(shotsDir, { recursive: true });
  const browser = await chromium.launch({ headless: true });
  try {
    for (const theme of ['dark', 'light']) {
      await capture(browser, 'main', 380, theme);
      await capture(browser, 'flyout', 320, theme);
    }
    console.log('remember toggle screenshots and dark/light axe checks passed');
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
