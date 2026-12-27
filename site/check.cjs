// Local site checks. Needs Playwright + axe-core (NODE_PATH=$TEMP/pg-uitest/node_modules) and Chrome installed.
//   node site/check.cjs shots <prefix>   fold, trailer and full-page captures into site/shots/v6 (phones, tablet, desktop, light and dark)
//   node site/check.cjs mobile           touch emulation: overflow, tap targets, axe, trailer frame, autoplay, first-view weight
//   node site/check.cjs store-shots      Store hero captures into site/shots/v7 (1440px + 360px, light + dark)
//   node site/check.cjs test             axe, CSP, overflow, CLS, links, trailer and loops, 60 cases
// BASE=https://preview.pingleam.pages.dev runs the same checks against a deployment instead of the local server.
const http = require('http');
const fs = require('fs');
const path = require('path');
const { chromium, devices } = require('playwright');
const axeSource = fs.readFileSync(require.resolve('axe-core/axe.min.js'), 'utf8');

const root = __dirname;
const types = { '.html': 'text/html', '.css': 'text/css', '.js': 'text/javascript', '.png': 'image/png', '.webp': 'image/webp',
  '.svg': 'image/svg+xml', '.ico': 'image/x-icon', '.mp4': 'video/mp4', '.woff2': 'font/woff2', '.xml': 'application/xml', '.txt': 'text/plain' };
// Same CSP as _headers, so a blocked resource fails here and not after deploy.
const csp = /Content-Security-Policy: (.+)/.exec(fs.readFileSync(path.join(root, '_headers'), 'utf8'))[1].trim();

function serve() {
  const server = http.createServer((req, res) => {
    let p = decodeURIComponent(req.url.split('?')[0]);
    if (p === '/') p = '/index.html';
    else if (['/privacy', '/transparent-window-windows-11', '/notes-teleprompter-windows-11', '/compare-window-pinning-tools'].includes(p)) p += '.html';
    let file = path.join(root, p);
    if (!file.startsWith(root) || !fs.existsSync(file) || fs.statSync(file).isDirectory() || /shots|output|dist|README|\.ps1|\.cjs/.test(p)) {
      file = path.join(root, '404.html');
      res.statusCode = 404;
    }
    const size = fs.statSync(file).size;
    const headers = { 'Content-Type': types[path.extname(file)] || 'application/octet-stream', 'Content-Security-Policy': csp, 'Accept-Ranges': 'bytes' };
    const range = /bytes=(\d*)-(\d*)/.exec(req.headers.range || '');
    if (range && res.statusCode === 200) {
      const start = range[1] ? +range[1] : 0, end = range[2] ? +range[2] : size - 1;
      res.writeHead(206, { ...headers, 'Content-Range': `bytes ${start}-${end}/${size}`, 'Content-Length': end - start + 1 });
      fs.createReadStream(file, { start, end }).pipe(res);
    } else {
      res.writeHead(res.statusCode, { ...headers, 'Content-Length': size });
      fs.createReadStream(file).pipe(res);
    }
  });
  return new Promise(ok => server.listen(0, '127.0.0.1', () => ok({ server, base: `http://127.0.0.1:${server.address().port}` })));
}

async function newPage(browser, { width, height, dark, reduce, mobile }) {
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: dark ? 'dark' : 'light', reducedMotion: reduce ? 'reduce' : 'no-preference',
    ...(mobile ? { isMobile: true, hasTouch: true, deviceScaleFactor: 2 } : {}) });
  return context.newPage();
}

// Captures into shots/v6: five phone widths + landscape + tablet + desktop, light and dark; fold, full page and the trailer block.
async function shots(base, prefix) {
  const out = path.join(root, 'shots', 'v6');
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ channel: 'chrome' });
  for (const [width, height] of [[1440, 900], [768, 1024], [844, 390], [430, 932], [414, 896], [390, 844], [360, 780]]) {
    for (const dark of [true, false]) {
      const page = await newPage(browser, { width, height, dark, mobile: width < 900 });
      await page.goto(base + '/', { waitUntil: 'load' });
      await page.waitForTimeout(2600);
      const name = `${prefix}-${width}x${height}-${dark ? 'dark' : 'light'}`;
      await page.screenshot({ path: path.join(out, name + '-fold.png') });
      await page.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 500) { scrollTo(0, y); await new Promise(r => setTimeout(r, 120)); } });
      await page.waitForTimeout(400);
      await page.locator('#trailer .monitor').scrollIntoViewIfNeeded();
      await page.evaluate(() => document.querySelector('#trailer .monitor').scrollIntoView({ block: 'center' }));
      await page.waitForTimeout(1500);
      await page.screenshot({ path: path.join(out, name + '-trailer.png') });
      await page.evaluate(() => scrollTo(0, 0));
      await page.waitForTimeout(300);
      await page.screenshot({ path: path.join(out, name + '-full.png'), fullPage: true });
      await page.context().close();
    }
  }
  await browser.close();
}

async function test(base) {
  const browser = await chromium.launch({ channel: 'chrome' });
  let failures = 0;
  const fail = (where, what) => { failures++; console.log('FAIL', where, what); };
  let cases = 0;
  for (const pagePath of ['/', '/privacy', '/transparent-window-windows-11', '/notes-teleprompter-windows-11', '/compare-window-pinning-tools', '/nope']) {
    for (const width of [360, 390, 768, 1440, 1920]) {
      for (const dark of [true, false]) {
        for (const reduce of [false, true]) {
          cases++;
          const where = `${pagePath} ${width} ${dark ? 'dark' : 'light'}${reduce ? ' reduced' : ''}`;
          const page = await newPage(browser, { width, height: width < 700 ? 780 : 900, dark, reduce });
          const problems = [];
          page.on('console', m => { if (m.type() === 'error' && !/cloudflareinsights/.test(m.text()) && !(pagePath === '/nope' && /404/.test(m.text()))) problems.push('console: ' + m.text()); });
          page.on('pageerror', e => problems.push('pageerror: ' + e.message));
          page.on('requestfailed', r => { if (!/cloudflareinsights/.test(r.url()) && !(/\.mp4$/.test(r.url()) && /ABORTED/.test(r.failure()?.errorText))) problems.push('requestfailed: ' + r.url()); }); // the browser cancels range requests once enough video is buffered
          await page.addInitScript(() => {
            window.__cls = 0;
            new PerformanceObserver(list => { for (const e of list.getEntries()) if (!e.hadRecentInput) window.__cls += e.value; }).observe({ type: 'layout-shift', buffered: true });
          });
          const response = await page.goto(base + pagePath, { waitUntil: 'load' });
          if (pagePath === '/nope' ? response.status() !== 404 : response.status() !== 200) fail(where, 'status ' + response.status());
          await page.waitForTimeout(1200);
          await page.evaluate(axeSource); // evaluate is not blocked by the page's CSP, a script tag would be
          const axe = await page.evaluate(() => axe.run());
          if (axe.violations.length) fail(where, 'axe ' + axe.violations.map(v => v.id + ' ' + v.nodes.map(n => n.target).join(';')).join(' | '));
          const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
          if (overflow > 0) fail(where, 'horizontal overflow ' + overflow);
          const cls = await page.evaluate(() => window.__cls);
          if (cls > 0.02) fail(where, 'CLS ' + cls.toFixed(4));
          problems.forEach(p => fail(where, p));
          await page.context().close();
        }
      }
    }
  }
  console.log('cases', cases);

  // Home page content, trailer and loops.
  for (const dark of [true, false]) {
    const page = await newPage(browser, { width: 1440, height: 900, dark });
    const where = 'home ' + (dark ? 'dark' : 'light');
    await page.goto(base + '/', { waitUntil: 'load' });
    const info = await page.evaluate(() => {
      const trailer = document.querySelector('.shot-trailer video');
      return {
        videos: [...document.querySelectorAll('video')].map(v => ({ src: v.querySelector('source').getAttribute('src'), muted: v.hasAttribute('muted'), loop: v.hasAttribute('loop'),
          playsinline: v.hasAttribute('playsinline'), controls: v.hasAttribute('controls'), preload: v.preload })),
        trailer: trailer && { preload: trailer.preload, controls: trailer.controls, playsinline: trailer.hasAttribute('playsinline'), muted: trailer.hasAttribute('muted'),
          label: trailer.getAttribute('aria-label'), poster: trailer.getAttribute('poster'), sources: [...trailer.querySelectorAll('source')].map(s => s.getAttribute('src')) },
        faq: [...document.querySelectorAll('#faq summary')].map(s => s.textContent.trim()),
        text: document.body.innerText,
        html: document.documentElement.outerHTML,
        images: [...document.images].filter(i => !i.hasAttribute('width') || !i.hasAttribute('height')).map(i => i.getAttribute('src')),
        hrefs: [...document.querySelectorAll('a[href]')].map(a => a.getAttribute('href')),
        badges: [...document.querySelectorAll('.store-badge')].map(a => ({ href: a.href, images: [...a.querySelectorAll('img')].map(i => ({
          src: i.getAttribute('src'), alt: i.alt, visible: getComputedStyle(i).display !== 'none', loaded: i.complete && i.naturalWidth > 0,
          height: i.getBoundingClientRect().height
        })) })),
        ids: [...document.querySelectorAll('[id]')].map(e => e.id),
        ld: [...document.querySelectorAll('script[type="application/ld+json"]')].map(s => JSON.parse(s.textContent))
      };
    });
    if (!info.trailer) fail(where, 'no trailer video');
    else {
      const t = info.trailer;
      if (t.preload !== 'none' || t.controls || !t.playsinline || !t.muted || !t.label || !/\.webp$/.test(t.poster)) fail(where, 'trailer attributes ' + JSON.stringify(t));
    }
    if (info.videos.length !== 3) fail(where, 'expected 3 videos, found ' + info.videos.length);
    for (const v of info.videos) if (!v.muted || !v.loop || !v.playsinline || v.controls) fail(where, 'video attributes ' + JSON.stringify(v));
    if (!info.faq.some(q => /shortcut/i.test(q))) fail(where, 'FAQ has no Shortcuts question');
    if (info.badges.length !== 3) fail(where, 'expected Store badges in hero, FAQ and download section');
    for (const badge of info.badges) {
      if (badge.href !== 'https://apps.microsoft.com/detail/9PF1BBPR810R') fail(where, 'wrong Store badge destination ' + badge.href);
      const visible = badge.images.filter(i => i.visible);
      if (visible.length !== 1 || !visible[0].src.endsWith(`microsoft-store-${dark ? 'dark' : 'light'}.svg`)) fail(where, 'wrong Store badge theme');
      // The FAQ image has no box while its details element is closed.
      if (visible.some(i => !i.loaded || !i.alt || (i.height > 0 && i.height < 32))) fail(where, 'Store badge unavailable or undersized');
    }
    const software = info.ld.find(x => x['@type'] === 'SoftwareApplication');
    if (software?.installUrl !== 'https://apps.microsoft.com/detail/9PF1BBPR810R') fail(where, 'missing Store installUrl');
    if (/coming soon|once listed|Store soon/.test(info.text)) fail(where, 'stale Store availability copy');
    // An explicit site theme must override the OS preference, including badge artwork.
    await page.locator('#theme').click();
    const toggled = await page.locator('.hero .store-badge img:visible').getAttribute('src');
    if (!toggled.endsWith(`microsoft-store-${dark ? 'light' : 'dark'}.svg`)) fail(where, 'Store badge did not follow theme toggle');
    await page.locator('#theme').click();
    const banned = info.text.match(/\b(invisible|undetectable|hidden from|stealth|interview|exam|cheat)\w*/gi);
    if (banned) fail(where, 'banned wording ' + banned);
    if (info.images.length) fail(where, 'images without width/height ' + info.images);
    for (const h of info.hrefs) if (h.startsWith('#') && h.length > 1 && !info.ids.includes(h.slice(1))) fail(where, 'dead anchor ' + h);
    const video = info.ld.flat().find(x => x['@type'] === 'VideoObject');
    if (!video) fail(where, 'no VideoObject'); else console.log('VideoObject', video.name, video.duration, video.contentUrl);
    // Fonts load, tab order follows the page, and every stop shows a focus ring.
    const fonts = await page.evaluate(async () => { await document.fonts.ready; return [...document.fonts].filter(f => f.status === 'loaded').map(f => f.family); });
    if (fonts.length < 2) fail(where, 'fonts loaded: ' + fonts);
    let last = -1;
    for (let i = 0; i < 45; i++) {
      await page.keyboard.press('Tab');
      const f = await page.evaluate(() => {
        const e = document.activeElement;
        if (!e || e === document.body) return null;
        const own = getComputedStyle(e), box = e.closest('.notes:has(:focus-visible)');
        const ring = box ? getComputedStyle(box) : own;
        const pos = [...document.querySelectorAll('*')].indexOf(e);
        return { name: (e.id || e.textContent.trim().slice(0, 16) || e.tagName), pos, ring: ring.outlineStyle !== 'none' && parseFloat(ring.outlineWidth) > 0 };
      });
      if (!f) break;
      if (f.pos < last) fail(where, 'focus order goes backwards at ' + f.name);
      if (!f.ring) fail(where, 'no visible focus ring on ' + f.name);
      last = f.pos;
    }
    // Trailer plays (muted for the test; the page never autoplays it), loops start only without reduced motion.
    const play = await page.evaluate(async () => {
      const v = document.querySelector('.shot-trailer video');
      v.scrollIntoView({ block: 'center' });
      for (let i = 0; i < 40 && !(v.currentTime > 1); i++) await new Promise(r => setTimeout(r, 250)); // the page starts it on its own, muted; a 10 MB file needs time on a real network
      return { paused: v.paused, muted: v.muted, t: v.currentTime, w: v.videoWidth, h: v.videoHeight, src: v.currentSrc, dur: v.duration, err: v.error && v.error.code };
    });
    console.log(where, 'trailer', JSON.stringify(play));
    if (!(play.t > 1) || play.paused || !play.muted || play.w < 1280 || play.err) fail(where, 'trailer did not play ' + JSON.stringify(play));
    await page.context().close();
  }
  await browser.close();
  console.log(failures ? failures + ' failures' : 'all passed');
  process.exitCode = failures ? 1 : 0;
}

// Real touch emulation on phone profiles and a few extra sizes.
async function mobile(base) {
  const browser = await chromium.launch({ channel: 'chrome' });
  let failures = 0;
  const fail = (where, what) => { failures++; console.log('FAIL', where, what); };
  const profiles = [
    ...['iPhone 15', 'Pixel 7', 'Galaxy S24', 'Galaxy S9+'].map(name => ({ name, ...devices[name], defaultBrowserType: undefined })),
    ...[[360, 780], [390, 844], [414, 896], [430, 932], [768, 1024], [844, 390]].map(([w, h]) => ({ name: `${w}x${h}`, viewport: { width: w, height: h }, isMobile: true, hasTouch: true, deviceScaleFactor: 2 }))
  ];
  for (const profile of profiles) {
    for (const dark of [true, false]) {
      const where = `${profile.name} ${dark ? 'dark' : 'light'}`;
      const { name, ...options } = profile;
      const context = await browser.newContext({ ...options, colorScheme: dark ? 'dark' : 'light' });
      const page = await context.newPage();
      const problems = [];
      page.on('console', m => { if (m.type() === 'error' && !/cloudflareinsights/.test(m.text())) problems.push('console: ' + m.text()); });
      page.on('pageerror', e => problems.push('pageerror: ' + e.message));
      page.on('requestfailed', r => { if (!/cloudflareinsights/.test(r.url()) && !(/\.mp4$/.test(r.url()) && /ABORTED/.test(r.failure()?.errorText))) problems.push('requestfailed: ' + r.url()); }); // the browser cancels range requests once enough video is buffered
      await page.addInitScript(() => {
        window.__cls = 0;
        new PerformanceObserver(list => { for (const e of list.getEntries()) if (!e.hadRecentInput) window.__cls += e.value; }).observe({ type: 'layout-shift', buffered: true });
      });
      await page.goto(base + '/', { waitUntil: 'load' });
      await page.waitForTimeout(2200);
      // First view: bytes fetched before any scrolling.
      const first = await page.evaluate(() => performance.getEntriesByType('resource').reduce((n, r) => n + (r.transferSize || r.encodedBodySize || 0), 0));
      if (first > 1.5 * 1024 * 1024) fail(where, 'first view ' + (first / 1048576).toFixed(2) + ' MB');
      const fetched = await page.evaluate(() => performance.getEntriesByType('resource').map(r => r.name).filter(n => /(trailer(-720)?|off-record)\.mp4/.test(n)));
      if (fetched.length) fail(where, 'below-fold video fetched before scrolling ' + fetched);
      // Hero starts on its own when in view; short landscape screens can place it below the fold.
      await page.evaluate(() => document.querySelector('.shot-hero').scrollIntoView({ block: 'center' }));
      await page.waitForTimeout(2500);
      const hero = await page.evaluate(() => { const v = document.querySelector('.shot-hero video'); return { paused: v.paused, t: v.currentTime, muted: v.muted }; });
      if (hero.paused || !(hero.t > 0.5)) fail(where, 'hero not playing ' + JSON.stringify(hero));
      // A quick flick past the trailer interrupts play(); that must not leave a play button behind.
      await page.evaluate(async () => { const t = document.querySelector('.shot-trailer'); t.scrollIntoView({ behavior: 'instant', block: 'center' }); await new Promise(r => setTimeout(r, 60)); scrollTo({ top: 0, behavior: 'instant' }); });
      await page.waitForTimeout(600);
      if (await page.evaluate(() => [...document.querySelectorAll('.toggle')].some(t => !t.hidden))) fail(where, 'play button appeared after a quick scroll');
      // Walk down the page: every clip plays while in view, pauses after it leaves; sound stays off.
      for (const sel of ['.shot-trailer', '.shot-off']) {
        await page.evaluate(s => document.querySelector(s).scrollIntoView({ block: 'center' }), sel);
        await page.waitForFunction(s => document.querySelector(s + ' video').currentTime > 0.5, sel, { timeout: 12000 }).catch(() => {});
        await page.waitForTimeout(1200); // html scrolls smoothly
        const st = await page.evaluate(s => { const v = document.querySelector(s + ' video'); return { paused: v.paused, t: v.currentTime, muted: v.muted, src: v.currentSrc, w: v.videoWidth }; }, sel);
        if (st.paused || !(st.t > 0.5) || !st.muted) fail(where, sel + ' not autoplaying ' + JSON.stringify(st));
        if (sel === '.shot-trailer') {
          const box = await page.evaluate(() => {
            const r = e => { const b = document.querySelector(e).getBoundingClientRect(); return { x: b.x, y: b.y, w: b.width, h: b.height }; };
            return { shot: r('.shot-trailer'), video: r('.shot-trailer video'), monitor: r('.shot-trailer').w };
          });
          if (box.shot.w <= 720 && !/trailer-720/.test(st.src)) fail(where, 'frame ' + Math.round(box.shot.w) + ' px wide got ' + st.src);
          const ratio = box.shot.w / box.shot.h;
          if (Math.abs(ratio - 16 / 9) > 0.02) fail(where, 'trailer frame ratio ' + ratio.toFixed(3));
          if (Math.abs(box.video.h - box.shot.h) > 1.5 || Math.abs(box.video.y - box.shot.y) > 1.5) fail(where, 'trailer video not filling its frame ' + JSON.stringify(box));
          const visible = await page.evaluate(() => { const b = document.querySelector('.shot-trailer').getBoundingClientRect(); return b.top >= 0 && b.bottom <= innerHeight; });
          if (!visible && options.viewport.height > 500) fail(where, 'trailer frame not fully on screen');
        }
      }
      await page.evaluate(() => scrollTo(0, document.body.scrollHeight));
      await page.waitForTimeout(800);
      const off = await page.evaluate(() => [...document.querySelectorAll('.shot-trailer video, .shot-off video')].map(v => v.paused));
      if (off.some(p => !p)) fail(where, 'clip still playing off-screen ' + off);
      // No visible play control or native controls while autoplay works.
      const ui = await page.evaluate(() => [...document.querySelectorAll('.toggle')].filter(t => t.offsetParent).length + document.querySelectorAll('video[controls]').length);
      if (ui) fail(where, 'play button or controls visible: ' + ui);
      // Overflow, tap targets (inline links in running text are exempt), headings sizes.
      const m = await page.evaluate(() => {
        const small = [...document.querySelectorAll('a, button, summary, input')].filter(e => {
          if (!e.offsetParent && getComputedStyle(e).position !== 'fixed') return false;
          if (e.closest('.sr-only') || e.classList.contains('skip')) return false;
          if (e.tagName === 'A' && e.closest('p, details > p')) return false;
          const b = e.getBoundingClientRect();
          return b.width && (b.height < 43.5 || b.width < 43.5);
        }).map(e => (e.id || e.className || e.tagName) + ':' + e.textContent.trim().slice(0, 18) + ' ' + Math.round(e.getBoundingClientRect().width) + 'x' + Math.round(e.getBoundingClientRect().height));
        return { over: document.documentElement.scrollWidth - innerWidth, small, cls: window.__cls };
      });
      if (m.over > 0) fail(where, 'horizontal overflow ' + m.over);
      if (m.small.length) fail(where, 'tap targets under 44px: ' + m.small.join(' | '));
      if (m.cls > 0.02) fail(where, 'CLS ' + m.cls.toFixed(4));
      await page.evaluate(axeSource);
      const axe = await page.evaluate(() => axe.run());
      if (axe.violations.length) fail(where, 'axe ' + axe.violations.map(v => v.id).join(','));
      problems.forEach(p => fail(where, p));
      await context.close();
    }
  }
  // Reduced motion: nothing autostarts, a play button is offered and works.
  for (const dark of [true, false]) {
    const where = 'reduced motion ' + (dark ? 'dark' : 'light');
    const context = await browser.newContext({ ...devices['iPhone 15'], defaultBrowserType: undefined, reducedMotion: 'reduce', colorScheme: dark ? 'dark' : 'light' });
    const page = await context.newPage();
    await page.goto(base + '/', { waitUntil: 'load' });
    await page.waitForTimeout(1000);
    for (const sel of ['.shot-hero', '.shot-trailer', '.shot-off']) {
      await page.evaluate(s => document.querySelector(s).scrollIntoView({ block: 'center' }), sel);
      await page.waitForTimeout(1200);
      const st = await page.evaluate(s => { const v = document.querySelector(s + ' video'); const b = document.querySelector(s + ' .toggle'); const r = b.getBoundingClientRect();
        return { paused: v.paused, button: !b.hidden && r.width >= 44 && r.height >= 44 }; }, sel);
      if (!st.paused || !st.button) fail(where, sel + ' ' + JSON.stringify(st));
      await page.locator(sel + ' .toggle').tap();
      await page.waitForFunction(s => document.querySelector(s + ' video').currentTime > 0.3, sel, { timeout: 12000 }).catch(() => {});
      const after = await page.evaluate(s => { const v = document.querySelector(s + ' video'); return { paused: v.paused, t: v.currentTime }; }, sel);
      if (after.paused || !(after.t > 0.3)) fail(where, sel + ' tap did not play ' + JSON.stringify(after));
    }
    await context.close();
  }
  await browser.close();
  console.log(failures ? failures + ' failures' : 'mobile: all passed');
  process.exitCode = failures ? 1 : 0;
}

async function storeShots(base) {
  const out = path.join(root, 'shots', 'v7');
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ channel: 'chrome' });
  try {
    for (const [width, height] of [[1440, 900], [360, 780]]) {
      for (const dark of [true, false]) {
        const page = await newPage(browser, { width, height, dark, mobile: width === 360 });
        await page.goto(base + '/', { waitUntil: 'load' });
        await page.waitForTimeout(2600);
        await page.screenshot({ path: path.join(out, `store-${width}-${dark ? 'dark' : 'light'}-hero.png`) });
        await page.context().close();
      }
    }
  } finally { await browser.close(); }
}

(async () => {
  const [mode, prefix] = process.argv.slice(2);
  const local = process.env.BASE ? null : await serve();
  const base = process.env.BASE || local.base;
  try {
    if (mode === 'store-shots') await storeShots(base);
    else if (mode === 'shots') await shots(base, prefix || 'after');
    else if (mode === 'mobile') await mobile(base);
    else await test(base);
  } finally {
    if (local) local.server.close();
  }
})();
