<p align="center">
  <img src="site/assets/icon-128.png" alt="PinGleam icon" width="84" height="84">
</p>

<h1 align="center">PinGleam</h1>

<p align="center">Notes on top while you record or present.</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-orange"></a>
  <img alt="Windows 11 x64" src="https://img.shields.io/badge/Windows-11%20x64-8b5fbf">
  <a href="https://apps.microsoft.com/detail/9PF1BBPR810R"><img alt="Microsoft Store: available" src="https://img.shields.io/badge/Microsoft%20Store-Get%20PinGleam-8b5fbf"></a>
  <a href="https://buymeacoffee.com/manveeranand"><img alt="Support PinGleam" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-support-FFDD00?logo=buymeacoffee&logoColor=000"></a>
</p>

<p align="center">
  <a href="https://pingleam.manveer.live/">Official Website</a> ·
  <a href="#install">Install</a> ·
  <a href="#hotkeys">Hotkeys</a> ·
  <a href="#faq">FAQ</a>
</p>

<div align="center">
  <h3>Get PinGleam from Microsoft Store</h3>
  <p>Free for Windows 11 x64. Signed by Microsoft, with updates through the Store.</p>
  <p><br>
    <a href="https://apps.microsoft.com/detail/9PF1BBPR810R">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="media/microsoft-store-dark.svg">
        <source media="(prefers-color-scheme: light)" srcset="media/microsoft-store-light.svg">
        <img src="media/microsoft-store-dark.svg" alt="Get it from Microsoft Store" width="200">
      </picture>
    </a>
  <br><br></p>
</div>

[![Watch the 60-second PinGleam trailer](media/trailer-poster.png)](https://pingleam.manveer.live/#trailer)

PinGleam is a free, open-source Windows 11 always-on-top tray app built with Rust and Tauri. Pick any window you already use—such as Notepad, Obsidian, Notion, a PDF reader, or speaker notes—and keep it floating above OBS, PowerPoint, Google Slides, Zoom, Microsoft Teams, or Google Meet with adjustable opacity, click-through, Peek, and per-app Remember rules. **Off-record** uses a live copy that Windows leaves out of screen shares and recordings. Cameras and phones still see it.

No account, telemetry, AI or transcription. Visit [pingleam.manveer.live](https://pingleam.manveer.live/) to [watch the trailer](https://pingleam.manveer.live/#trailer) and try the interactive demo, or see the real Windows recordings below.

## Practical guides

- [Make a window transparent and click-through on Windows 11](https://pingleam.manveer.live/transparent-window-windows-11)
- [Use your notes app as a floating teleprompter](https://pingleam.manveer.live/notes-teleprompter-windows-11)
- [Compare Windows window pinning tools](https://pingleam.manveer.live/compare-window-pinning-tools)

## What it does

### Pick and pin

Press `Ctrl+Alt+Shift+W`, then click a window. The picker outlines the window under the pointer on any monitor. **Pin front** (`Ctrl+Alt+Shift+P`) pins the window already in front.

<img src="media/pick-real.gif" alt="The real Windows picker outlines a notes window and pins it on click" width="800">

### Opacity and click-through

Use a pinned card's slider to fade its window from 100% to 15%. Turn on **click-through** to send clicks to the app behind your notes; turn it off to edit or scroll. Both have shortcuts.

<img src="media/opacity-click-through.gif" alt="Fade real notes over a presentation, then advance slides through them" width="800">

### Off-record

Windows leaves the Off-record copy out of screen shares and recordings. PinGleam uses Windows' capture-exclusion setting on its own live copy and parks the source off-screen. The copy supports opacity, click-through, dragging and edge resizing. It follows the source's minimize and restore state.

<img src="media/off-record.gif" alt="Paired real recordings: notes on the presenter's screen and the Windows recording without the notes" width="800">

- You can type, click, select and scroll in the copy. Some menus, tabs and pop-ups (for example in Windows 11 Notepad) don't respond; use **Touch** (the pencil on the card) for those. **Shares and recordings can see the source while you Touch.** Turn Off-record on again afterward.
- Chromium-based apps (Chrome, Edge, VS Code, ChatGPT, Claude) only update the copy as you type after a restart. The first time you turn on Off-record for one, PinGleam asks "Live typing restarts ChatGPT"; after that it restarts the app automatically. **Not now** keeps Off-record on with a copy that doesn't update as you type, plus a **Make live** button for later. Apps PinGleam already opened live need no restart.
- Capture behavior depends on your setup. Test with your recording or meeting app before presenting. The comparison above uses Windows desktop capture; the trailer also includes a local browser screen-share receiver. No remote meeting call was tested. [How the footage was made](media/README.md).
- Cameras, phones and capture outside Windows' exclusion mechanism still see the window. Sharing one window or tab usually avoids including other windows in the first place.

### Peek and Remember

Hold `Ctrl+Alt+Shift+Space` or the board's **Peek** button to fade all pins to about 10% and let clicks through. Release it to restore each pin's opacity and click-through state.

<img src="media/peek.gif" alt="Hold Peek to see and click the presentation behind the notes, then release to restore them" width="800">

Click a card's **bookmark** to remember an app's opacity, click-through and Off-record settings. PinGleam pins eligible main windows when the app opens, including those already open at startup. Closed remembered apps appear as dimmed rows; click their bookmark to forget them.

### Shortcuts, tray and restore

Choose shortcuts during onboarding or open the **keyboard icon** on the board or tray flyout to edit them. Left-click the tray icon for compact controls; right-click for **Pick a window**, **Unpin all** and **Start with Windows** (off by default).

**Unpin all** works even with click-through on. PinGleam saves original window styles before changing them, restores windows on unpin and quit, and retries recovery on its next launch after a crash. Recovery checks window identity before restoring a saved window.

## Install

Windows 11 x64 and WebView2 (included with Windows 11) are required.

1. **Microsoft Store (recommended):** [get PinGleam](https://apps.microsoft.com/detail/9PF1BBPR810R). The package is signed by Microsoft and updates through the Store.
2. **GitHub Releases:** Or [download the installer from GitHub](https://github.com/ManveerAnand/pingleam/releases/latest), `PinGleam_0.1.1_x64-setup.exe`. It installs for your user without administrator rights. The GitHub installer is not code-signed, so Windows may show a SmartScreen warning. Check the source and release before deciding to run it.
3. **winget (pending):** `winget install ManveerAnand.PinGleam` will be available after [microsoft/winget-pkgs#511494](https://github.com/microsoft/winget-pkgs/pull/511494) merges and the package reaches the winget index. The PR was still open on 2026-12-19.

The GitHub build checks for updates at startup and about every 12 hours when enabled. It offers **Update and restart** for a newer signed update and restores pins before installing. Store builds leave updates to Microsoft Store.

## Hotkeys

Defaults use `Ctrl + Alt + Shift` plus:

| Key | Action |
|---|---|
| `W` | Pick a window |
| `P` | Pin front |
| `U` | Unpin the active pin, or the most recently pinned window |
| `Up` / `Down` | Opacity up / down |
| `T` | Toggle click-through |
| `Space` (hold) | Peek behind all pins |
| `Backspace` | Unpin all |

In **Settings > Shortcuts**, select a shortcut and press a combination with Ctrl, Alt or Win. Esc cancels; Backspace or Delete clears a binding. **Unpin all** must always keep a binding. Off-record and Touch are per-card buttons.

## FAQ

**Can I change the shortcuts?** Yes, during onboarding or with the keyboard icon on the board or tray flyout. Changes apply immediately; reset one binding or all eight.

**Can it pin administrator apps or exclusive full-screen games?** Administrator apps are outside the normal permission boundary. Exclusive full-screen games bypass normal desktop composition; use borderless windowed mode, whose behavior can still vary by app.

**Does Off-record work everywhere?** It relies on Windows capture exclusion. Check your particular recording or share with a viewer. Touch brings the real window back into captures while you edit.

**What if it crashes?** Reopen PinGleam to recover saved window styles and Off-record placement for surviving windows. **Unpin all** and quit also restore pins.

**Mac or Linux?** Windows 11 only; the app uses Windows window APIs.

## Privacy

PinGleam does not extract text, read app files or process memory, or inject code. Off-record uses Windows' live thumbnail display. Window titles and app paths are used locally to identify pins and remembered apps. GitHub builds use the network for update checks and, when requested, downloads; Store builds use the Store for updates. There is no telemetry or account. See the [privacy policy](https://pingleam.manveer.live/privacy).

GitHub-build settings and recovery data stay in `%APPDATA%\dev.windowtools.pingleam`; Store builds use their package's `LocalState` folder.

## Build and contribute

Windows 11 and Rust 1.95 (MSVC) are required. The UI is plain HTML, CSS and JavaScript with no build step.

```powershell
cd src-tauri
cargo run --locked
```

To build the installer from the repository root: `npx --yes @tauri-apps/cli@2.12.6 build --ci -- --locked`.

See [CONTRIBUTING.md](CONTRIBUTING.md) for development and checks, [CHANGELOG.md](CHANGELOG.md) for changes, and our [Code of Conduct](CODE_OF_CONDUCT.md). Use the [issue templates](.github/ISSUE_TEMPLATE) for bugs and ideas. Report vulnerabilities privately through [SECURITY.md](SECURITY.md).

## Support and license

[Buy me a coffee](https://buymeacoffee.com/manveeranand) supports development. Bug reports and sharing the app help too.

[MIT licensed](LICENSE). Free to use, change and share; keep the copyright notice.
