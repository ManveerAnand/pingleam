# PinGleam landing page

Serve this directory directly. From the repository root, run

```powershell
python -m http.server 8080 --bind 127.0.0.1 --directory site
```

Open [the local preview](http://127.0.0.1:8080/). No build or package install is needed.

The hero and Off-record clips live in `site/media/` and come from the shared `media/` folder. Once `media/hero.mp4` and `media/off-record-meeting.mp4` exist, run `pwsh site/sync-media.ps1` (needs ffmpeg). It copies both clips and cuts a poster for each, then commit `site/media/`. Without them the page shows empty video frames. Both posters are full-width frames of the clip. Keep `output/`, `dist/`, `.playwright-cli/` and the verification captures in `shots/` out of the public site.

## Try the demo

- The muted hero starts when its monitor settles. Off-record waits for Play. Both clips pause when they leave the screen, and each has a Play/Pause button. Reduced motion skips the entrance and leaves both posters still until you press Play.
- Select **Pin** or press **P** with focus in the demo to replay the picker outline. In the Windows app, the pin shortcut includes Ctrl, Alt and Shift.
- Drag the opacity slider or use the arrow keys. Only the notes fade, from 100% down to 15%.
- Click the notes, turn on **Click-through**, then click the same spot. The slide and speaker line advance together. Keyboard users can press Enter or Space on the slide button.

## How the clips are framed

The crop uses four numbers in source pixels in `site.css` (`--cx --cy --cw --ch`, source width `--sw`). The hero shows the app on desktop and the notes window at 640 px and below. Off-record drops the recording’s 78 px label strip. On phones with `requestVideoFrameCallback`, CSS shows the left half and `demo.js` draws the right half of each frame on a canvas underneath. The canvas uses the right half of the same poster before playback. Other browsers keep the side-by-side comparison. If you re-record, check the crop values in both files and the canvas dimensions in `index.html`.

## Keeping it in sync

- `controls.css` carries the app's glass frame, pinned card and range styles from `ui/app.css` and the selection frame from `ui/picker/picker.css`. The card in `index.html` follows `buildCard` in `ui/app.js`, with the demo pin key and a text label for click-through. `site.css` owns the page composition (see [DESIGN-v3.md](DESIGN-v3.md)) and sizes the controls for touch. `page.css` styles the privacy and 404 pages. `demo.js` runs entirely in the browser.
- Keep `tokens.css`, the three local fonts and the icon in sync with `ui/`. The eclipse landscape is `assets/horizon.svg`. The root README uses `assets/icon-128.png`.
- Update the FAQ and its JSON-LD together. The software metadata and download link target Windows 11 and GitHub Releases. The canonical URL, social card, sitemap and robots file use [pingleam.manveer.live](https://pingleam.manveer.live/).
- There are no inline styles. The only inline code is the theme script in the `<head>` of the three pages, and its hash is in `_headers`. If that script changes, recompute the hash.

## Playwright captures

[The polish pass](shots/v4/) includes before and after captures at 1440 × 900 and 390 × 844, in light and dark. Files ending in `-fold.webp` show the first screen and `-full.webp` show the whole page. The after captures pause the hero around 2.6 seconds, when the controls appear.

### Earlier v3 captures

Before and after, in `shots/v3/`: [before dark](shots/v3/before-1440-dark-full.webp) · [before light](shots/v3/before-1440-light-full.webp) · [before mobile](shots/v3/before-390-full.webp)

[Desktop dark](shots/v3/after-1440-dark-full.webp) · [Desktop light](shots/v3/after-1440-light-full.webp) · [Mobile dark](shots/v3/after-390-dark-full.webp) · [Mobile light](shots/v3/after-390-light-full.webp) (the `-fold` files are the first screen only)
