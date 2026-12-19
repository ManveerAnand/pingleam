# PinGleam site v3: design plan

Owner's verdict on v2: "not as professional as I want, still looks like a UI flaw, light theme not good."
Diagnosis from the screenshots: every section is the same two-column slab; both clips float in grey frames with
empty bands; the hero clip is shown at 560 px so the app is unreadable; body copy is 14 px and faint; light mode is a
tinted copy of dark with heavy dark media dropped on it.

## Concept: the prompter desk

PinGleam puts notes in front of what you are doing. The site is built the same way: **one dark object (the screen)
sitting on a desk, with the words laid out around it like a script.** Dark theme = the stage after the lights go
down. Light theme = a paper script on a pale desk, and the clips live inside a deliberately dark plum "monitor",
so dark media is the point of the composition and not a leftover.

## Palette (4–6 per theme, hex)

| Role | Dark "stage" | Light "paper desk" |
|---|---|---|
| Page | night plum `#150C1F` | warm paper `#FBF7F4` |
| Plate (sections, desk) | `#1E1229` | orchid wash `#F2E9F4` |
| Ink | `#F6EEFB` | `#1D1424` |
| Ink 2 (secondary) | `#CBB9DB` | `#4A3A57` |
| Rule | `#3A2850` | `#D9CCDD` |
| Orchid | `#C79BF2` | `#6B2FA3` |
| Apricot | `#FF9A45` | `#B3430B` (text), button keeps the glowing apricot with dark ink |
| Monitor (both) | `#1E1129` bezel, `#0F0816` glass edge | same |

Contrast targets: ink on page ≥ 14:1 both themes, ink 2 ≥ 7:1 in light and ≥ 8:1 in dark, apricot text ≥ 5:1.
No blue anywhere.

## Type roles and scale

- **Syne** (already local) for display only: h1, h2, the two Off-record labels, wordmark, key legends.
- **Plus Jakarta Sans** for body, UI and long answers.
- **JetBrains Mono** for keys and the demo readouts.
- Scale (px, desktop / mobile): h1 88 / 44, h2 56 / 34, h3 (questions) 24 / 20, body 18 / 16, small 15 / 14.
  Line-height 1.55 body, 1.02 for display. Tracking −0.035em on display, 0 on body. Measure ≤ 62 ch.
  Display weight 700, never gradient fill, never a coloured word.

## Layout, per section

```
HEADER   wordmark ............................ Try it  Off-record  Hotkeys  FAQ  GitHub  (theme)

HERO     Read the next line.            | Pin any window on top, fade it,
         Click right through.           | click through it, and keep it out
         (h1 spans 7/12)                | of screen shares.  [ Get it from Microsoft Store ]
         +--------------------------------------------------------------+
         | monitor bezel                                                |
         |   clip fills frame exactly, cropped to the app (16:8.5)      |
         |                                                    [pause]   |  control inside, bottom-right
         +--------------------------------------------------------------+
         (no empty space under it: the next band starts at the bezel's shadow)

TRY IT   Try it                        left-aligned h2 + 1 line, then the demo centred on a desk plate
         +---------- desk plate (orchid wash / plum) ------------------+
         |   [ slides + notes ]                                        |
         |      [ glass card: Pin | click-through | opacity ]          |
         +-------------------------------------------------------------+

OFF-RECORD  (full-bleed dark band, both themes)
         Your screen           |  What the meeting receives     <- the two labels ARE the h2, display size
         +---------------------+--------------------------------+
         | clip, label strip cropped off, edge to edge          |
         +------------------------------------------------------+
         Windows leaves this out of screen shares and recordings. | how it works paragraph
         Cameras and phones still see it.                         | (two columns on desktop)

HOTKEYS  Hold [Ctrl][Alt][Shift] and press          keyboard plate (4-col grid, one key size)
         +-----------------------------------------------+
         | [W] Pick | [P] Pin  | [U] Unpin | [T] Click-through |
         | [↑] Raise| [↓] Lower| [   Backspace   ] Unpin all   |
         +-----------------------------------------------+

FAQ      Questions                single column, 64 ch, question in display-ish 24 px, answer 18 px, hairlines

CLOSE    Put your notes where you can see them.   [ Get it from Microsoft Store ]
         Or download the installer from GitHub
         GitHub  Support  Privacy  MIT licence                winget pending review
```

Mobile (360–600): hero copy stacks, the monitor bleeds edge to edge and shows a **tighter crop** (deck window with the
pinned notes, 740×630 of the source), the Off-record band stacks the two labels with the clip's two halves cropped to
the same width, the keyboard plate becomes 2 columns, FAQ and close are unchanged. Wide (1600–1920): container grows
to 1360 px, the hero stage grows with it; nothing floats in the margins.

## Principles

1. **The media is the product, so it gets the room.** Every clip fills a frame whose aspect ratio is the real
   (cropped) file; crops are explicit numbers in CSS, controls live inside the frame.
2. **Each section has its own shape.** Stage, desk, full-bleed band, keyboard, single column, closing. Nothing repeats
   the "title left, content right" slab.
3. **Light mode is its own page.** Paper and ink with a dark monitor, real borders and shadows; not inverted tokens.
4. **Motion answers the user.** One orchestrated moment: the hero copy and monitor settle in on load. Everything else
   moves only in response to hover, focus or a click. Reduced motion removes even that.

## Review against the generic defaults (revised before building)

| Default | In first draft? | Decision |
|---|---|---|
| Gradient text, one accented word | The v2 headline coloured the full stop | Removed; headline is solid ink. |
| ALL-CAPS eyebrows | No | None. Section heads are real sentence-case words. |
| 01/02/03 markers | The demo slide counter "01 / 03" is a real sequence | Kept only there. |
| Identical rounded cards, same grey shadow | Hotkey tiles and FAQ would have matched | Keys are keycaps on a plate (not cards); FAQ is rules and type; the monitor has its own bezel shadow; the Off-record band has none. |
| Middle-dot meta strings | Footer draft had "MIT · privacy · winget" | Footer uses spaced links and one plain sentence. |
| Arrows on links | v2 had one on GitHub | None. |
| Fade-up on every section | Draft had it | Hero only. |
| Hero = copy left, screenshot right | Draft was this | Now headline and copy in one row and a wide monitor beneath, so the clip is large enough to read the notes. |
| Closing CTA band with soft gradient blob | Draft had it | A flat type-led close on the page colour with a rule; no blob. |

## Self-critique log

Screenshots are in `shots/v3/` (before and after, 1440 and 390, both themes). Three passes on my own captures.

**Pass 1 (first 1440 render, both themes).**
- Hero worked: the notes, glowing picker outline and panel read at 1x. But the first screen at 1440×900 showed only the top
  third of the monitor, because the hero copy block took 84 px above and 60 px below. Fixed by tightening the hero padding so
  the notes are on the first screen.
- Hotkeys looked like a thin strip: 60 px keys in a 1240 px plate left it feeling empty. Fixed with larger keycaps (80 × 72 px
  keys, 5 rem key column, Backspace on the same left edge), bigger labels.
- The closing was a heading and a button on a big empty right half. Added the Orchid Prism icon as the plate's one graphic
  and gave the closing a two-column grid.
- Dark mode: the desk and the page are close in value (`#1E1229` vs `#150C1F`). Kept it: the seam behind the monitor is quiet on
  purpose, and the bezel carries the edge with a lilac ring and glow.

**Pass 2 (390, 360 and 1920).**
- The mobile hero crop started at x = 140 and sliced the "T" off "Totality". Re-measured against the source frame and widened to
  810 × 650 starting at x = 60.
- The footer links vanished on mobile: the rule that hides header links under 720 px also matched the footer nav. Scoped it to
  `header nav`.
- Mobile keycaps were 56 px wide beside two-line labels that wrapped to four words per line. Changed each key to sit above its
  label, in two columns, and aligned rows to the top so a wrapped label cannot push its neighbour out of line.
- 1920: the container grows to 1380 px and the monitor with it; nothing floats in the margins. The demo stays 820 px on its
  desk, which looks deliberate rather than lost.

**Pass 3 (final captures, focus and interaction).**
- Keyboard: Tab reaches the pause button after the download link, and the 3 px ring is visible on top of the clip (checked
  in a screenshot). Reduced motion keeps the poster and native controls (axe and layout checks were also run with it).
- Demo in both themes: slider, pin outline, click-through and slide advance all work and read as part of the page, not a pasted
  widget; the glass card keeps the app's real materials.
- Not changed: the hero clip's right half is empty wallpaper (that is how the take was recorded). I accepted it because the panel
  is legible and the empty area frames it; a re-record with a tighter window layout would be better.
