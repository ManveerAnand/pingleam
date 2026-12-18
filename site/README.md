# PinGleam landing page (`site/`)

Zero-build static site for [https://pingleam.manveer.live/](https://pingleam.manveer.live/), styled with the approved Orchid Glass tokens (`tokens.css`, synced from `ui/tokens.css`), local `Syne` + `Plus Jakarta Sans` + `JetBrains Mono` fonts, Orchid Prism icons, and real app captures from `ui/shots/` and `ui/picker/shots/`.

## Preview locally

Serve `site/` with any static HTTP server:

```powershell
npx --yes serve site
# or: python -m http.server 8080 --directory site
```

Publish the contents of `site/` directly (excluding gitignored `output/`). No build step, framework, or runtime dependency is required.

## Included files

- `index.html`, `tokens.css`, `site.css` — Orchid Glass landing page (dark default + automatic OS light mode + optional header toggle).
- `favicon.svg`, `favicon.ico`, `icon.svg`, `apple-touch-icon.png` — Orchid Prism icons from `brand/final/`.
- `og.png` — 1200 × 630 Orchid Open Graph social card.
- `robots.txt`, `sitemap.xml` — configured for `https://pingleam.manveer.live/`.
- `assets/` — WebP exports of `ui/shots/` and `ui/picker/shots/` plus `icon-128.png`.
- `fonts/` — local `.woff2` fonts and SIL Open Font Licenses.
- `shots/` — committed desktop (`desktop.png`) and mobile (`mobile.png`) verification captures.
