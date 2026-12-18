import { chromium } from 'playwright-core';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { serve } from './run.mjs';

test('loopback receiver with synthetic video only', async t => {
  const dir = await mkdtemp(join(tmpdir(), 'pingleam-test-'));
  const file = join(dir, 'test.webm');
  const local = await serve(file);
  t.after(async () => {
    local.close();
    await rm(dir, { recursive: true, force: true });
  });
  const { origin } = new URL(local.url);
  assert.equal((await fetch(origin)).status, 404);
  const upload = { method: 'POST', body: 'invalid' };
  assert.equal((await fetch(local.url, upload)).status, 403);
  assert.equal((await fetch(local.url, { ...upload, headers: { origin } })).status, 415);

  const browser = await chromium.launch({ channel: 'chrome', headless: true, args: ['--disable-gpu'] });
  t.after(() => browser.close());
  const page = await browser.newPage();
  await page.addInitScript(() => {
    navigator.mediaDevices.getDisplayMedia = async constraints => {
      window.requested = constraints;
      const canvas = document.createElement('canvas');
      canvas.width = 320;
      canvas.height = 180;
      const ctx = canvas.getContext('2d');
      let frame = 0;
      setInterval(() => {
        ctx.fillStyle = frame++ % 2 ? 'red' : 'blue';
        ctx.fillRect(0, 0, canvas.width, canvas.height);
      }, 33);
      const stream = canvas.captureStream(30);
      [window.fakeTrack] = stream.getVideoTracks();
      const settings = fakeTrack.getSettings();
      fakeTrack.getSettings = () => ({ ...settings, displaySurface: window.surface });
      return stream;
    };
  });
  await page.goto(local.url);
  await assert.rejects(page.evaluate(() => { window.surface = 'window'; return connect(); }), /entire screen/);
  assert.equal(await page.evaluate(() => fakeTrack.readyState), 'ended');
  await page.reload();
  await page.evaluate(async () => {
    window.surface = 'monitor';
    await connect();
    startRecording();
    fakeTrack.dispatchEvent(new Event('ended'));
  });
  await assert.rejects(page.evaluate(() => finishRecording()), /ended early/);
  await assert.rejects(readFile(file), { code: 'ENOENT' });
  await page.reload();
  await page.evaluate(() => { window.surface = 'monitor'; return connect(); });
  assert.deepEqual(await page.evaluate(() => requested), {
    video: { displaySurface: 'monitor', frameRate: { ideal: 30, max: 30 } }, audio: false
  });
  const result = await page.evaluate(() => startRecording());
  assert.equal(result.width, 320);
  await page.waitForFunction(() => chunks.length > 0, undefined, { timeout: 8000 });
  const size = await page.evaluate(() => finishRecording());
  assert.equal(await page.evaluate(() => fakeTrack.readyState), 'ended');
  const bytes = await readFile(file);
  assert.equal(bytes.length, size);
  assert.equal(bytes.readUInt32BE(), 0x1a45dfa3);
  assert.ok(bytes.includes('V_VP9'));
  assert.equal((await fetch(local.url, {
    ...upload, headers: { origin, 'content-type': 'video/webm' }
  })).status, 409);
});
