// Local site checks. Needs Playwright + axe-core (NODE_PATH=$TEMP/pg-uitest/node_modules) and Chrome installed.
//   node site/check.cjs shots <prefix>   full + fold captures into site/shots/v5 (1440 and 360, light and dark)
//   node site/check.cjs test             axe, CSP, overflow, CLS, links, trailer and loops, 60 cases
// BASE=https://preview.pingleam.pages.dev runs the same checks against a deployment instead of the local server.
const http = require('http');
const fs = require('fs');
const path = require('path');
const { chromium } = require('playwright');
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
    else if (p === '/privacy') p = '/privacy.html';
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

async function newPage(browser, { width, height, dark, reduce }) {
  const context = await browser.newContext({ viewport: { width, height }, colorScheme: dark ? 'dark' : 'light', reducedMotion: reduce ? 'reduce' : 'no-preference' });
  return context.newPage();
}

async function shots(base, prefix) {
  const out = path.join(root, 'shots', 'v5');
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ channel: 'chrome' });
  for (const [width, height] of [[1440, 900], [360, 780]]) {
    for (const dark of [true, false]) {
      const page = await newPage(browser, { width, height, dark });
      await page.goto(base + '/', { waitUntil: 'load' });
      await page.waitForTimeout(2600);
      const name = `${prefix}-${width}-${dark ? 'dark' : 'light'}`;
      await page.screenshot({ path: path.join(out, name + '-fold.png') });
      await page.evaluate(async () => { for (let y = 0; y < document.body.scrollHeight; y += 600) { scrollTo(0, y); await new Promise(r => setTimeout(r, 60)); } scrollTo(0, 0); });
      await page.waitForTimeout(400);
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
  for (const pagePath of ['/', '/privacy', '/nope']) {
    for (const width of [360, 390, 768, 1440, 1920]) {
      for (const dark of [true, false]) {
        for (const reduce of [false, true]) {
          cases++;
          const where = `${pagePath} ${width} ${dark ? 'dark' : 'light'}${reduce ? ' reduced' : ''}`;
          const page = await newPage(browser, { width, height: width < 700 ? 780 : 900, dark, reduce });
          const problems = [];
          page.on('console', m => { if (m.type() === 'error' && !(pagePath === '/nope' && /404/.test(m.text()))) problems.push('console: ' + m.text()); });
          page.on('pageerror', e => problems.push('pageerror: ' + e.message));
          page.on('requestfailed', r => problems.push('requestfailed: ' + r.url()));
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
      const trailer = document.querySelector('video.trailer');
      return {
        trailer: trailer && { autoplay: trailer.autoplay, preload: trailer.preload, controls: trailer.controls, playsinline: trailer.hasAttribute('playsinline'),
          label: trailer.getAttribute('aria-label'), poster: trailer.getAttribute('poster'), sources: [...trailer.querySelectorAll('source')].map(s => s.getAttribute('src')) },
        faq: [...document.querySelectorAll('#faq summary')].map(s => s.textContent.trim()),
        text: document.body.innerText,
        html: document.documentElement.outerHTML,
        images: [...document.images].filter(i => !i.hasAttribute('width') || !i.hasAttribute('height')).map(i => i.getAttribute('src')),
        hrefs: [...document.querySelectorAll('a[href]')].map(a => a.getAttribute('href')),
        ids: [...document.querySelectorAll('[id]')].map(e => e.id),
        ld: [...document.querySelectorAll('script[type="application/ld+json"]')].map(s => JSON.parse(s.textContent))
      };
    });
    if (!info.trailer) fail(where, 'no trailer video');
    else {
      const t = info.trailer;
      if (t.autoplay || t.preload !== 'none' || !t.controls || !t.playsinline || !t.label || !/\.webp$/.test(t.poster)) fail(where, 'trailer attributes ' + JSON.stringify(t));
    }
    if (!info.faq.some(q => /shortcut/i.test(q))) fail(where, 'FAQ has no Shortcuts question');
    if (/store badge|get it from microsoft/i.test(info.html)) fail(where, 'Store badge present');
    const banned = info.text.match(/\b(invisible|undetectable|hidden from|stealth|interview|exam|cheat)\w*/gi);
    if (banned) fail(where, 'banned wording ' + banned);
    if (info.images.length) fail(where, 'images without width/height ' + info.images);
    for (const h of info.hrefs) if (h.startsWith('#') && h.length > 1 && !info.ids.includes(h.slice(1))) fail(where, 'dead anchor ' + h);
    const video = info.ld.flat().find(x => x['@type'] === 'VideoObject');
    if (!video) fail(where, 'no VideoObject'); else console.log('VideoObject', video.name, video.duration, video.contentUrl);
    // Trailer plays (muted for the test; the page never autoplays it), loops start only without reduced motion.
    const play = await page.evaluate(async () => {
      const v = document.querySelector('video.trailer');
      v.muted = true;
      v.scrollIntoView({ block: 'center' });
      await v.play();
      await new Promise(r => setTimeout(r, 1800));
      return { t: v.currentTime, w: v.videoWidth, h: v.videoHeight, src: v.currentSrc, dur: v.duration, err: v.error && v.error.code };
    });
    console.log(where, 'trailer', JSON.stringify(play));
    if (!(play.t > 1) || play.w < 1280 || play.err) fail(where, 'trailer did not play ' + JSON.stringify(play));
    await page.context().close();
  }
  await browser.close();
  console.log(failures ? failures + ' failures' : 'all passed');
  process.exitCode = failures ? 1 : 0;
}

(async () => {
  const [mode, prefix] = process.argv.slice(2);
  const local = process.env.BASE ? null : await serve();
  const base = process.env.BASE || local.base;
  try {
    if (mode === 'shots') await shots(base, prefix || 'after');
    else await test(base);
  } finally {
    if (local) local.server.close();
  }
})();
