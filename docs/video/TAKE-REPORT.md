# Trailer selects · 19 December 2026

Files are in `D:\PinGleamFootage`. The `review` subfolder has contact sheets
with four samples per take. I reviewed those samples for the intended action,
unexpected windows, notifications and personal material. No such interruptions
were visible in the selected frames. This was a sample review, so scrub the
final cuts before publishing. The raw recordings include the Windows taskbar
at times. Prefer the central action when cropping.

The MP4s are real 2560 × 1600 desktop captures at 60 fps. Each completed
shot below has three takes, including the light picker variant. The C2
receiver is the original local Chrome monitor-share WebM at variable cadence.
Its length below uses the last packet timestamp. Align the slide changes.

| Shot | Preferred file | Seconds | Edit note |
| --- | --- | ---: | --- |
| A1 | `A1-take2.mp4` | 16.433 | Two drops behind the deck, with the bottom of Notepad exposed for the return click. |
| A2 | `A2-take2.mp4` | 10.567 | Dark picker moves from Chrome to Notepad, then the board shows one pin. |
| A2 light | `A2-light-take2.mp4` | 10.500 | Light board and picker. |
| A3 | `A3-take3.mp4` | 10.050 | Notes stay above the second slide. |
| B1 | `B1-take3.mp4` | 11.383 | Slider starts at 100% and reaches 55%. Two shortcuts take it to 45%. |
| B2 | `B2-take3.mp4` | 10.850 | Two clicks through the notes advance to First light. |
| B3 | `B3-take2.mp4` | 8.700 | Peek is clearest near 4.3 s. |
| C1 screen | `C1-screen-take3.mp4` | 14.667 | Off-record off. |
| C1 capture | `C1-capture-take3.mp4` | 14.700 | Off-record on. |
| C2 screen | `C2-screen-take2.mp4` | 14.683 | Off-record off. |
| C2 capture | `C2-capture-take2.mp4` | 14.750 | Off-record on. |
| C2 receiver | `C2-receiver-take2.webm` | 17.974 | Local share with Off-record on. |
| D1 | `D1-take3.mp4` | 10.833 | Bookmark hint and return at 60%. During closure the rule reads Presenter, the temporary executable name for classic Windows Notepad. |
| D2 | No usable take | — | Reject `D2-take1.mp4`. The flyout lacks the keyboard button. |
| E1 | `E1-take1.mp4` | 15.533 | Tray icon, flyout, Pick tooltip around 8 s and board. The flyout predates the keyboard button. |
| E2 | `E2-take1.mp4` | 8.700 | Two pins restore together. |
| F1 | `F1-take2.mp4` | 20.183 | Scroll the deck, then type in Notepad. |

The C comparisons use matching, separate passes of the real scene. The
control is recorded with Off-record off. With it on, Windows leaves the
notes out of the desktop recording and the local Chrome share. Cameras and
phones still see them. No compositing, remote meeting, OBS preview or phone
footage was used.

## Pending a new screen release

The 08:29 release used in the shoot predates the flyout shortcut change.
The default demo release has since been rebuilt from this branch but has
not been run. The separate `E1-tray-take1.mp4` is a 160 × 90 crop. Exclude
it pending a fresh full-resolution hold. Keep the three full E1 takes.

See [the recorder guide](../../demo/TRAILER.md) for setup. After the owner
releases the screen again, use the following commands to avoid overwriting
the rejected files. Allow about 18–20 minutes for a full three-take run,
excluding desktop preparation and review.

```powershell
python demo/record.py --shot D2 --first 2 --takes 3 --out D:\PinGleamFootage
python demo/record.py --shot E1-tray --first 2 --out D:\PinGleamFootage
```
