import { chromium } from 'playwright-core';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { mkdir, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const here = fileURLToPath(new URL('.', import.meta.url));

export async function serve(file) {
  const html = await readFile(join(here, 'receiver.html'));
  const id = randomUUID();
  const path = '/' + id;
  const temporary = file + '.' + id + '.part';
  let origin, uploading = false;
  const server = createServer(async (req, res) => {
    const end = (code, body) => res.writeHead(code).end(body);
    if (req.url !== path || 'http://' + req.headers.host !== origin) return end(404);
    if (req.method === 'GET') {
      res.setHeader('Content-Type', 'text/html; charset=utf-8');
      res.setHeader('Cache-Control', 'no-store');
      return end(200, html);
    }
    if (req.method !== 'POST' || req.headers.origin !== origin) return end(403);
    if (req.headers['content-type'] !== 'video/webm') return end(415);
    const size = Number(req.headers['content-length']);
    if (!size || size > 256 * 1024 ** 2) return end(413);
    if (uploading) return end(409);
    uploading = true;
    try {
      await writeFile(temporary, req, { flag: 'wx' });
      await rename(temporary, file);
      end(201);
    } catch (error) {
      console.error(error.message);
      await rm(temporary, { force: true }).catch(() => {});
      end(500);
    }
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  origin = 'http://127.0.0.1:' + server.address().port;
  return { url: origin + path, close: () => server.close() };
}

export async function capture(seconds, file, fps = 30) {
  await mkdir(dirname(file), { recursive: true });
  const local = await serve(file);
  let browser, timeout;
  try {
    // Playwright supplies a temporary profile and owns just this Chrome process.
    browser = await chromium.launch({
      channel: 'chrome', headless: false,
      args: [
        '--auto-select-screen-capture-source', '--use-fake-ui-for-media-stream',
        '--window-position=0,0', '--window-size=640,490',
        '--disable-background-timer-throttling', '--disable-renderer-backgrounding',
        '--disable-accelerated-video-encode'
      ]
    });
    timeout = setTimeout(() => {
      console.error('Chrome timed out during capture');
      void browser.close();
    }, (seconds + 20) * 1000);
    const page = await browser.newPage({ viewport: null });
    await page.goto(local.url);
    if (await page.evaluate(() => screen.isExtended)) {
      throw Error('Use a single display. Chrome may auto-select any connected monitor.');
    }
    const session = await page.context().newCDPSession(page);
    const { windowId } = await session.send('Browser.getWindowForTarget');
    // Start sharing while focused, then keep the preview out of the recording.
    await page.evaluate(rate => connect(rate), fps);
    await session.send('Browser.setWindowBounds', { windowId, bounds: { windowState: 'minimized' } });
    await delay(700);
    const { bounds } = await session.send('Browser.getWindowBounds', { windowId });
    if (bounds.windowState !== 'minimized') throw Error('Could not minimize receiver');
    const settings = await page.evaluate(() => startRecording());
    console.log('RECORDING', JSON.stringify(settings));
    await delay(seconds * 1000);
    const size = await page.evaluate(() => finishRecording());
    console.log('SAVED', size, file);
  } finally {
    clearTimeout(timeout);
    local.close();
    await browser?.close();
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const seconds = Number(process.argv[2]);
  const trailer = process.argv[3];
  if (!(seconds >= 1 && seconds <= 90) || process.argv.length > 4) {
    console.error('Usage: node demo/meeting/run.mjs <seconds, 1 to 90> [trailer.webm]');
    process.exitCode = 2;
  } else {
    if (trailer) await capture(seconds, resolve(trailer), 60);
    else await capture(seconds, join(here, 'out', 'meeting.webm'));
  }
}
