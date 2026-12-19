<p align="center">
  <img src="site/assets/icon-128.png" alt="PinGleam icon" width="84" height="84">
</p>

<h1 align="center">PinGleam</h1>

<p align="center">
  Pin any window on top, fade it, click through it, and keep it out of screen shares.
</p>

<p align="center">
  <a href="https://github.com/ManveerAnand/pingleam/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/ManveerAnand/pingleam?color=8b5fbf"></a>
  <a href="https://github.com/ManveerAnand/pingleam/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/ManveerAnand/pingleam/total?color=8b5fbf"></a>
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-orange">
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-8b5fbf">
  <a href="https://buymeacoffee.com/manveeranand"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-support-FFDD00?logo=buymeacoffee&logoColor=000"></a>
</p>

<p align="center">
  <a href="https://pingleam.manveer.live">Website</a> ·
  <a href="https://github.com/ManveerAnand/pingleam/releases/latest">Download</a> ·
  <a href="#hotkeys">Hotkeys</a> ·
  <a href="#faq">FAQ</a>
</p>

<p align="center">
  <img src="media/hero.gif" alt="Pick a notes window, fade it over a recording preview, click through it, then turn on Off-record" width="800">
</p>

PinGleam is a small Windows 11 tray app. Point at a window you already have open, such as your script in Notepad, speaker notes or a PDF, and it floats above everything else. It changes how that window is shown and nothing else: no AI, no transcription, no cloud.

It is free, about 4 MB and runs locally.

## What it does

### Pick a window

Click **Pick a window** (or press `Ctrl+Alt+Shift+W`), then click the window you want. The picker outlines whatever is under the pointer, on any monitor. To pin the window already in front, press `Ctrl+Alt+Shift+P`.

<img src="media/pick.gif" alt="The picker outlines a notes window and pins it on click" width="600">

### Opacity

Fade a pinned window from 100% down to 15% with its slider, or with `Ctrl+Alt+Shift+Up` and `Down`. Read your notes and still see the preview or slides beneath them.

<img src="media/opacity.gif" alt="An opacity slider fading a notes window over a recording preview" width="600">

### Click-through

Turn on click-through and mouse clicks pass through the pinned window to the app behind it, so you can press Record or advance a slide without moving your notes. Turn it off to scroll or edit. `Ctrl+Alt+Shift+T` toggles it.

<img src="media/click-through.gif" alt="A click lands on the slide behind a pinned notes window" width="600">

### Off-record

Turn on **Off-record** for a pinned window and Windows leaves it out of screen shares and recordings. Cameras and phones still see it.

**How it works.** PinGleam can't change another app's capture setting, and it doesn't inject code into other apps. Instead it opens its own window, marks that window as excluded from capture with a standard Windows setting (`SetWindowDisplayAffinity`), and shows a live copy of your window inside it. The real window waits off-screen. The copy follows opacity and click-through, and you can drag it like any window.

Your screen, and what a screen recording keeps:

<img src="media/off-record-recording.gif" alt="Side by side: notes visible on your screen, absent from the screen recording" width="800">

Your screen, and what a meeting receives (a browser screen-share stream):

<img src="media/off-record-meeting.gif" alt="Side by side: notes visible on your screen, absent from what the meeting receives" width="800">

Things to know:

- The copy is a picture. To type in the notes, press **Touch** (the pencil) on the pinned card. That brings the real window back so you can edit it, and **while it is out, shares and recordings show it**. Turn Off-record back on when you are done.
- Scrolling the copy with the mouse wheel reaches some apps (Notepad and Obsidian in our tests) and not others. If it doesn't scroll, use Touch.
- If you share a single window or browser tab instead of the whole screen, nothing floating on top is in the share in the first place.
- Off-record covers capture done by Windows. A phone pointed at the screen, a camera, and anything that captures outside Windows still see it.

### Peek

Hold `Ctrl+Alt+Shift+Space` and every pinned window fades almost away and lets clicks through, so you can read or click what is behind it. Let go and each one returns to its own opacity and click-through. The board also has a hold-to-peek button.

### Remember per app

Click the bookmark on a pinned card and PinGleam remembers that app's opacity, click-through and Off-record setting. The next time the app opens, its main window is pinned the same way. Remembered apps that are closed show as dimmed rows; click the bookmark again to forget one.

### Unpin all, and crash-safe restore

`Ctrl+Alt+Shift+Backspace` unpins everything, and it works even when a window is click-through. Before PinGleam changes a window it saves the window's original styles to disk. Unpinning, quitting, or reopening PinGleam after a crash puts each window back exactly as it was.

<img src="media/unpin-all.gif" alt="Unpin all returns every pinned window to normal" width="600">

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="media/app-light.png">
    <img src="media/app-dark.png" alt="The PinGleam board with one pinned window, its opacity slider and the Off-record switch" width="420">
  </picture>
</p>

## Why PinGleam

Other tools do parts of this well. This table is a summary, and each tool's own docs are the source of truth.

| | PinGleam | [PowerToys Always On Top](https://learn.microsoft.com/en-us/windows/powertoys/always-on-top) | [WindowTop](https://windowtop.info/) | [OnTopReplica](https://github.com/LorenzCK/OnTopReplica) | [DeskPins](https://efotinis.neocities.org/deskpins/) |
|---|---|---|---|---|---|
| Pins the real window | Yes | Yes | Yes | No, shows a live copy | Yes |
| Opacity | Yes | Yes, since v0.98 | Yes | Yes | No |
| Click-through | Yes | Not yet ([#47800](https://github.com/microsoft/PowerToys/issues/47800)) | Yes | Yes | No |
| Out of screen shares and recordings | Yes, per window (Off-record) | No ([#46333](https://github.com/microsoft/PowerToys/issues/46333) asks for it) | No | No | No |
| Crop or picture-in-picture | No | No (separate Crop and Lock tool) | Yes | Yes | No |
| Price | Free | Free, open source | Free; Pro is $20 per seat | Free, open source | Free, open source |
| Maintenance | New (v0.1) | Active | Active | Last push July 2023 | Last release February 2015 |

What they do well:

- **PowerToys** is maintained by Microsoft, runs on Windows 10 and 11, and adds a colored border, a sound and a game-mode pause.
- **WindowTop** has the widest toolset, including picture-in-picture, crop and a dark mode for other apps.
- **OnTopReplica** crops a window to just the region you need.
- **DeskPins** is 104 KiB, simple, and can pin automatically by window title or class.

PinGleam is for a narrower job: notes or a reference on top while you record or present, with the click and the capture handled. It doesn't crop. Source for the comparison: [docs/research/features.md](docs/research/features.md) (researched 2026-12-18).

## Install

**GitHub Releases** has the installer: [download the latest release](https://github.com/ManveerAnand/pingleam/releases/latest) and run `PinGleam_<version>_x64-setup.exe`. It installs for your user only and doesn't ask for administrator rights.

- **winget:** coming soon.
- **Microsoft Store:** coming soon.

**Windows may show a SmartScreen warning.** The installer isn't code-signed yet, so Windows says it doesn't recognize it. To continue, choose **More info**, then **Run anyway**. You can check the file against the SHA256 listed in the release notes first. The Store version will be signed by Microsoft.

Needs Windows 11. WebView2, which draws the interface, is already part of Windows 11.

Updates: the installer version asks GitHub whether a newer version exists when it starts and about every 12 hours (or right away from **Check for updates** in the tray menu). If one does, a small card offers **Update now**. It installs only if the download's signature checks out, and your pins are restored first.

## Hotkeys

Choose your shortcuts during setup or change them in **Settings > Shortcuts** using the keyboard icon on the board. Select a shortcut and press a new combination with Ctrl, Alt or Win. Esc cancels. Backspace or Delete clears any shortcut except **Unpin all**.

By default, hold `Ctrl + Alt + Shift` and press the key below.

| Key | Action |
|---|---|
| `W` | Pick a window |
| `P` | Pin the window in front |
| `U` | Unpin |
| `Up` / `Down` | Opacity up / down |
| `T` | Toggle click-through |
| `Space` (hold) | Peek behind all pins |
| `Backspace` | Unpin all (always works) |

Off-record and Touch are buttons on each pinned card, in the board and the tray flyout. Right-click the tray icon for **Pick a window**, **Unpin all** and **Start with Windows** (off by default).

## FAQ

**Does it work on Mac or Linux?** Not yet. PinGleam uses Windows window APIs, so it is Windows 11 only for now.

**Does it read my windows?** No. It changes a window's style and its place in the stacking order, and nothing else. It doesn't read what is in your windows, their memory or their files, and it doesn't inject code into other programs.

**Does it use the network?** Only the update check against GitHub Releases, at start and about every 12 hours. The Store version leaves updates to the Store. Pinning, settings and recovery data stay on your PC. There's no telemetry, account or analytics.

**Can it pin an app that runs as administrator?** No. Windows doesn't let a normal program change windows of an elevated one. PinGleam says so instead of failing quietly. Run the other app without elevation.

**Does it work over full-screen games?** No. A game in exclusive full-screen draws around the Windows desktop, and nothing can sit above it without injecting into the game, which PinGleam won't do. Borderless windowed mode works.

**Is Off-record foolproof?** No. It is a setting that tells Windows to leave one window out of screen shares and recordings. Cameras, phones and capture that doesn't go through Windows still see it. Check what your meeting app shows before you rely on it.

**What if PinGleam crashes while windows are pinned?** Open it again. It restores every window it saved before changing.

## Privacy

PinGleam runs on your PC. There is no telemetry, no account, no analytics and no AI. The only network request is the update check on GitHub (see the [privacy policy](https://pingleam.manveer.live/privacy)). It never reads other apps' content, memory or files. Settings and crash-recovery data live in `%APPDATA%\dev.windowtools.pingleam`.

## Build from source

You need Windows 11 and Rust 1.95 (MSVC toolchain).

```powershell
cd src-tauri
cargo run --locked          # run in debug
cargo test --locked         # unit tests
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

To build the installer, from the repository root: `npx --yes @tauri-apps/cli@2.12.6 build --ci -- --locked`. [CONTRIBUTING.md](CONTRIBUTING.md) covers the smoke tests, which run on a hidden desktop, and the commit rules.

## Contributing and security

Bug reports and ideas are welcome: use the [issue templates](.github/ISSUE_TEMPLATE) and read [CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Support PinGleam

PinGleam is free and stays free. If it saves you time, a coffee helps me keep building it.

<a href="https://buymeacoffee.com/manveeranand"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=000" height="40"></a>

Stars, bug reports and telling a friend help too.

## License

[MIT](LICENSE). Free to use, change and share; keep the copyright notice.
