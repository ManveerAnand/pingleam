// Node 22+, FFmpeg on PATH, Playwright + its headless Chromium. From the repo root:
// $env:NODE_PATH="$env:TEMP/pg-uitest/node_modules"
// node packaging/msix/listing/showcase/build.mjs
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { crc32 } from 'node:zlib';
import assert from 'node:assert/strict';

const { chromium } = createRequire(import.meta.url)('playwright');
const out = import.meta.dirname;
const root = resolve(out, '../../../..');
const file = name => join(root, name);
const data = (type, bytes) => 'data:' + type + ';base64,' + bytes.toString('base64');
const icon = data('image/svg+xml', readFileSync(file('site/icon.svg')));
const fonts = ['syne', 'plus-jakarta-sans', 'jetbrains-mono'].map((family, i) =>
  `@font-face{font-family:f${i};font-weight:100 800;src:url(${data('font/woff2',
    readFileSync(file('site/fonts/' + family + '-latin.woff2')))})}`).join('\n');

function ffmpeg(args, input) {
  return execFileSync('ffmpeg', ['-loglevel', 'error', ...args, '-frames:v', '1',
    '-f', 'image2pipe', '-c:v', 'png', 'pipe:1'], { input, windowsHide: true, maxBuffer: 64 << 20 });
}

// Crop only after decoding into RGB so odd offsets stay pixel-aligned.
function frame(clip, time, crop = '828:649:41:84') {
  return data('image/png', ffmpeg(['-ss', String(time), '-i', file('media/' + clip + '.mp4'),
    '-vf', 'format=rgb24,crop=' + crop]));
}

// Chromium renders to sRGB. Declare that explicitly in the PNG after IHDR.
function save(name, bytes, width, height) {
  // Smooth only low-contrast gradient dithering on the large display art.
  const art = height === 2160 ? ['-vf', 'format=gbrp,smartblur=2:1:3:2:1:3,format=rgb24'] : [];
  const png = ffmpeg(['-i', 'pipe:0', ...art, '-pix_fmt', 'rgb24', '-pred', 'mixed', '-compression_level', '9'], bytes);
  assert.equal(png.readUInt32BE(16), width);
  assert.equal(png.readUInt32BE(20), height);
  const srgb = Buffer.from('00000001735247420000000000', 'hex');
  srgb.writeUInt32BE(crc32(srgb.subarray(4, 9)), 9);
  const tagged = Buffer.concat([png.subarray(0, 33), srgb, png.subarray(33)]);
  writeFileSync(join(out, name + '.png'), tagged);
  console.log(name, width, height, tagged.length);
}

// Keep actual controls, layout, system typography and tooltips. Only the window
// list and state come from the dev mock. No native app or visible browser needed.
async function panel(browser, { view = 'main', theme = 'dark', count = 1, opacity = 80,
  remember = false, peek = false, hover } = {}) {
  const width = view === 'main' ? 380 : 320;
  const page = await browser.newPage({ viewport: { width, height: 540 },
    deviceScaleFactor: 2, reducedMotion: 'reduce' });
  await page.addInitScript({ path: file('ui/dev-mock.js') });
  await page.addInitScript(() => localStorage.setItem('pingleam.onboardingDone', '1'));
  await page.goto(pathToFileURL(file('ui/index.html')).href + `?view=${view}&theme=${theme}`);
  await page.waitForSelector('.pinned-card');
  const height = await page.evaluate(async ({ count, opacity, remember, peek }) => {
    const mock = window.__PINGLEAM_MOCK__;
    const invoke = window.__TAURI__.core.invoke;
    const [, pdf, notes] = await invoke('list_pinned');
    mock.setRows([{ ...notes, title: 'talk-notes.txt - Notepad', opacity }, pdf].slice(0, count));
    if (remember) await invoke('set_remember', { hwnd: notes.hwnd, on: true });
    if (peek) await invoke('set_peek', { on: true });
    return mock.height;
  }, { count, opacity, remember, peek });
  await page.setViewportSize({ width, height });
  if (hover) await page.locator(hover).first().hover();
  if (peek) await page.waitForSelector('#board-peek-btn[aria-pressed=true]');
  if (remember) await page.waitForSelector('.pinned-card .remember-btn[aria-checked=true]');
  assert.equal(await page.locator('.pinned-card:visible').count(), count);
  const png = await page.screenshot({ animations: 'disabled' });
  await page.close();
  return `<div class="panel"><img width="${2 * width}" src="${data('image/png', png)}">
    ${remember && count === 1 ? '<i class="ripple bookmark"></i>' : ''}</div>`;
}

const css = `
${fonts}
*{box-sizing:border-box}
body{margin:0;overflow:hidden;background:#140a20;color:#fdf8ff;font:500 43px/1.3 f1}
main{position:absolute;inset:0;isolation:isolate;background:
  radial-gradient(ellipse 57% 67% at 92% 88%,#da704965,transparent 78%),
  radial-gradient(ellipse 69% 64% at 21% 78%,#994ddb95,transparent 83%),
  radial-gradient(ellipse 45% 70% at 92% 48%,#9b43ba4a,transparent),
  linear-gradient(140deg,#261330,#150b21 49%,#250c29)}
.silk{position:absolute;inset:0;width:100%;height:100%;z-index:-1}
header{position:absolute;top:68px;left:112px;right:112px}
h1{margin:0;font:700 94px/1.12 f0;letter-spacing:-.042em;width:max-content}
em{font-style:normal;color:#ffc286;background:linear-gradient(110deg,#ffda99,#ff9956);
  background-clip:text;-webkit-text-fill-color:transparent}
p{margin:16px 0 0 3px;letter-spacing:-.018em;color:#edddf7;width:max-content}
.brand{position:absolute;top:12px;right:0;display:flex;align-items:center;gap:16px;
  font:700 46px/1 f0;letter-spacing:-.048em}
.brand img{width:83px}
section{position:absolute;inset:286px 110px 70px;display:flex;align-items:center;justify-content:space-between}
.stack,figure{margin:0;display:flex;flex-direction:column;align-items:center;gap:50px}
.monitor,.panel,.plate{position:relative;border:2px solid transparent;border-radius:34px;
  background:linear-gradient(145deg,#674a79,#30213e 42%,#371f44 78%,#805366) padding-box,
    linear-gradient(146deg,#fff8ff,#bb8add 22%,#6f448d 54%,#ffa568 84%,#e9c8ff) border-box;
  box-shadow:0 34px 56px -20px #0a021aca,0 8px 12px #10041a42,inset 0 2px 5px #fff5}
.monitor{padding:15px}
.screen{position:relative;overflow:hidden;width:828px;border-radius:18px;box-shadow:0 0 0 2px #140a1f,0 2px 1px 2px #ffffff47}
img{display:block}
.screen img{width:100%}
.screen .notes{position:absolute;left:25.36%;top:48.84%;width:73.19%;opacity:.1;border-radius:10px}
.panel{border-radius:25px;overflow:hidden}
.panel img{max-width:100%}
.keys{display:flex;align-items:center;justify-content:center;gap:14px;color:#ecdcfa;font:500 35px f2}
kbd{font:inherit;min-width:72px;text-align:center;border:2px solid #947ba3;border-radius:14px;
  background:linear-gradient(#584069,#352345);padding:10px 19px;color:white;
  box-shadow:inset 0 2px 2px #ffffff4d,0 6px 0 #170d20,0 8px 15px #12051c90}
.keys kbd:nth-child(n+4),.row:last-child kbd{color:#2a1023;background:linear-gradient(#ffd58b,#ff9140);border-color:#ffcc94;font-weight:700}
figure{gap:22px}
figcaption{display:flex;align-items:center;gap:18px;font:650 40px/1.3 f1;letter-spacing:-.02em}
figcaption svg{width:46px;height:46px;color:#ffb66e}
figure .screen{width:780px}
.ripple{position:absolute;left:66.7%;top:75.5%;width:82px;height:82px;border:5px solid #fff6e4;
  border-radius:50%;transform:translate(-50%,-50%);box-shadow:0 0 0 6px #ff9138,0 0 0 19px #ff96384a,0 4px 20px #4a1824aa}
.bookmark{left:576px;top:246px;width:62px;height:62px;border-width:3px;
  box-shadow:0 0 0 4px #ff9138,0 0 0 13px #ff96384a}
.themes{justify-content:space-around}
.plate{width:820px;padding:50px 54px;background:linear-gradient(140deg,#442952,#21142f) padding-box,
  linear-gradient(150deg,#e8c4ff,#8359a4,#ffbe8d) border-box}
.plate .keys{margin-bottom:32px}
.row{display:flex;justify-content:space-between;align-items:center;gap:32px;padding:22px 0;
  border-top:2px solid #f4d2ff30;font-size:36px}
.row kbd{font:600 32px f2}
.art{display:flex;align-items:center;justify-content:center;flex-direction:column}
.art:not(.wide) .silk{height:67%;mask-image:linear-gradient(black 80%,transparent)}
.art img{width:1090px;filter:drop-shadow(0 52px 80px #0f031985)}
.art h1{font-size:260px;margin:34px 0 0}
.art p{font-size:84px;margin:35px 0 0}
.poster img{width:1020px}
.poster h1{font-size:202px}
.poster p{font-size:72px}
.wide img{width:1540px}
.art:before{content:'';position:absolute;inset:0;z-index:-1;background:
  radial-gradient(ellipse 39% 39% at 49% 37%,#c27bf66b,transparent)}
`;

// Layered, refracting arcs echo the slanted glass and sphere of Orchid Prism.
const silk = `<svg class="silk" viewBox="0 0 1920 1080" preserveAspectRatio="none">
  <defs>
    <linearGradient id="rim" x2="1" y2=".25">
      <stop stop-color="#ffe6ff"/><stop offset=".28" stop-color="#cc75ff" stop-opacity=".28"/>
      <stop offset=".7" stop-color="#d494ff" stop-opacity=".44"/><stop offset="1" stop-color="#ffcf97"/>
    </linearGradient>
    <linearGradient id="veil" x2=".2" y2="1">
      <stop stop-color="#ebbcff" stop-opacity=".27"/><stop offset=".4" stop-color="#bd6cf7" stop-opacity=".07"/>
      <stop offset="1" stop-color="#1c0c27" stop-opacity=".32"/>
    </linearGradient>
  </defs>
  <g fill="url(#veil)" stroke="url(#rim)" stroke-width="2">
    <path opacity=".68" d="M-60 340 Q640 1210 1980 405 V1160 H-60Z"/>
    <path opacity=".7" d="M-60 736 Q1040 1420 1980 248 V1160 H-60Z"/>
    <path opacity=".57" d="M-60 909 Q930 516 1980 969 V1160 H-60Z"/>
  </g>
</svg>`;

function screen(src, overlay = '') {
  return `<div class="monitor"><div class="screen"><img src="${src}">${overlay}</div></div>`;
}

function keys(last) {
  const chord = ['Ctrl', 'Alt', 'Shift'].map(k => `<kbd>${k}</kbd>`).join('+');
  const end = last ? last.split('/').map(k => `<kbd>${k}</kbd>`).join('/') : '';
  return `<div class="keys">${chord}+${end}</div>`;
}

const symbols = {
  display: 'M2 4h20v14H2zM8 22h8M12 18v4',
  recording: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
  meeting: 'M2 5h13v14H2zM15 10l7-4v12l-7-4',
  click: 'M7 7l14 6-6 2-2 6zM2 2l2 2M2 9H.8M9 2V.8M15 3l-2 2M3 15l2-2',
  next: 'M2 12h19M14 5l7 7-7 7',
};
function figure(label, symbol, contents) {
  return `<figure><figcaption><svg viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-linejoin="round" stroke-linecap="round" stroke-width="1.8"><path d="${symbols[symbol]}"/>
    </svg>${label}</figcaption>${contents}</figure>`;
}

const browser = await chromium.launch({ headless: true, args: ['--force-color-profile=srgb', '--disable-lcd-text'] });
try {
  const page = await browser.newPage();
  async function draw(name, html, width = 1920, height = 1080) {
    await page.setViewportSize({ width, height });
    await page.setContent(`<!DOCTYPE html><meta charset="utf-8"><style>${css}</style>${html}`);
    await page.evaluate(async () => {
      await Promise.all([...document.images].map(img => img.decode()));
      await document.fonts.ready;
      for (const font of document.fonts) if (font.status === 'error') throw Error(font.family);
      const brand = document.querySelector('.brand');
      if (!brand) return;
      const title = document.querySelector('h1').getBoundingClientRect();
      if (title.right > brand.getBoundingClientRect().left - 30) throw Error('Heading overlaps brand');
      for (const el of document.querySelectorAll('header p,section>*')) {
        const r = el.getBoundingClientRect();
        if (r.left < 96 || r.right > 1824 || r.bottom > 1026 || r.top < 54)
          throw Error('Outside safe area: ' + el.outerHTML.slice(0, 80));
      }
    });
    save(name, await page.screenshot(), width, height);
  }
  const card = (name, title, subtitle, content, layout = '') => draw(name,
    `<main>${silk}<header><h1>${title}</h1><p>${subtitle}</p>
      <div class="brand"><img src="${icon}">PinGleam</div></header>
      <section class="${layout}">${content}</section></main>`);
  const board = options => panel(browser, options);
  const stack = (panel, key) => `<div class="stack">${panel}${keys(key)}</div>`;

  await card('01-hero', 'Your notes, <em>on top.</em>', 'Pin your own notes window over your slides.',
    screen(frame('hero', 3.65)) + await board());
  await card('02-picker', 'Pick a <em>window.</em>', 'Click the outlined window to pin it.',
    screen(frame('pick', 2.08)) + stack(await board({ count: 0 }), 'W'));
  await card('03-opacity', 'Adjust the <em>opacity.</em>', 'Fade your notes until the slide shows through.',
    screen(frame('opacity', 2.53)) + stack(await board({ opacity: 37 }), '↑/↓'));
  await card('04-click-through', 'Click <em>through</em> your notes.', 'Advance the slide without moving your script.',
    figure('Click on your notes', 'click', screen(frame('click-through', 2.28), '<i class="ripple"></i>')) +
    figure('The slide advances', 'next', screen(frame('click-through', 2.82))));

  for (const [name, type, time, action, label] of [
    ['05-recording', 'recording', .35, 'recording', 'Screen recording'],
    ['06-meeting', 'meeting', 7.4, 'meetings', 'What the meeting receives'],
  ]) {
    const shot = x => screen(frame('off-record-' + type, time, '664:520:' + x + ':145'));
    await card(name, `Off-record for <em>${action}.</em>`, 'Windows leaves it out of screen shares and recordings.',
      figure('Your screen', 'display', shot(33)) + figure(label, type, shot(753)));
  }

  const notes = frame('hero', .17, '606:305:251:401');
  await card('07-peek', 'Hold to <em>Peek.</em>', 'All pins fade and let clicks through until you let go.',
    screen(frame('hero', 11.6), `<img class="notes" src="${notes}">`) +
    stack(await board({ opacity: 65, peek: true }), 'Space'));
  await card('08-remember', '<em>Remember</em> an app.', 'Bookmark the app and it pins itself next time it opens.',
    screen(frame('hero', 10.17)) + await board({ opacity: 65, remember: true }));
  await card('09-tray', 'Tray and <em>board.</em>', 'Manage your pins in light or dark mode.',
    await board({ view: 'flyout', theme: 'light', count: 2, remember: true }) +
    await board({ count: 2, remember: true }), 'themes');
  const shortcuts = [['Pick a window', 'W'], ['Pin front window', 'P'], ['Hold to Peek', 'Space'], ['Unpin all', 'Backspace']];
  await card('10-unpin', '<em>Unpin all</em> at once.', 'After a crash, reopen PinGleam to restore your windows.',
    await board({ count: 2, hover: '#board-unpin-all' }) +
    `<div class="plate">${keys()}${shortcuts.map(([label, key]) =>
      `<div class="row">${label}<kbd>${key}</kbd></div>`).join('')}</div>`);

  for (const [name, width, variant] of [['box-art', 2160, ''], ['poster', 1440, 'poster'], ['hero-art', 3840, 'wide']]) {
    await draw(name, `<main class="art ${variant}">${silk}<img src="${icon}">
      ${variant === 'wide' ? '' : '<h1>PinGleam</h1><p>Keep your notes on top.</p>'}</main>`, width, 2160);
  }
} finally {
  await browser.close();
}
