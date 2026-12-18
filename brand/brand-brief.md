# PinGleam · Brand brief

**Quiet, precise, useful.** A presenter can glance at the next line and keep talking. Show one task at a time. Let the glass explain how two windows can occupy the same space.

- Use short verbs and familiar nouns. “Pick a window.” “Opacity.” “Unpin all.” Save explanations for tooltips and the website.
- Show actual Windows captures with a short, readable script. Put the next sentence near the lens. Leave the Record button visible through the note.
- Give the glass one light source at upper left, a 1 px inner glint, soft contact shadow and frosted edges. Reserve a cyan glow for the picker. Respect reduced motion.

## Colour

Solid artwork values drawn from the prototype’s `design/tokens.css`. Ratios below compare opaque foregrounds against the corresponding solid base.

| Role | Light | Dark |
|---|---|---|
| Glass base | `#F4F8FE` | `#10141D` |
| Main type | `#0B1220` · 17.57:1 | `#F8FBFF` · 17.75:1 |
| Secondary type | `#1C283E` · 13.85:1 | `#DAE4F4` · 14.37:1 |
| Active slider / action | `#006CE0` · 4.67:1 | `#56C2FF` · 9.26:1 |
| Text on solid action | `#FFFFFF` · 4.97:1 on blue | `#061322` · 9.39:1 on cyan |
| Focus ring | `#005FCC` | `#7FD4FF` |
| Unpin all | `#C81E3B` | `#FF7A8A` |

Start at 74% light or 68% dark surface tint with 32 px blur. Test rendered pixels over black, white and busy wallpaper, including hover and focus. Increase tint or use solid backing where needed. Aim for [4.5:1 for normal text](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) and [3:1 for essential controls](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html). A bright rim alone cannot indicate focus. Pair the ring with a contrasting offset and show toggle position as well as colour.

## Typography

- [Plus Jakarta Sans](https://github.com/tokotype/PlusJakartaSans) 700 for the wordmark and headlines, 600 for 14 px controls, 400 for 16 px site copy. Preserve the chosen spelling and capitals. Give the wordmark half a cap height of clear space.
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) 500 for 12 px keycaps and percentages. Bundle fonts locally with their SIL Open Font Licenses. Use Segoe UI and Consolas as Windows fallbacks.

## Three icon directions

| Concept | Large app icon | What survives at 16 px |
|---|---|---|
| A · Tether | A tilted diamond of ice glass with a short bent tail. A bright facet stops at the tether. | Solid diamond and thick hooked tail. Strongest outline. |
| B · Overlap | Two offset rounded panes, rear sapphire and front frosted. One luminous intersection. | A front pane with a separated L behind it. Best explanation of layering. |
| C · Pin cutout | One upright pane with a diagonal pushpin punched clear through the centre. | Solid slab, transparent pin with broad head and short stem. Most literal. |

Pick one silhouette and carry it through every size. Keep the mark inside the middle 84% of the launcher square. Remove grain, reflections and fine bevels below 32 px. Avoid initials, sparkle clusters and extra enclosing tiles.

**Tray standard.** Draw the monochrome version first on a 16 × 16 grid with 1 px margins, 2 px main strokes and at least 1 px open gaps. Use opaque dark ink on light taskbars and white on dark, transparent elsewhere. Hint 20, 24 and 32 px separately. Inspect both themes at native size and 100%, 125%, 150% and 200% scaling. Reject a mark if its shape needs colour or a tooltip to distinguish it.

See [production prompts and export checklist](chatgpt-prompts.md).
