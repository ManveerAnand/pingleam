# PinGleam footage edit · 19 December 2026

Run `node demo/edit/edit.cjs` at the repository root. It reads the
[reviewed takes](TAKE-REPORT.md) in `D:\PinGleamFootage` and writes to
`D:\PinGleamFootage\edit\`. Pass a different footage directory as the first
argument or add `--force` to rebuild cached segments. Requires Node 22,
FFmpeg and ffprobe on PATH, Chrome and the meeting dependencies
(`npm.cmd ci --prefix demo/meeting --ignore-scripts` once). A disposable
headless browser typesets the captions and end card with the bundled fonts
and icon. FFmpeg reads only files. No live screen access is needed.

## Deliverables

All MP4s are silent 30 fps H.264 High, yuv420p with fast start. The common
frame rate accommodates the variable-rate local receiver and the short.
There is no music or voice track. Sizes below are in bytes.

| File | Seconds | Bytes |
| --- | ---: | ---: |
| `trailer-16x9.mp4` · 1920 × 1080 | 55.40 | 6,500,432 |
| `short-9x16.mp4` · 1080 × 1920 | 30.00 | 3,222,242 |

| 1280 × 720 in `loops\` | MP4 seconds | MP4 bytes | GIF seconds | GIF bytes |
| --- | ---: | ---: | ---: | ---: |
| `pick` | 7.40 | 693,369 | 7.41 | 4,250,012 |
| `opacity-click-through` | 9.20 | 629,408 | 9.16 | 2,286,430 |
| `off-record` | 7.90 | 266,965 | 7.94 | 1,604,337 |
| `peek` | 6.40 | 223,319 | 6.41 | 860,446 |

| 1920 × 1080 PNG | Bytes |
| --- | ---: |
| `stills\A2.png` | 1,282,922 |
| `stills\B1.png` | 1,506,289 |
| `stills\B2.png` | 1,463,395 |
| `stills\C1-split.png` | 1,068,255 |
| `stills\D1.png` | 1,503,122 |
| `stills\D2.png` | 1,290,346 |
| `stills\E1.png` | 674,974 |
| `poster.png` · trailer frame at 8.1 s | 1,192,031 |

## Caption list

- Trailer in order — “Notes keep falling behind your slides.” / “Pick any window.” / “Fade it.” / “Click right through it.” / C1 / C2 / “Hold to peek.” / “It remembers your apps.” / “Your shortcuts.” / “One shortcut puts everything back.”
- Short in order — “Your notes fall behind the slides.” / “Pin any open window.” / “Fade it.” / “Click right through it.” / C1 / “Hold to peek.” / “Unpin everything.”
- C1 — “Your screen” and “What the recording sees”. “Off-record · Windows leaves this out of screen shares and recordings.”
- C2 — “Your screen” and “What the meeting sees”. “Off-record · Local screen-share preview”.
- Both video comparisons add “Cameras and phones still see it.” The split loop and still carry just the two labels.
- Final three seconds of both cuts — “PinGleam” / “Free · Open source · Windows 11” / “pingleam.manveer.live”.

## Review and limits

I reviewed `review\trailer-16x9.mp4.jpg`, `review\short-9x16.mp4.jpg`,
`review\<loop name>.mp4.jpg` and `review\<loop name>.gif.jpg` at roughly
two-second intervals, plus all eight images in `review\stills-and-poster.jpg`.
The sampled frames showed no taskbar, unrelated notifications or personal
data. This was a sample review. `inventory.json` records measurements after
each run. `work\` holds temporary files and reusable segments.

C1 and C2 compare separate real passes of the same scene. The control has
Off-record off. The opposite pane has it on, using the Windows recording for
C1 and the actual local Chrome monitor-share receiver for C2. No notes were
added to either pane. The trailer's slide changes match within one frame.
No remote meeting was tested. In D1, the rule briefly reads “Presenter”,
the demo copy of Windows Notepad. Nothing was published.
