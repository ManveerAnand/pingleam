# PinGleam demo recordings

These are captures of the release app on Windows 11 at 2560 × 1600 and 150% scaling.
The presentation is a standalone version of the site's eclipse deck. The notes are
[talk-notes.txt](../demo/scene/talk-notes.txt) in classic Windows Notepad.

## What the comparisons show

**Your screen** is a second run of the same slide changes and drag path with Off-record
**off**. A screen capture that respects Windows' exclusion cannot show the excluded
window. This run illustrates the presenter's view. The mouse pointer and active title
bar can differ slightly between runs.

**Screen recording** is FFmpeg's desktop capture with Off-record on.
**What the meeting receives** is the monitor video stream from the
[local Chrome receiver](../demo/meeting/README.md), captured during that same
Off-record run. The receiver calls `getDisplayMedia` and records the video track
with MediaRecorder. It uses no microphone and places no call. Both right sides
show actual captured frames, cropped to the presentation and scaled for comparison.
The labels sit outside the captured regions.

Windows leaves this out of screen shares and recordings. Cameras and phones still
see it. Check your own sharing setup before presenting. Editing with Touch brings the
source back into view in captures.

## Reproduce

Use an idle, unlocked Windows 11 desktop with one monitor, desktop transparency on,
English Windows Notepad resources, Edge, Chrome, WebView2, Python 3.12, Node 22,
the project's Rust/MSVC build tools and FFmpeg with gdigrab, drawtext and libx264.
Use at least 1120 × 724 logical pixels. The recorder expects the standard shortcuts
and 80% default opacity. Exit your normal PinGleam instance first.

**The capture command sends real keyboard and pointer input and records your
entire monitor during the browser comparison.** Silence notifications and keep
private material away. The script uses disposable browser profiles, covers the
desktop and crops the frame. It leaves taskbar and desktop icon settings alone.
It restores the original cursor and requests focus back on the previously active
window after closing its own fixtures. Run from the repository root.

```powershell
# Headless checks, including FFmpeg testsrc
powershell -NoProfile -ExecutionPolicy Bypass -File demo/record.ps1 -Test

# Build, stage, capture, restore the desktop and encode
powershell -NoProfile -ExecutionPolicy Bypass -File demo/record.ps1

# Optional repeat encode from the local takes, without desktop access
powershell -NoProfile -ExecutionPolicy Bypass -File demo/record.ps1 -EncodeOnly

# Check formats, budgets, decoding and the notes area in every comparison frame
python -B demo/verify.py
```

The wrapper sets `CARGO_TARGET_DIR=D:/cargo-target/pingleam-demo` and runs
`npx @tauri-apps/cli@2.12.6 build --no-bundle -- --locked`. The release executable
uses its normal settings and recovery journal. No debug fixtures are enabled. The
script opens a temporary copy of Windows' classic Notepad executable and language
resources to avoid opening the demo in an existing tab. It uses a separate WebView2
profile, real hotkeys, eased pointer moves and SendInput clicks. It runs
`node demo/meeting/run.mjs 12` for the comparison.

Keep `demo/out/` and `demo/meeting/out/` private. They contain local takes,
including the uncropped monitor WebM, timing data and review sheets. Re-recording
replaces the takes. Check the review sheets and PNGs for obstructions or private
content before publishing. The contrast test is a check for this particular deck
and light Notepad background. It cannot detect every unwanted overlay.

## Files

Each clip has an H.264 MP4 at 30 fps with yuv420p and faststart, plus a looping
15 fps GIF. [encode.py](../demo/encode.py) uses FFmpeg palettegen and paletteuse
with Bayer dithering. The PNGs preserve native display resolution, with an FFmpeg
palette fallback for large frames.

| Base name | Action |
| --- | --- |
| `hero` | One continuous take paced to 12 seconds. Pick notes, fade, click through twice, then enable Off-record. |
| `pick` | Ctrl+Alt+Shift+W, the glowing outline and the first pin. |
| `opacity` | Drag the board slider down and back to 65%. |
| `click-through` | Turn on click-through and advance two slides through the notes. |
| `unpin-all` | Release both the notes and the presentation with one click. |
| `off-record-recording` | Drag the notes over the deck alongside the Windows recording. |
| `off-record-meeting` | Compare that same motion with Chrome's screen-share stream. |

`app-dark.png` and `app-light.png` show the acrylic board with one pin.
`flyout.png` shows the real compact panel positioned over the backdrop by the
script, without opening the system tray. `picker.png` is a crop of the live picker
from the hero take.
