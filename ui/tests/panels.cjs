// Run with "node ui/tests/panels.cjs" and Playwright + Chromium available.
// Uses only browser DOM events. No Tauri process or OS input is involved.
const assert = require('node:assert/strict');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { chromium } = require('playwright');
const { windows } = require('../../src-tauri/tauri.conf.json').app;

async function checkHostControls(page) {
  const row = page.locator('.pinned-card').first();
  const toggle = row.locator('.off-record');
  const touch = row.locator('.touch-btn');
  const through = row.locator('.ghost-btn');
  const activate = button => button.evaluate(el => el.click());
  const state = async (offRecord, clickThrough) => {
    assert.equal(await toggle.getAttribute('aria-checked'), String(offRecord));
    assert.equal(await touch.isVisible(), offRecord);
    assert.equal(await through.getAttribute('role'), 'switch');
    assert.equal(await through.getAttribute('aria-checked'), String(clickThrough));
  };
  await state(false, false);
  assert.equal(await toggle.getAttribute('data-tooltip'),
    'Windows leaves this out of screen shares and recordings. Cameras and phones still see it.');

  // A request alone must not show exclusion. Hold one response, try a
  // duplicate click, then let the mock emit the authoritative pins-changed.
  await page.evaluate(() => { window.delayNextHostChange = true; });
  await activate(toggle);
  await state(false, false);
  await activate(toggle);
  await page.evaluate(() => window.releaseHostChange());
  await state(true, false);
  await activate(through);
  await state(true, true);
  await row.locator('input').evaluate(el => {
    el.value = 57;
    el.dispatchEvent(new Event('input'));
  });
  await state(true, true);
  assert.equal(await touch.getAttribute('data-tooltip'),
    'Bring the real window back to edit. It shows in shares while it is out.');
  await touch.dispatchEvent('pointerover');
  assert.equal(await page.locator('#tooltip').textContent(), await touch.getAttribute('data-tooltip'));
  await activate(touch);
  await state(false, true);
  const calls = await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog.filter(
    ({ cmd }) => ['set_off_record', 'touch_source'].includes(cmd)));
  assert.deepEqual(calls, [
    { cmd: 'set_off_record', args: { hwnd: 1, on: true } },
    { cmd: 'touch_source', args: { hwnd: 1 } }
  ]);
  // Only the board's later event can confirm resumption after editing.
  await page.evaluate(async () => {
    const rows = await window.__TAURI__.core.invoke('list_pinned');
    rows[0].offRecord = true;
    window.__PINGLEAM_MOCK__.setRows(rows);
  });
  await state(true, true);
  await activate(toggle);
  await state(false, true);
  assert.equal(await row.locator('.opacity-value').textContent(), '57%');
  await activate(toggle);
  await state(true, true);
  await activate(through);
  await state(true, false);
  // Losing the host is an event, not a user toggle. A failed restart must
  // leave the indicator off and show the command error.
  await page.evaluate(async () => {
    const rows = await window.__TAURI__.core.invoke('list_pinned');
    rows[0].offRecord = false;
    window.__PINGLEAM_MOCK__.setRows(rows);
    window.failNextHostChange = true;
  });
  await state(false, false);
  await activate(toggle);
  await state(false, false);
  assert.equal(await page.locator('#toast-text').textContent(), 'Host unavailable');
  await activate(page.locator('#toast-close'));
  await activate(toggle);
  await state(true, false);

  // Peek button exposes its hotkey tooltip and toggles set_peek on press/release.
  const peekBtn = page.locator('.panel:not([hidden]) .peek-btn');
  assert.equal(await peekBtn.getAttribute('data-tooltip'), 'Peek · Ctrl+Alt+Shift+Space');
  assert.equal(await peekBtn.getAttribute('aria-pressed'), 'false');
  await peekBtn.dispatchEvent('pointerdown', { button: 0 });
  assert.equal(await peekBtn.getAttribute('aria-pressed'), 'true');
  await peekBtn.dispatchEvent('pointerup');
  assert.equal(await peekBtn.getAttribute('aria-pressed'), 'false');
  const peekCalls = await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog
    .filter(({ cmd }) => cmd === 'set_peek')
    .slice(-2));
  assert.deepEqual(peekCalls, [
    { cmd: 'set_peek', args: { on: true } },
    { cmd: 'set_peek', args: { on: false } }
  ]);
}

async function checkRememberControls(page, width) {
  const row = page.locator('.pinned-card').first();
  const remember = row.locator('.remember-btn');
  const activate = button => button.evaluate(el => el.click());
  assert.equal(await remember.getAttribute('role'), 'switch');
  assert.equal(await remember.getAttribute('aria-checked'), 'false');
  assert.equal(await remember.getAttribute('data-tooltip'), 'Remember · Auto-pin when it opens');

  await activate(remember);
  assert.equal(await remember.getAttribute('aria-checked'), 'true');
  assert.equal(await remember.getAttribute('data-tooltip'), 'Remembered · Click to forget');

  // Unpinning a remembered app leaves a compact dimmed row with the toggle on.
  await activate(row.locator('.unpin-btn'));
  assert.equal(await page.locator('.pinned-card').count(), 0);
  const dimmed = page.locator('.remembered-card');
  assert.equal(await dimmed.count(), 1);
  assert.equal(await dimmed.locator('.remember-btn').getAttribute('aria-checked'), 'true');
  assert.equal(await dimmed.locator('.remembered-meta').textContent(), '57%');
  const heightWithDimmed = await page.evaluate(() => window.__PINGLEAM_MOCK__.height);
  await page.setViewportSize({ width, height: Math.min(560, heightWithDimmed) });
  const overflow = await page.evaluate(() => {
    const panel = document.querySelector('.panel:not([hidden])');
    return panel.scrollWidth > innerWidth || panel.scrollHeight > innerHeight;
  });
  assert.equal(overflow, false);

  // Dimmed row includes an Open action that invokes open_remembered.
  const openBtn = dimmed.locator('.open-app-btn');
  assert.equal(await openBtn.isVisible(), true);
  assert.equal(await openBtn.getAttribute('data-tooltip'), 'Open');
  await activate(openBtn);
  const openCalls = await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog
    .filter(({ cmd }) => cmd === 'open_remembered')
    .slice(-1));
  assert.deepEqual(openCalls, [{ cmd: 'open_remembered', args: { exe: 'Obsidian.exe' } }]);

  // Turning off the dimmed row forgets the rule and returns to the empty state.
  await activate(dimmed.locator('.remember-btn'));
  assert.equal(await page.locator('.remembered-card').count(), 0);
}

async function checkRestartLiveControls(page, width) {
  const activate = button => button.evaluate(el => el.click());
  await page.evaluate(() => {
    window.__PINGLEAM_MOCK__.setRows([
      {
        hwnd: 501,
        title: 'ChatGPT',
        exe: 'C:\\Program Files\\WindowsApps\\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\\app\\ChatGPT.exe',
        icon: '',
        opacity: 80,
        clickThrough: false,
        offRecord: true,
        remembered: false,
        canRestartLive: true
      },
      {
        hwnd: 502,
        title: 'Notes — Notepad',
        exe: 'C:\\Windows\\System32\\notepad.exe',
        icon: '',
        opacity: 80,
        clickThrough: false,
        offRecord: true,
        remembered: false,
        canRestartLive: false
      }
    ]);
    window.__PINGLEAM_MOCK__.setRemembered([
      {
        exe: 'C:\\Program Files\\WindowsApps\\Claude_19.39161.4.0_x64__pzs8sxrjxfjjc\\app\\Claude.exe',
        name: 'Claude',
        icon: '',
        opacity: 75,
        clickThrough: false,
        offRecord: true,
        chromium: true
      }
    ]);
  });

  const chromiumCard = page.locator('.pinned-card').first();
  const notepadCard = page.locator('.pinned-card').nth(1);
  const restartBtn = chromiumCard.locator('.restart-live-btn');
  assert.equal(await restartBtn.isVisible(), true);
  assert.match(await restartBtn.getAttribute('data-tooltip'), /^Copy won't update as you type\. Restarts /);
  assert.equal(await notepadCard.locator('.restart-live-btn').isVisible(), false);

  // Remembered Chromium Off-record row exposes "Open live" tooltip.
  const remOpen = page.locator('.remembered-card .open-app-btn');
  assert.equal(await remOpen.getAttribute('data-tooltip'), 'Open live');

  // Clicking Restart live sends restart_live and enters closing busy state.
  await activate(restartBtn);
  assert.equal(await restartBtn.getAttribute('aria-busy'), 'true');
  assert.equal(await restartBtn.getAttribute('data-tooltip'), 'Restarting…');

  // Close-to-tray transition remains a busy icon without requiring another click.
  await page.evaluate(() => {
    window.__PINGLEAM_MOCK__.setRows([
      {
        hwnd: 501,
        title: 'ChatGPT',
        exe: 'C:\\Program Files\\WindowsApps\\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\\app\\ChatGPT.exe',
        icon: '',
        opacity: 80,
        clickThrough: false,
        offRecord: true,
        remembered: false,
        canRestartLive: true,
        restartState: 'relaunching',
        restarting: true
      }
    ]);
  });
  assert.equal(await restartBtn.textContent(), 'Restarting…');
  assert.equal(await restartBtn.isDisabled(), true);
  assert.equal(await restartBtn.getAttribute('aria-busy'), 'true');
  assert.equal(await chromiumCard.locator('.unpin-btn').isDisabled(), false);
  await activate(restartBtn);
  assert.equal(await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog.filter(c => c.cmd === 'restart_live').length), 1);

  const h = await page.evaluate(() => window.__PINGLEAM_MOCK__.height);
  await page.setViewportSize({ width, height: Math.min(560, h) });
  const overflow = await page.evaluate(() => {
    const panel = document.querySelector('.panel:not([hidden])');
    return panel.scrollWidth > innerWidth || panel.scrollHeight > innerHeight;
  });
  assert.equal(overflow, false);

  // Failure ends the busy state and keeps one short dismissible error on the card.
  await page.evaluate(() => window.__PINGLEAM_MOCK__.setRows([
    { hwnd: 501, title: 'ChatGPT', exe: 'ChatGPT.exe', opacity: 80,
      offRecord: false, canRestartLive: true, restarting: true,
      restartState: 'failed', restartError: "Couldn't restart app." }
  ]));
  assert.equal(await restartBtn.isVisible(), false);
  assert.equal(await chromiumCard.locator('.off-record').getAttribute('aria-checked'), 'false');
  assert.equal(await chromiumCard.locator('.restart-error').textContent(), "Couldn't restart app.");
  assert.equal(await chromiumCard.locator('.unpin-btn').isDisabled(), false);
  await activate(chromiumCard.locator('.unpin-btn'));
  const restartCalls = await page.evaluate(() => window.__PINGLEAM_MOCK__.callLog
    .filter(({ cmd }) => ['restart_live', 'cancel_restart'].includes(cmd)).slice(-2));
  assert.deepEqual(restartCalls, [
    { cmd: 'restart_live', args: { hwnd: 501 } },
    { cmd: 'cancel_restart', args: { hwnd: 501 } }
  ]);
  await page.evaluate(() => window.__PINGLEAM_MOCK__.setRemembered([]));
}

async function check(page, { label, width }, theme) {
  await page.setViewportSize({ width, height: 300 });
  const url = pathToFileURL(path.resolve(__dirname, '../index.html'));
  url.search = new URLSearchParams({ view: label, theme, acrylic: 'preview' });
  await page.goto(url.href);
  // The test harness emitted a stopped-host event while returning an older
  // list_pinned snapshot with Off-record on in row two.
  assert.equal(await page.locator('.off-record').nth(1).getAttribute('aria-checked'), 'false');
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
        switches: panel.querySelectorAll('.off-record[role="switch"]').length
      };
    });
    assert.deepEqual(bounds, { overflow: false, scrolling: content > 560, switches: count });
    return content;
  };

  const empty = await size(0);
  const single = await size(1);
  const pair = await size(2);
  assert.deepEqual(await page.locator('.off-record').evaluateAll(
    buttons => buttons.map(el => el.getAttribute('aria-checked'))), ['false', 'true']);
  assert.equal(await page.locator('.touch-btn:visible').count(), 1);
  const triple = await size(3);
  assert(empty < single && single < pair);
  assert.equal(triple - pair, pair - single);
  assert(await size(18) > 560);
  assert.equal(await size(1), single);
  assert(await page.locator('html').evaluate(el => el.classList.contains('acrylic')));
  await checkHostControls(page);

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
  await checkRememberControls(page, width);
  await checkRestartLiveControls(page, width);
  assert.equal(await size(0), empty);
  console.log(label, theme, { empty, single, triple });
}

async function checkAnimatedUnpinAndStaleSync(browser, mock) {
  // Normal motion (not reduced) with document focused: exercises the 140ms fade-out
  // when pins-changed and remembered-changed arrive back-to-back like real shell::refresh.
  const page = await browser.newPage({ reducedMotion: 'no-preference' });
  const errors = [];
  page.on('pageerror', error => errors.push(error));
  await page.addInitScript({ content: mock });
  await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
  await page.setViewportSize({ width: 380, height: 500 });
  const url = pathToFileURL(path.resolve(__dirname, '../index.html'));
  url.search = new URLSearchParams({ view: 'main', theme: 'dark', acrylic: 'preview' });
  await page.goto(url.href);
  await page.bringToFront();
  assert.equal(await page.evaluate(() => document.hasFocus()), true);
  assert.equal(await page.locator('.pinned-card').count(), 3);

  // Clicking Unpin X emits pins-changed followed immediately by remembered-changed.
  // The removed card must disappear after the fade instead of staying stuck on the board.
  await page.locator('.pinned-card').first().locator('.unpin-btn').click();
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 2, null, { timeout: 2000 });

  // Unpin all must clear every remaining card even with animations active.
  await page.locator('#board-unpin-all').click();
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 0, null, { timeout: 2000 });

  // If the UI somehow holds a stale card whose HWND is unknown to the backend,
  // clicking Unpin X or moving the slider refreshes the list and clears the stale card.
  await page.evaluate(() => {
    window.__PINGLEAM_MOCK__.emit('pins-changed', [{
      hwnd: 99999,
      title: 'Stale Orca',
      exe: 'Orca.exe',
      icon: '',
      opacity: 88,
      clickThrough: false,
      offRecord: false,
      remembered: false
    }]);
  });
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 1, null, { timeout: 2000 });
  await page.locator('.pinned-card .unpin-btn').click();
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 0, null, { timeout: 2000 });
  assert.equal(await page.locator('#toast-text').textContent(), 'Window is no longer pinned.');

  // Same for dragging the opacity slider on a stale card: backend refreshes the list and clears it.
  await page.evaluate(() => {
    window.__PINGLEAM_MOCK__.emit('pins-changed', [{
      hwnd: 99998,
      title: 'Stale Orca Slider',
      exe: 'Orca.exe',
      icon: '',
      opacity: 88,
      clickThrough: false,
      offRecord: false,
      remembered: false
    }]);
  });
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 1, null, { timeout: 2000 });
  await page.locator('.pinned-card input[type="range"]').evaluate(el => {
    el.value = 72;
    el.dispatchEvent(new Event('input'));
  });
  await page.waitForFunction(() => document.querySelectorAll('.pinned-card').length === 0, null, { timeout: 2000 });
  assert.equal(await page.locator('#toast-text').textContent(), 'Window is no longer pinned.');
  assert.deepEqual(errors, []);
  await page.close();
}

(async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ reducedMotion: 'reduce' });
    const errors = [];
    page.on('pageerror', error => errors.push(error));
    const mock = require('node:fs').readFileSync(path.resolve(__dirname, '../dev-mock.js'), 'utf8');
    await page.addInitScript({ content: mock + `
      const invoke = window.__TAURI__.core.invoke;
      let startup = true;
      window.__TAURI__.core.invoke = async (cmd, args) => {
        if (cmd === 'list_pinned' && startup) {
          startup = false;
          const snapshot = await invoke(cmd, args);
          window.__PINGLEAM_MOCK__.emit('pins-changed', snapshot.map(row => ({ ...row, offRecord: false })));
          return snapshot;
        }
        if (cmd === 'set_off_record' && window.failNextHostChange) {
          window.failNextHostChange = false;
          throw new Error('Host unavailable');
        }
        if (cmd === 'set_off_record' && window.delayNextHostChange) {
          window.delayNextHostChange = false;
          await new Promise(resolve => { window.releaseHostChange = resolve; });
        }
        return invoke(cmd, args);
      };
    ` });
    await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
    for (const theme of ['dark', 'light']) {
      for (const config of windows) await check(page, config, theme);
    }
    await checkAnimatedUnpinAndStaleSync(browser, mock);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
