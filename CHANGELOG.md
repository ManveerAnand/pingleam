# Changelog

All notable changes to PinGleam are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Choose global shortcuts during setup or change them in **Settings > Shortcuts**. Changes apply immediately. Reset one shortcut or all eight. **Unpin all** always needs a binding.
- **Peek** (`Ctrl+Alt+Shift+Space`, hold): temporarily fades every pinned window and Off-record mirror to ~10% opacity and click-through while held, then restores each pin's exact previous opacity and click-through state on release.
- **Remember per app:** bookmark toggle on each pinned card saves `{ exe, opacity, clickThrough, offRecord }` to `settings.json` and auto-pins the app's main windows at startup and when opened (out-of-context `SetWinEventHook`, no DLL injection); closed remembered apps appear as compact dimmed rows so they can be forgotten in one click.

## [0.1.0] - date set when the lead tags the release

First release. Windows 11, per-user installer, about 4 MB.

### Added

- Pin a window on top with a click-to-pick overlay (`Ctrl+Alt+Shift+W`) that outlines the window under the pointer on any monitor, or pin the window in front (`Ctrl+Alt+Shift+P`).
- Per-window opacity from 15% to 100%, by slider or `Ctrl+Alt+Shift+Up` and `Down`.
- Click-through per window (`Ctrl+Alt+Shift+T`).
- Off-record per window: PinGleam shows a live copy of the window in its own window, which Windows leaves out of screen shares and recordings, and parks the real window off-screen. Cameras and phones still see it. **Touch** brings the real window back for editing. The copy can be dragged, and it follows opacity and click-through.
- **Unpin all** (`Ctrl+Alt+Shift+Backspace`), which works even when a window is click-through.
- Crash-safe restore: original window styles are saved before any change, and unpin, quit or the next launch after a crash puts each window back exactly as it was.
- Tray flyout and glass board with Windows acrylic, in dark and light themes. Right-click the tray icon for **Pick a window**, **Unpin all** and **Start with Windows** (off by default).
- A quiet **Support PinGleam** link in the tray menu and board footer, for people who want to pay what they like. Nothing is gated and nothing nags.
- Update check on launch against GitHub Releases. **Update and restart** appears only for a newer version with a valid signature, and pins are restored first.
- Per-user NSIS installer (`PinGleam_0.1.0_x64-setup.exe`). It isn't code-signed, so Windows may show a SmartScreen warning.

### Known limits

- Windows of apps that run as administrator can't be changed.
- Games in exclusive full-screen can't be drawn over. Borderless windowed mode works.
- An Off-record copy is a picture: typing needs Touch, and mouse-wheel scrolling reaches some apps and not others.
- Edge-resizing of an Off-record copy isn't supported yet.

[Unreleased]: https://github.com/ManveerAnand/pingleam/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ManveerAnand/pingleam/releases/tag/v0.1.0
