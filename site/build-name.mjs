import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const dist = join(root, 'dist');
const [name, domain = 'example.com'] = process.argv.slice(2);

// Only accept characters safe in text, HTML attributes, URLs and JSON strings.
if (!name || !/^[\p{L}\p{N}][\p{L}\p{N} .-]*$/u.test(name) ||
    !/^(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}$/i.test(domain)) {
  throw new Error('Usage: node site/build-name.mjs "Product Name" [example.com]');
}
if (domain === 'example.com') console.warn('Preview domain only. Pass the final hostname before publishing.');

mkdirSync(dist, { recursive: true });
for (const file of ['site.css', 'tokens.css', 'favicon.svg', 'ribbon.svg', 'flyout-light.png',
                    'jakarta.woff2', 'Plus-Jakarta-Sans-LICENSE.txt']) {
  copyFileSync(join(root, file), join(dist, file));
}

function render(file) {
  return readFileSync(join(root, file), 'utf8').replaceAll('{NAME}', name).replaceAll('{DOMAIN}', domain);
}
for (const file of ['robots.txt', 'sitemap.xml']) writeFileSync(join(dist, file), render(file));

const page = render('index.html');
// FAQ entries use plain text so search engines get the same words as readers.
const questions = [...page.matchAll(/<summary>([^<]+)<\/summary>\s*<p>([^<]+)<\/p>/g)];
if (questions.length !== 5) throw new Error('Expected five plain-text FAQ entries');
const faq = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: questions.map(([, question, text]) => ({
    '@type': 'Question', name: question, acceptedAnswer: { '@type': 'Answer', text }
  }))
};
const html = page.replace('{FAQ}', JSON.stringify(faq, null, 2));
for (const [, schema] of html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)) {
  JSON.parse(schema);
}
writeFileSync(join(dist, 'index.html'), html);

// Render the same local hero as a social card. The deployed page never needs a browser binary.
const browser = process.env.BROWSER_PATH || [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/chromium', '/usr/bin/google-chrome', '/usr/bin/microsoft-edge'
].find(existsSync);
if (!browser) throw new Error('Set BROWSER_PATH to an Edge or Chromium executable to generate og.png.');

const temp = mkdtempSync(join(tmpdir(), 'site-preview-'));
try {
  const preview = join(temp, 'card.html');
  const base = pathToFileURL(dist + '/').href;
  const style = '<style>' + readFileSync(join(root, 'card.css'), 'utf8') + '</style>';
  writeFileSync(preview, html.replace('<head>', '<head><base href="' + base + '">')
    .replace('</head>', style + '</head>'));
  const png = join(temp, 'og.png');
  execFileSync(browser, ['--headless', '--disable-gpu', '--no-first-run', '--hide-scrollbars',
    '--force-device-scale-factor=1', '--window-size=1200,630', '--virtual-time-budget=1500',
    '--user-data-dir=' + join(temp, 'profile'), '--screenshot=' + png, pathToFileURL(preview).href],
    { timeout: 30000, windowsHide: true, stdio: 'pipe' });
  const image = readFileSync(png);
  if (image.readUInt32BE(16) !== 1200 || image.readUInt32BE(20) !== 630) throw new Error('Unexpected card size');
  copyFileSync(png, join(dist, 'og.png'));
} finally {
  rmSync(temp, { recursive: true, force: true, maxRetries: 4 });
}
console.log('Static site ready in ' + dist);
