// Run from a temporary directory with NODE_PATH pointing at Playwright + axe-core.
// Exercises the shared board/flyout consent controls against the development IPC mock.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const axe = require('axe-core');

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    for (const view of ['main', 'flyout']) for (const theme of ['dark', 'light']) {
      const page = await browser.newPage({ viewport: { width: view === 'main' ? 380 : 320, height: 560 }, reducedMotion: 'reduce' });
      const errors = [];
      page.on('pageerror', e => errors.push(e.message));
      await page.addInitScript({ content: fs.readFileSync(path.resolve(__dirname, '../dev-mock.js'), 'utf8') });
      await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
      const url = pathToFileURL(path.resolve(__dirname, '../index.html'));
      url.search = new URLSearchParams({ view, theme });
      await page.goto(url.href);
      await page.waitForSelector('.pinned-card');
      await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([
        { hwnd: 501, title: 'ChatGPT', liveAppName: 'ChatGPT', exe: 'C:\\Apps\\ChatGPT.exe',
          opacity: 73, clickThrough: true, offRecord: false, canRestartLive: true }
      ]));
      const card = page.locator('.pinned-card');
      const toggle = card.locator('.off-record');
      await toggle.click();
      const confirm = card.locator('.live-confirm');
      await confirm.waitFor({ state: 'visible' });
      assert.equal(await confirm.locator('span').textContent(), 'Live typing restarts ChatGPT');
      assert.equal(await toggle.getAttribute('aria-checked'), 'true');
      assert.equal(await card.locator('.restart-live-btn').isVisible(), false);
      await page.addScriptTag({ content: axe.source });
      const audit = await page.evaluate(() => window.axe.run(document));
      assert.deepEqual(audit.violations, [], `${view} ${theme} confirm accessibility`);
      const shots = path.resolve(__dirname, '../shots/auto-live');
      fs.mkdirSync(shots, { recursive: true });
      await page.screenshot({ path: path.join(shots, `${view}-${theme}.png`) });
      await page.emulateMedia({ forcedColors: 'active' });
      await page.evaluate(() => { document.documentElement.style.fontSize = '150%'; });
      assert.deepEqual((await page.evaluate(() => window.axe.run(document))).violations, []);
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth > innerWidth);
      assert.equal(overflow, false);
      await page.emulateMedia({ forcedColors: 'none' });
      await page.evaluate(() => { document.documentElement.style.fontSize = ''; });

      // Cancel keeps the frozen Off-record mirror and restores the manual pill.
      await card.locator('.live-cancel-btn').click();
      await confirm.waitFor({ state: 'hidden' });
      assert.equal(await toggle.getAttribute('aria-checked'), 'true');
      assert.equal(await card.locator('.restart-live-btn').isVisible(), true);
      assert.equal(await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog.filter(c => c.cmd === 'restart_live').length), 0);
      await toggle.click();
      await toggle.click();
      await confirm.waitFor({ state: 'visible' });

      // Confirm stores consent and starts the one-click restart flow.
      await card.locator('.live-confirm-btn').click();
      await confirm.waitFor({ state: 'hidden' });
      assert.equal(await card.locator('.restart-live-btn').getAttribute('aria-busy'), 'true');
      assert.equal(await card.locator('.unpin-btn').isEnabled(), true);
      await card.locator('.unpin-btn').click();
      await card.waitFor({ state: 'hidden' });
      assert.equal(await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog.filter(c => c.cmd === 'unpin').length), 1);

      // Same executable in a fresh pin automatically restarts without another confirm.
      await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([
        { hwnd: 502, title: 'ChatGPT', exe: 'C:\\Apps\\ChatGPT.exe', opacity: 73,
          clickThrough: true, offRecord: false, canRestartLive: true }
      ]));
      await toggle.click();
      assert.equal(await confirm.isVisible(), false);
      assert.equal(await card.locator('.restart-live-btn').getAttribute('aria-busy'), 'true');

      // A launch already attributed as live and non-Chromium pins need no restart.
      for (const canRestartLive of [true, false]) {
        await page.evaluate(canRestartLive => window.__PINGLEAM_MOCK__.setRows([
          { hwnd: 503, title: 'Notes', exe: 'Notes.exe', opacity: 73,
            offRecord: false, canRestartLive, alreadyLive: true }
        ]), canRestartLive);
        await toggle.click();
        assert.equal(await toggle.getAttribute('aria-checked'), 'true');
        assert.equal(await confirm.isVisible(), false);
      }
      assert.deepEqual(errors, []);
      await page.close();
    }
    console.log('auto-live confirm, cancel, saved consent, Unpin and already-live checks passed (board/flyout, dark/light)');
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exitCode = 1; });
