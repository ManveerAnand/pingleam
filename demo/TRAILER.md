# Raw trailer takes

Run from the repository root on Windows 11. `--dry-run` is offline and prints the
same action list as the live path. Times exclude startup, state checks, the
receiver tail and encoder shutdown. Coordinates use Windows logical pixels.
The scene is 1104 × 608 centred on the display. Board and flyout coordinates
start at their respective client origins. Windows places the tray icon and
flyout, so their positions are resolved live. The tray origin is the centre
of the PinGleam notification icon.

```powershell
python demo/record.py --shot all --takes 3 --dry-run
python -m pytest demo
```

## Before a live shoot

Every live command below takes over the mouse and keyboard and records the
**entire monitor**, including notifications, the taskbar and wallpaper. Get
the owner's go-ahead. Follow the [desktop checklist](../docs/video/RECORDING-PLAN.md).
Choose a clean real wallpaper, pause animated wallpapers, minimise other windows
and leave one monitor enabled. Use normal text size and 125% or 150% DPI at
1920 × 1080 or higher. Leave the PinGleam notification icon on the taskbar
outside overflow for D2 and E1. Use default hotkeys, default opacity and no
Remember rules. Quit PinGleam first. The recorder refuses to reuse an instance
or a pending recovery journal.

Use Python 3.12, ffmpeg and ffprobe on PATH, installed Google Chrome, and a
current desktop release build. The default executable here is
`D:\cargo-target\pingleam-demo\release\pingleam.exe`. Pass `--app` for a
different release location. D2 requires the flyout keyboard button from
`f1ee38d` or later. C2 also needs Node 22 and a one-time
`npm.cmd ci --prefix demo/meeting --ignore-scripts`. The Chrome and WebView2
profiles are disposable. The original copy of classic Windows Notepad runs
from a temporary folder with a copy of the talk notes. Only the temporary
copy is edited. D1 and D2 use the real settings file, undo the demo rule
or shortcut through the UI and restore the original file contents on exit.

## Record

Use one command per shot. The shot names are A1, A2, A2-light, A3, B1, B2,
B3, C1, C2, D1, D2, E1, E2 and F1. A2-light toggles the actual PinGleam
theme. E1 includes three opening seconds for a tray crop. The optional
`--shot E1-tray` records a dedicated full-display hold with two-second
handles for a later close-up. Use `--shot all` to do the complete sequence
including A2-light and excluding the extra tray hold. Budget about 18–20
minutes for three takes of each, plus setup and review. Existing takes are protected. To resume or
retake, set `--first` to an unused take number.

```powershell
python demo/record.py --shot B2 --takes 3 --out D:\PinGleamFootage
```

The MP4s are native-size 60 fps H.264, no audio. Leave the PC alone while
recording. Hold Escape during a pointer move to abort. Inspect the journal
and any partial video before retrying an interrupted shot. The raw files
include two-second handles and intentional pauses around clicks. Trim for
the target lengths in the edit. The older `--capture` and `record.ps1`
commands produce the cropped demo assets and are separate from this workflow.

## Off-record and review

Each C take performs the same slide actions twice. `-screen` is the control
pass with Off-record off. `-capture` is the actual desktop recording with
Off-record on. These are separate passes. C2 also saves the unchanged local
Chrome monitor-share track as `C2-receiver-takeN.webm`. It requests 60 fps,
but Chrome may vary cadence and dimensions. Use the slide changes for sync.
See the [receiver notes](meeting/README.md) for limits. No remote call, phone
camera or OBS preview is part of the automated test.

Generate full-frame contact sheets in the output folder's `review` subfolder
after the files have closed. Each row samples four moments from one take.
Check for toasts and personal data, verify the action and read the controls
at full resolution when needed. Confirm that the notes appear in the control
and that the deck advances without notes in both captured views.

```powershell
python demo/review.py A1 A2 A2-light A3 B1 B2 B3 C1-screen C1-capture C2-screen C2-capture C2-receiver D1 D2 E1 E2 F1
```
