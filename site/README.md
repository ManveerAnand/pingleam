# PinGleam landing page

Serve this directory directly. From the repository root, run

```powershell
python -m http.server 8080 --bind 127.0.0.1 --directory site
```

Open [the local preview](http://127.0.0.1:8080/). No build or package install is needed.

Every file in `site/media/` is a web encode of the real footage in `D:\PinGleamFootage` (the sources stay there). Run `powershell site/sync-media.ps1` (needs ffmpeg) to rebuild them and `og.png`, then commit `site/media/`. Files are not fingerprinted and are cached for 30 days: when a clip changes, give it a new name. The trailer (`trailer.mp4`, 1080p60; `trailer-720.mp4` is what the HTML names, and `demo.js` swaps in 1080p only when the frame is wider than 720 px) loads nothing until it scrolls into view. Keep every file under Cloudflare Pages' 25 MiB limit. Keep `output/`, `dist/`, `.playwright-cli/` and the verification captures in `shots/` out of the public site.

`node site/check.cjs mobile` runs touch emulation (iPhone 15, Pixel 7, Galaxy S24/S9+, 360 to 844 px, reduced motion): overflow, 44 px tap targets, axe, CLS, first-view weight, trailer frame, autoplay and pause. `node site/check.cjs test` serves `site/` with the CSP from `_headers` and runs axe, overflow, layout shift, content rules, Store badge destinations/themes and trailer playback in 60 cases (`NODE_PATH` must point at Playwright and axe-core; it uses the installed Chrome). `BASE=https://preview.pingleam.pages.dev` tests a deployment instead. `node site/check.cjs shots <prefix>` writes PNG captures to `shots/v6/` (convert to webp before committing; v6 holds `before-` and `live-` sets). `node site/check.cjs store-shots` writes the four Store hero captures to `shots/v7/`.

## Try the demo

- All three clips (hero, trailer, Off-record) start muted when they scroll into view and pause when they leave. There is no visible play button or native control. The trailer has one glass sound toggle (top right, off at every start, muted again when it leaves view). The HTML carries `muted loop playsinline` but not `autoplay`: that attribute ignores reduced motion and makes the browser fetch video before it is seen, so `demo.js` calls `play()` from an IntersectionObserver. With reduced motion, nothing starts: the poster stays and a play/pause button appears on each clip. The same button also appears if a browser refuses autoplay (iOS low-power mode).
- Select **Pin** or press **P** with focus in the demo to replay the picker outline. In the Windows app, the pin shortcut includes Ctrl, Alt and Shift.
- Drag the opacity slider or use the arrow keys. Only the notes fade, from 100% down to 15%.
- Click the notes, turn on **Click-through**, then click the same spot. The slide and speaker line advance together. Keyboard users can press Enter or Space on the slide button.

## How the clips are framed

The crop uses four numbers in source pixels in `site.css` (`--cx --cy --cw --ch`, source width `--sw`). The hero shows the whole 1280 × 720 frame on desktop and the notes window at 640 px and below. The Off-record file is already cropped to the two screens (1280 × 636). On phones with `requestVideoFrameCallback`, CSS shows the left half and `demo.js` draws the right half (x 640, 640 × 636) of each frame on a canvas underneath. The canvas uses the right half of the same poster before playback. Other browsers keep the side-by-side comparison. If you re-record, check the crop values in both files and the canvas dimensions in `index.html`.

## Keeping it in sync

- `controls.css` carries the app's glass frame, pinned card and range styles from `ui/app.css` and the selection frame from `ui/picker/picker.css`. The card in `index.html` follows `buildCard` in `ui/app.js`, with the demo pin key and a text label for click-through. `site.css` owns the page composition (see [DESIGN-v3.md](DESIGN-v3.md)) and sizes the controls for touch. `page.css` styles the privacy and 404 pages. `demo.js` runs entirely in the browser.
- Keep `tokens.css`, the three local fonts and the icon in sync with `ui/`. The eclipse landscape is `assets/horizon.svg`. The root README uses `assets/icon-128.png`.
- Update the FAQ and its JSON-LD together. Microsoft Store is the primary Windows 11 download; GitHub Releases is the alternate installer. The software JSON-LD includes both destinations. The canonical URL, social card, sitemap and robots file use [pingleam.manveer.live](https://pingleam.manveer.live/).
- There are no inline styles. The only inline code is the theme script in the `<head>` of the three pages, and its hash is in `_headers`. If that script changes, recompute the hash.

## Playwright captures

`node site/check.cjs store-shots` writes desktop (1440 px) and phone (360 px) hero captures, light and dark, to [shots/v7/](shots/v7/). These show the official self-hosted Store badges and alternate GitHub link.

The badge files in `assets/microsoft-store-{dark,light}.svg` are unchanged artwork from Microsoft's [badge generator](https://get.microsoft.com/badge): [dark](https://get.microsoft.com/images/en-us%20dark.svg) and [light](https://get.microsoft.com/images/en-us%20light.svg). Keep them unfiltered, in proportion, at least 32 px tall, with clear space of one quarter of the badge height per the [usage guidelines](https://download.microsoft.com/download/0/7/D/07DF43D4-B1A8-4D38-BC02-4903BB36CEE8/Microsoft_Store_Badge_Guidelines.pdf). CSS displays them at 200 × 54.7 px with 14 px clear space; OS preference and the site's theme switch choose the variant. Do not replace these with a remote script or image: the site's CSP requires self-hosted assets.

[The polish pass](shots/v4/) includes before and after captures at 1440 × 900 and 390 × 844, in light and dark. Files ending in `-fold.webp` show the first screen and `-full.webp` show the whole page. The after captures pause the hero around 2.6 seconds, when the controls appear.

### Earlier v3 captures

Before and after, in `shots/v3/`: [before dark](shots/v3/before-1440-dark-full.webp) · [before light](shots/v3/before-1440-light-full.webp) · [before mobile](shots/v3/before-390-full.webp)

[Desktop dark](shots/v3/after-1440-dark-full.webp) · [Desktop light](shots/v3/after-1440-light-full.webp) · [Mobile dark](shots/v3/after-390-dark-full.webp) · [Mobile light](shots/v3/after-390-light-full.webp) (the `-fold` files are the first screen only)
