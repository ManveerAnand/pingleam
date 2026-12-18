<p align="center">
  <img src="site/assets/icon-128.png" alt="PinGleam icon" width="84" height="84">
</p>

<h1 align="center">PinGleam</h1>

<p align="center">
  <strong>Always on top for Windows 11 — pin any window, make it a transparent window, and click right through.</strong>
</p>

<p align="center">
  <a href="https://pingleam.manveer.live">Website</a> ·
  <a href="https://github.com/ManveerAnand/pingleam/releases/latest">Download (Releases)</a> ·
  <a href="#hotkeys">Hotkeys</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="ui/shots/main-light.png">
    <img src="ui/shots/main-dark.png" alt="PinGleam main board showing three pinned windows with live opacity sliders and click-through toggles" width="420">
  </picture>
</p>

## What it does

PinGleam is a free, local-only Windows 11 tray utility that turns any open window (Notepad, Obsidian, a PDF reader, or a browser tab) into a floating pane for recording, presenting, streaming, or reference work.

- **Pin any window on top:** point and click with the multi-monitor glowing picker, or pin the foreground window by hotkey.
- **Live opacity slider:** fade a pinned window from 15% to 100% so you can read notes and still see your slides or recording controls underneath.
- **Click-through mode:** pass mouse clicks straight through a transparent window to the app behind it; toggle it back off to scroll or edit your notes.
- **Compact tray flyout:** adjust opacity, toggle click-through, or unpin directly from the Windows system tray.
- **Always reversible:** PinGleam journals every window's original styles before pinning and restores all windows automatically on unpin, quit, or crash recovery.

## Hotkeys

Hold **`Ctrl + Alt + Shift`** and press:

| Shortcut | Action |
|---|---|
| `Ctrl + Alt + Shift + W` | Pick a window (click-to-pin overlay) |
| `Ctrl + Alt + Shift + P` | Pin foreground window |
| `Ctrl + Alt + Shift + U` | Unpin window |
| `Ctrl + Alt + Shift + Up` | Increase opacity |
| `Ctrl + Alt + Shift + Down` | Decrease opacity |
| `Ctrl + Alt + Shift + T` | Toggle click-through |
| `Ctrl + Alt + Shift + Backspace` | **Unpin all** (always works, even when click-through is on) |

## Install

PinGleam is **free** for Windows 11.

- **GitHub Releases:** download the latest installer from [Releases](https://github.com/ManveerAnand/pingleam/releases/latest). *(GitHub builds are currently unsigned, so Windows SmartScreen may show a warning.)*
- **Microsoft Store:** coming soon *(Store-signed build)*.
- **winget:** coming soon.

## Build from source

Requires **Rust 1.95** (MSVC toolchain) and **Windows 11** (WebView2 is built in).

```powershell
cd src-tauri

# Run in debug mode
cargo run --locked

# Build release bundle (requires Tauri CLI: cargo install tauri-cli --version "^2")
cargo tauri build

# Run unit tests
cargo test --locked
```

## Privacy

PinGleam runs 100% locally on your PC.

- **No telemetry, no analytics, no accounts, no cloud, and no AI.** The only network request is a check for new versions on GitHub Releases.
- **Read-only toward other apps:** PinGleam never reads other apps' content, memory, or files. It only adjusts standard Win32 window z-order and extended styles (`HWND_TOPMOST`, `WS_EX_LAYERED`, `WS_EX_TRANSPARENT`) and restores original styles when you unpin or exit.
- Settings and crash-recovery state are stored locally under `%APPDATA%\dev.windowtools.pingleam`.

## Licence

TBD by owner.
