# README footage

The README's official Store card uses `microsoft-store-dark.svg` and `microsoft-store-light.svg`, copied unchanged from Microsoft's [dark](https://get.microsoft.com/images/en-us%20dark.svg) and [light](https://get.microsoft.com/images/en-us%20light.svg) badge artwork. A `<picture>` selects the GitHub theme. Keep the artwork proportional, at least 32 px tall, with a quarter-height clear space; see the [badge guidelines](https://download.microsoft.com/download/0/7/D/07DF43D4-B1A8-4D38-BC02-4903BB36CEE8/Microsoft_Store_Badge_Guidelines.pdf). The card renders at 200 px wide (54.7 px tall), with a centered paragraph and blank lines around it.

The README uses the approved Windows recordings from 2026-12-19, cut from the trailer shoot. These are recordings of the app, rather than the earlier staged demo. The motion trailer poster links to the [trailer on the website](https://pingleam.manveer.live/#trailer).

| File | Action | Bytes |
|---|---|---:|
| `pick-real.gif` | Pick and pin a notes window | 4,250,012 |
| `opacity-click-through.gif` | Fade notes and click the presentation through them | 2,286,430 |
| `off-record.gif` | Compare the presenter's screen with Windows desktop capture | 1,604,337 |
| `peek.gif` | Hold Peek, then release to restore the pins | 860,446 |
| `trailer-poster.png` | Motion trailer poster | 1,959,084 |

All four GIFs are 1280 pixels wide and below 5 MB. They are copied without re-encoding from `edit/loops/` in the local footage output; the poster comes from `motion/poster-motion.png`. The source clips and stills remain outside Git.

## What Off-record shows

The presenter's half is a matched control take with Off-record off. A recording that respects Windows' capture exclusion cannot show the excluded copy, so the paired run illustrates the presenter's view. Pointer positions and title-bar activation can differ between runs.

The recording half in `off-record.gif` is FFmpeg's Windows desktop capture (C1). The trailer also includes C2, a local Chrome `getDisplayMedia` receiver with Off-record on. The receiver uses no microphone and makes no remote call. Neither comparison is evidence of a remote meeting app's behavior. [Receiver details](../demo/meeting/README.md), [reviewed takes](../docs/video/TAKE-REPORT.md), and [edit report](../docs/video/EDIT-REPORT.md).

Windows leaves the Off-record copy out of supported screen shares and recordings. Cameras and phones still see it. Check the intended recording or sharing setup before presenting. **Touch** brings the source back into captures while editing.

## Reproduce without desktop capture

See the [edit report](../docs/video/EDIT-REPORT.md) and [motion report](../docs/video/MOTION-REPORT.md). Editing approved takes needs no desktop access. Raw takes, timing evidence and review sheets stay outside the repository. Sample the output for private material before publication.

The other files in this directory belong to the earlier `demo/record.ps1` pipeline. They remain for its reproducible verification and are not featured in the current README or release notes. In particular, `pick.gif` is the earlier clip; `pick-real.gif` is the current one. That recorder sends real input and captures the monitor; run it only during a separately authorized recording session. `python -B demo/verify.py` checks those legacy assets, not the new trailer loops.
