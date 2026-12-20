# Changelog

All notable changes to PinGleam are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.1] - 2026-12-21

### Added

- Off-record copies take typing, clicks, selection and scrolling. Some menus, tabs and pop-ups still need **Touch**.
- Chromium-based apps (ChatGPT, Claude, Chrome, Edge, VS Code): turning on Off-record restarts the app so the copy updates as you type. PinGleam asks once per app ("Live typing restarts ChatGPT"); **Make live** covers a "Not now".
- Remembered apps can be opened from their row, live for Chromium apps.
- Local diagnostics log in `%LOCALAPPDATA%\dev.windowtools.pingleam\logs`.

### Fixed

- Unpin works after an app hides itself to the tray, and PinGleam never shows a window the app hid.
- Closing an app with its own X while Off-record no longer leaves an empty copy behind.
- Minimize, maximize and close work again after Off-record is turned off.
- Hardened against crashes inside Windows callbacks.

## [0.1.0] - 2026-12-19

First release for Windows 11 x64.

### Added

- Click-to-pick overlay (`Ctrl+Alt+Shift+W`) and **Pin front** (`Ctrl+Alt+Shift+P`).
- Per-window opacity from 15% to 100%, by slider or `Ctrl+Alt+Shift+Up` / `Down`, and click-through (`Ctrl+Alt+Shift+T`).
- **Off-record:** a live copy that Windows leaves out of screen shares and recordings, with the source parked off-screen. Cameras and phones still see it. **Touch** brings the source back for editing, including in captures. The copy supports dragging, resizing and supported mouse-wheel forwarding.
- **Peek** (`Ctrl+Alt+Shift+Space`, hold): temporarily fades pins and Off-record copies to about 10% and lets clicks through; releasing restores their previous settings.
- **Remember per app:** bookmark an app's opacity, click-through and Off-record settings to pin its eligible main windows at startup and when opened. Closed apps appear as dimmed rows that can be forgotten.
- Shortcut editor in onboarding and **Settings > Shortcuts**, with immediate changes and individual or full reset. **Unpin all** always keeps a binding.
- Keyboard icon on the board and tray flyout to open the shortcut editor.
- **Unpin all** (`Ctrl+Alt+Shift+Backspace`) and crash-safe recovery of original window styles and Off-record placement on the next launch.
- Acrylic board and tray flyout with light and dark themes; tray menu includes **Start with Windows** (off by default) and optional support links.
- GitHub update checks at startup and about every 12 hours when enabled. **Update and restart** accepts only signed updates and restores pins before installing. Store builds use Microsoft Store updates.
- Per-user NSIS installer (`PinGleam_0.1.0_x64-setup.exe`) and [Microsoft Store release](https://apps.microsoft.com/detail/9PF1BBPR810R) (live 2026-12-19). The Store package is signed by Microsoft. The GitHub installer is not code-signed; SmartScreen may warn.

### Fixed

- Off-record resizing, maximize/unmaximize, and minimize/restore keep the live copy and source placement in sync.
- Pin failures no longer incorrectly claim an app runs as administrator when elevation is not confirmed; transient failures retry.
- Removed pins no longer leave stale cards or slider state; pruning a still-existing window restores its styles before dropping it and retains recovery data if restoration fails.
- Board and tray controls are raised above pinned windows without taking keyboard focus.

### Known limits

- Administrator apps are outside the normal permission boundary. Exclusive full-screen games bypass normal desktop composition.
- Off-record is a live picture: editing needs **Touch**, and wheel forwarding varies by app. Capture exclusion must be checked with the intended recording or sharing setup.
- Windows 11 x64 only.

[Unreleased]: https://github.com/ManveerAnand/pingleam/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/ManveerAnand/pingleam/releases/tag/v0.1.1
[0.1.0]: https://github.com/ManveerAnand/pingleam/releases/tag/v0.1.0
