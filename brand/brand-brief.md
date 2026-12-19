# PinGleam · Brand brief

**Quiet, precise, useful.** A presenter can glance at the next line and keep talking. Show one task at a time. Let the glass explain how two windows can occupy the same space.

- Use short verbs and familiar nouns. “Pick a window.” “Opacity.” “Unpin all.” Save explanations for tooltips and the website.
- Show actual Windows captures with a short, readable script. Put the next sentence near the lens. Leave the Record button visible through the note.
- **Approved look (G2, 2026-12-18): Orchid glass.** Lilac and amethyst frosted glass, warm plum darks, iridescent prism rim and a single apricot action accent. Zero blue anywhere. Give the glass one light source at upper left, a 1.5 px inner highlight, soft contact shadow and frosted edges. Reserve the warm apricot glow (`#FF9E3D` / `#E25A12`) for the picker outline. Respect reduced motion, reduced transparency and forced colors.

## Colour

Tokens taken directly from `ui/tokens.css` (and `ui/picker/picker.css` for the picker outline). Solid-base ratios compare each foreground against the reduced-transparency solid surface (`#FAF2FF` light, `#1B0B2B` dark); composited ratios use `rgba()` over that solid base.

| Role | Light (`[data-theme="light"]`) | Dark (default) |
|---|---|---|
| Solid glass base (reduced transparency) | `#FAF2FF` | `#1B0B2B` |
| Translucent pane surface | `rgba(255, 251, 255, 0.84)` → `rgba(244, 230, 255, 0.78)` → `rgba(255, 243, 236, 0.80)` | `rgba(46, 18, 70, 0.80)` → `rgba(22, 9, 36, 0.76)` → `rgba(40, 15, 48, 0.79)` |
| Main type (`--ink-primary`) | `#220D32` · **16.40:1** (8.96:1 worst-case over `#000`) | `#FDF9FF` · **17.86:1** (8.44:1 worst-case over `#FFF`) |
| Secondary type (`--ink-secondary`) | `rgba(54, 24, 78, 0.90)` · **10.42:1** | `rgba(243, 229, 252, 0.88)` · **12.03:1** |
| Muted type (`--ink-muted`) | `rgba(74, 38, 102, 0.86)` · **7.37:1** | `rgba(232, 214, 246, 0.82)` · **9.36:1** |
| Action accent fill (`--accent-grad`) | `#FFC668` → `#FF9B38` → `#FF7629` (`--accent-lo` `#CC4B16` · **4.19:1**; `--accent` `#E8681E` · 2.99:1 — use dark ink on solid fill, not as body text) | `#FFD67A` → `#FFA83E` → `#FF7D2F` (`--accent` `#FF8E36` · **8.12:1**; `--accent-hi` `#FFD373` · **13.12:1**) |
| Text on solid action (`--ink-on-accent`) | `#220A12` · **7.03:1** on `#FF7629` · **8.93:1** on `#FF9B38` · **12.08:1** on `#FFC668` | `#220B12` · **7.31:1** on `#FF7D2F` · **9.71:1** on `#FFA83E` · **13.47:1** on `#FFD67A` |
| Click-through state (`--ghost`) | `#591486` · **10.28:1** on base · **6.87:1** on ghost tint | `#FCE8FF` · **8.46:1** on `rgba(134, 49, 202, 0.64)` |
| Picker outline / chip action | `#E25A12` · **3.37:1** / `#B73D08` · **5.21:1** | `#FF9E3D` · **9.04:1** |
| Focus ring (`--focus-outer` / `--focus-inner`) | `#C94D12` on `#FFF9FF` · **4.45:1** (**4.22:1** on base) | `#FFB24D` on `#180A26` · **10.56:1** (**10.38:1** on base) |
| Destructive / Unpin all (`--danger`) | `#B81D40` · **5.84:1** | `#FF738B` · **7.15:1** |
| Prism rim (`--orchid-rim`) | `#FFFFFF`, `#D99AFF`, `#9E4EE2`, `#FFB85C`, `#FF883A`, `#E4B4FF` | `#F4BAFF`, `#AD63EE`, `#6E20A8`, `#FFBD4C`, `#FF7D2F`, `#CD78FF` |

Use 78–84% light or 76–84% dark glass tint with 28 px blur and 190% saturation (`--blur-pane: 28px; --saturate-pane: 190%`). Test rendered pixels over black, white and busy wallpaper, including hover and focus. Hold at least [4.5:1 for normal text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) and [3:1 for essential controls](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html). In light mode, keep apricot (`#E8681E`) on filled controls paired with `#220A12` ink or step down to `#CC4B16`/`#B73D08` for non-filled text and icons. A bright rim alone cannot indicate focus: pair the outer ring (`--focus-outer`) with the inner offset (`--focus-inner`) and show toggle position as well as colour.

## Typography

- [Syne](https://fonts.google.com/specimen/Syne) 700–800 (`--font-display`) for the PinGleam wordmark and short display marks. Preserve the chosen spelling and capitals (`PinGleam`). Give the wordmark half a cap height of clear space.
- [Plus Jakarta Sans](https://github.com/tokotype/PlusJakartaSans) (`--font-sans`) 700–800 for headlines, 600 for UI controls, 400–500 for site body copy.
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) (`--font-mono`) 500–600 for keycaps, badges and tabular opacity percentages. Bundle all three fonts locally in `woff2` with their SIL Open Font Licenses. Use Segoe UI Variable / Segoe UI and Cascadia Code / Consolas as Windows fallbacks.

## Icon · Orchid Prism (approved)

The approved launcher mark is **Orchid Prism** (`brand/final/icon.svg`, `brand/final/icon-small.svg`, exported via `brand/final/export.mjs` into `src-tauri/icons/` and `site/favicon.svg`). A translucent lilac-amethyst tilted window pane floats in front of a glowing warm apricot sphere, showing both translucency and overlap in one silhouette with zero blue.

- Keep the mark inside the middle 84% of the launcher square. Use the simplified `icon-small.svg` geometry at 32 px and below, removing fine bevels and blur filters.
- **Tray standard.** Monochrome tray glyphs (`brand/final/tray-dark*.svg` and `tray-light*.svg`) are pixel-fitted separately at 16, 20, 24 and 32 px (100%, 125%, 150% and 200% scaling) with opaque dark ink on light taskbars and white ink on dark, transparent elsewhere. See [native-size preview](final/preview.png).
- Early blue-palette exploration prompts and initial concept studies remain archived in [chatgpt-prompts.md](../docs/archive/brand/chatgpt-prompts.md) and `brand/logo/` for history; shipping artwork follows Orchid Prism above.
