# Static landing page

Run from the repository root with Node.js and a local copy of Edge, Chrome or Chromium.

```sh
node site/build-name.mjs "Product Name" example.com
```

Use the chosen spelling and the bare hostname. Omitting the hostname sets it to `example.com` for preview. The script expands the HTML and crawler files, derives FAQ schema from the five plain-text answers and renders a fresh 1200 × 630 `og.png` in a temporary browser profile. Set `BROWSER_PATH` to the browser executable if it is installed elsewhere.

Open `site/dist/index.html` to preview. Publish only the contents of `site/dist/`. No packages, runtime scripts or server configuration are required on the host.

Before launch, replace the placeholder favicon, confirm the product screenshot and shortcuts against the release, point Download at the installer, remove the coming-soon label and its `aria-describedby` reference, and rerun the command with the final name and domain.

The two windows in the hero use CSS crops of `design/shots/flyout-light.png`. If its layout changes, update the crop positions in `site.css`. The glass tokens come from `design/tokens.css`. The local Plus Jakarta Sans Latin variable font comes from `@fontsource-variable/plus-jakarta-sans` 5.3.1 and includes its SIL Open Font License.
