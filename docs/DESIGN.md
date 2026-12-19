# Design direction (owner brief, 2026-12-18)

**Approved (G2, 2026-12-18): "Orchid glass", `docs/archive/design/explore/7-orchid/`** with the Orchid Prism icon
(`brand/final/`). Lilac/amethyst glass, apricot action accent, plum darks, no blue. This replaces the blue palette
in `docs/archive/design/tokens.css`, `docs/archive/design/prototype/` and the colour table in `brand/brand-brief.md`. Name: **PinGleam**.

The product pins windows as floating glass panes, so the app itself is glass. The parent app Alter was criticised
for looking like "an AI project": walls of text, settings lists, explanations everywhere. This app is the opposite.

- **Glass, for real:** translucent frosted surfaces over whatever is behind (Windows 11 Mica/Acrylic via Electron
  `backgroundMaterial: 'acrylic'` where it works, CSS `backdrop-filter` fallback), soft 1px light edges,
  inner highlight, depth through blur and shadow, not borders. Dark and light both look right.
- **Nearly wordless:** each control is an icon, a slider or a 1–3 word label. Tooltips carry the rest.
  No paragraphs in the app. Onboarding is at most 3 short screens with motion, not text.
- **Main board (the one window people see):** the list of pinned windows as glass cards (app icon, title, a live
  opacity slider, click-through toggle, unpin), a big "Pick a window" action, and the panic "Unpin all".
  Plus a compact tray flyout with the same cards.
- **Motion:** quick, physical (spring) transitions; the picker outline glows. Respect reduced motion.
- **Accessible:** contrast holds on any wallpaper (blur + tint behind text), full keyboard use, visible focus.
- Only show controls for features that work (see CLAUDE.md).
