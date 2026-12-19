// Only typography and the supplied brand mark are rendered here. All windows
// and desktop pixels come from the original takes passed to ffmpeg.
const fs = require('node:fs');
const path = require('node:path');
const { chromium } = require('../meeting/node_modules/playwright-core');

const root = path.resolve(__dirname, '../..');
const data = (file, mime) => 'data:' + mime + ';base64,' + fs.readFileSync(path.join(root, file)).toString('base64');
const font = name => data('site/fonts/' + name + '-latin.woff2', 'font/woff2');
const icon = data('brand/final/icon.svg', 'image/svg+xml');
const css = `
  @font-face {font-family:Jakarta;src:url(${font('plus-jakarta-sans')});font-weight:200 800}
  @font-face {font-family:Syne;src:url(${font('syne')});font-weight:400 800}
  * {box-sizing:border-box}
  body {margin:0;color:white;font:650 46px/1.28 Jakarta;letter-spacing:-.025em;text-align:center}
  .pill {display:inline-block;background:linear-gradient(165deg,#191c27ee,#080a14e8);
    border:1.5px solid #ffffff38;box-shadow:inset 0 1px #ffffff20,0 8px 30px #05071336;
    border-radius:72px;padding:17px 38px 21px}
  .caption {position:absolute;left:0;right:0;bottom:46px}
  .top {bottom:auto;top:49px}
  .phone {font-size:58px;line-height:1.22;top:156px;bottom:auto}
  .phone .pill {border-radius:50px;padding:23px 42px 28px}
  .matte {position:absolute;inset:0;background:linear-gradient(#080b14 0 13%,transparent 28% 72%,#080b14 87%)}
  .label {position:absolute;width:50%;font-size:37px;line-height:92px;font-weight:650}
  .vertical .label {width:100%;line-height:84px;font-size:41px}
  .note {position:absolute;bottom:26px;left:0;right:0;font-size:38px}
  .note .pill {padding:15px 40px 19px;border-radius:44px}
  .note small {display:block;font-size:30px;margin-top:7px;color:#e0e1e6;font-weight:500}
  .vertical .note {font-size:38px;bottom:49px}
  .vertical .note small {font-size:31px}
  .vertical .note .pill {border-radius:36px}
  .end {position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;
    background:radial-gradient(ellipse 46% 60% at 50% 26%,#722b9870,transparent 85%),
      radial-gradient(ellipse 75% 80% at 0 105%,#6e20a83a,transparent 75%),
      radial-gradient(ellipse 65% 75% at 101% 99%,#AD63EE26,transparent 75%),#140923}
  .end img {width:300px;filter:drop-shadow(0 18px 35px #12052080)}
  .end b {font:750 154px/1.14 Syne;letter-spacing:-.045em}
  .end span {font:550 43px/1.4 Jakarta;color:#f5eafc;margin-top:24px}
  .end strong {font:700 49px/1.4 Jakarta;color:#f4baff;margin-top:58px}
  .vertical .end img {width:340px}
  .vertical .end b {font-size:130px}
  .vertical .end span {font-size:44px;margin-top:44px}
  .vertical .end strong {font-size:57px;margin-top:90px}
`;

function layout({end, split, vertical, label, caption, top, graphic}) {
  if (end) return `<div class="end"><img src="${icon}"><b>PinGleam</b>
    <span>Free · Open source · Windows 11</span><strong>pingleam.manveer.live</strong></div>`;
  if (split) {
    const line = split === 'meeting' ? 'Off-record · Local screen-share preview' :
      'Off-record · Windows leaves this out of' + (vertical ? '<br>' : ' ') + 'screen shares and recordings.';
    return `<div class="label">Your screen</div><div class="label" style="${vertical ? 'top:840px' : 'right:0'}">${label}</div>
      ${graphic ? '' : `<div class="note"><div class="pill">${line}<small>Cameras and phones still see it.</small></div></div>`}`;
  }
  return (vertical ? '<div class="matte"></div>' : '') +
    `<div class="caption ${vertical ? 'phone' : top ? 'top' : ''}"><div class="pill">${caption}</div></div>`;
}

module.exports = async function titles(jobs) {
  const browser = await chromium.launch({channel:'chrome', headless:true});
  try {
    const page = await browser.newPage();
    for (const job of jobs) {
      await page.setViewportSize({width:job.w, height:job.h});
      await page.setContent(`<style>${css}</style><body class="${job.vertical ? 'vertical' : ''}">${layout(job)}</body>`);
      await page.evaluate(async () => {
        await document.fonts.ready;
        await Promise.all([...document.images].map(image => image.decode()));
        if (![...document.fonts].some(f => f.family === 'Jakarta' && f.status === 'loaded') ||
            [...document.fonts].some(f => f.status === 'error')) throw Error('Brand font did not load');
        if (document.documentElement.scrollWidth > innerWidth) throw Error('Title overflows frame');
      });
      await page.screenshot({path:job.png, omitBackground:true});
    }
  } finally { await browser.close(); }
};
