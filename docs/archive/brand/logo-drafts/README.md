# Windows icon studies

Open the preview PNGs at 100% zoom. Each board shows the colour launcher at 256, 48, 32 and 16 px, then the tray glyph between the chevron and Wi-Fi indicator on light and dark taskbars.

| Direction | What reads at 16 px | Recommendation |
| --- | --- | --- |
| [A · Tether](preview-tether.png) | The solid diamond stands out. The hook is visible but small. | Choose for a distinctive silhouette. The kite gives little indication of pinning. |
| [B · Overlap](preview-overlap.png) | A two-pixel gap separates the rear L from the front pane. Both layers stay clear in either theme. | **First choice.** The stacked panes show what stays on top and echo the frosted cards in the app. |
| [C · Pin cutout](preview-pin-cutout.png) | The broad pin head and diagonal stem show through the slab. The narrow waist softens. | Choose when identifying the pin action matters most. |

The `*-app.svg` files are the editable 1024 px masters. Below 32 px, `*-app-small.svg` keeps the main shapes and drops the bevels and reflections. Each tray master has four separately drawn sizes. The previews use resvg to rasterize the SVGs at display size.

The `*-render.png` files are separate 1024 px material studies made with built-in image generation using [prompts 1–3](../chatgpt-prompts.md). The prompts use “a window-pinning app” for the pending name and the direction’s render filename. Tether adds “Curl the hook toward the right. Keep the glint inside the edge. Clean cutout with no external haze, bloom or glow of any kind. Use a wide diamond with a short hook, never a long tail.”

## Export after selection

From this directory with Node.js 22 or later, replace `overlap` with `tether` or `pin-cutout` as needed.

```powershell
npm.cmd install --prefix . --no-save --package-lock=false @resvg/resvg-js@2.6.2 png-to-ico@3.0.2
node export.mjs overlap
```

Find the files in `out/<direction>/`. The script renders each size from its SVG and packs the transparent frames into three files.

- `app.ico` contains 16, 20, 24, 32, 40, 48, 64 and 256 px. Add 128 to `appSizes` for the extended distribution set in the production handoff.
- `tray-dark-ink.ico` uses #0B1220 on light taskbars. `tray-white-ink.ico` uses white on dark taskbars. Both contain 16, 20, 24 and 32 px.

Inspect the selected icons on Windows at 100%, 125%, 150% and 200% before release.
