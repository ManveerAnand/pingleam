// Run with "node ui/tests/panels.cjs" and Playwright + Chromium available.
// Uses only browser DOM events. No Tauri process or OS input is involved.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { windows } = require('../../src-tauri/tauri.conf.json').app;

async function check(page, { label, width }, theme) {
  await page.setViewportSize({ width, height: 300 });
  const url = pathToFileURL(path.resolve(__dirname, '../index.html'));
  url.search = new URLSearchParams({ view: label, theme, acrylic: 'preview' });
  await page.goto(url.href);
  const rows = await page.evaluate(() => window.__TAURI__.core.invoke('list_pinned'));
  const size = async count => {
    const content = await page.evaluate(({ count, rows }) => {
      const mock = window.__PINGLEAM_MOCK__;
      mock.setRows(Array.from({ length: count }, (_, i) => ({ ...rows[i % rows.length], hwnd: i + 1 })));
      return mock.height;
    }, { count, rows });
    await page.setViewportSize({ width, height: Math.min(560, content) });
    const bounds = await page.evaluate(() => {
      const panel = document.querySelector('.panel:not([hidden])');
      const list = panel.querySelector('.card-list');
      return {
        overflow: panel.scrollWidth > innerWidth || panel.scrollHeight > innerHeight,
        scrolling: list.scrollHeight > list.clientHeight,
        preview: !!document.querySelector('.off-record')
      };
    });
    assert.deepEqual(bounds, { overflow: false, scrolling: content > 560, preview: false });
    return content;
  };

  const empty = await size(0);
  const single = await size(1);
  const pair = await size(2);
  const triple = await size(3);
  assert(empty < single && single < pair);
  assert.equal(triple - pair, pair - single);
  assert(await size(18) > 560);
  assert.equal(await size(1), single);
  assert(await page.locator('html').evaluate(el => el.classList.contains('acrylic')));

  for (const anchor of await page.locator('.panel:not([hidden]) [data-tooltip]:visible').all()) {
    await anchor.dispatchEvent('pointerover');
    const visible = await page.locator('#tooltip').evaluate(tip => {
      const r = tip.getBoundingClientRect();
      tip.style.pointerEvents = 'auto';
      const hit = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2);
      tip.style.pointerEvents = '';
      return hit === tip && r.left >= 8 && r.right <= innerWidth - 8 &&
        r.top >= 8 && r.bottom <= innerHeight - 8;
    });
    assert(visible, await anchor.getAttribute('data-tooltip'));
  }
  assert.equal(await size(0), empty);
  console.log(label, theme, { empty, single, triple });
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ reducedMotion: 'reduce' });
    const errors = [];
    page.on('pageerror', error => errors.push(error));
    await page.addInitScript({ path: path.resolve(__dirname, '../dev-mock.js') });
    await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
    for (const theme of ['dark', 'light']) {
      for (const config of windows) await check(page, config, theme);
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
