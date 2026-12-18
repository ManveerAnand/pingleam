# PinGleam landing page

Serve this directory directly. From the repository root, run

```powershell
python -m http.server 8080 --bind 127.0.0.1 --directory site
```

Open [the local preview](http://127.0.0.1:8080/). No build or package install is needed.

The hero and Off-record clips live in `site/media/` and come from the shared `media/` folder. Once `media/hero.mp4` and `media/off-record-meeting.mp4` exist, run `pwsh site/sync-media.ps1` (needs ffmpeg). It copies both clips and cuts a poster for each, then commit `site/media/`. Without them the page shows empty video frames. Keep `output/`, `dist/`, `.playwright-cli/` and the verification captures in `shots/` out of the public site.

## Try the demo

- The video clips autoplay muted and loop only while on screen, after the page has loaded. With reduced motion they stay on the poster with native controls. Otherwise a Pause button stops them.
- Select **Pin** or press **P** with focus in the demo to replay the picker outline. In the Windows app, the pin shortcut includes Ctrl, Alt and Shift.
- Drag the opacity slider or use the arrow keys. Only the notes fade, from 100% down to 15%.
- Click the notes, turn on **Click-through**, then click the same spot. The slide and speaker line advance together. Keyboard users can press Enter or Space on the slide button.

## Keeping it in sync

- `controls.css` carries the app's glass frame, pinned card and range styles from `ui/app.css` and the selection frame from `ui/picker/picker.css`. The card in `index.html` follows `buildCard` in `ui/app.js`, with the demo pin key and a text label for click-through. `site.css` sizes the controls for touch and lays out the scene. `demo.js` runs entirely in the browser.
- Keep `tokens.css`, the three local fonts and the icon in sync with `ui/`. The eclipse landscape is `assets/horizon.svg`. The root README uses `assets/icon-128.png`.
- Update the FAQ and its JSON-LD together. The software metadata and download link target Windows 11 and GitHub Releases. The canonical URL, social card, sitemap and robots file use [pingleam.manveer.live](https://pingleam.manveer.live/).

## Playwright captures

[Desktop dark](shots/desktop-dark.webp) · [Desktop light](shots/desktop-light.webp) · [Mobile dark](shots/mobile-dark.webp) · [Mobile light](shots/mobile-light.webp)

[Pin](shots/demo-1-pin.webp) → [Fade](shots/demo-2-fade.webp) → [Enable click-through](shots/demo-3-through.webp) → [Advance](shots/demo-4-advance.webp) → [Advance again](shots/demo-5-light.webp)
