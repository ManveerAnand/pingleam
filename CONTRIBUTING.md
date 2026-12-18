# Contributing to PinGleam

Bug reports, ideas and pull requests are welcome. For a larger change, open an issue first so we can agree on the shape of it.

## Ground rules

These come from [CLAUDE.md](CLAUDE.md) and apply to every change.

- **Read-only toward other apps** beyond window style and z-order. Never read their content, memory or files. No DLL injection.
- **Off-record is a setting, not invisibility.** Describe it as "Windows leaves this out of screen shares and recordings. Cameras and phones still see it." Don't build anything meant to defeat proctoring or monitoring software, and don't hide or disguise the process.
- **Marketing:** notes on top for recording and presenting. Not "cheating".
- **All Win32 calls live in the Rust core** (`src-tauri/`). The UI reaches them only through Tauri commands.
- **No UI for features that don't work yet.** The app is glass and nearly wordless: icons, sliders, short labels.
- **Say what you ran.** Don't write that something works unless you ran it. Keep "verified" and "built but not verified" separate in your PR description.

## Build

You need Windows 11 and Rust 1.95 (MSVC toolchain). From `src-tauri/`:

```powershell
cargo run --locked
```

The UI in `ui/` is plain HTML, CSS and JavaScript with no build step.

## Test

Before every commit, from `src-tauri/`:

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node --check ../ui/app.js
node --check ../ui/picker/picker.js
```

CI runs the same commands on Windows.

### Smoke tests

Run these when you change windows, pinning, the picker or restore. They are marked `#[ignore]` and need a Windows desktop.

```powershell
# Hidden-desktop tests. Safe to run while you work: they use a private desktop,
# never send input, and skip if PinGleam or its hotkeys are already running.
cargo test --locked --test smoke -- --ignored --nocapture
```

The hidden-desktop tests launch the real app on a private Win32 desktop and check tray startup, crash recovery, and hotkey dispatch. They print `SKIPPED <test>: <reason>` when a running PinGleam or a taken hotkey makes them unsafe. Close the tray app and rerun.

The visible-desktop test needs real input and focus. Run it only on an idle, unlocked desktop with PinGleam closed:

```powershell
$env:WINDOW_PIN_VISIBLE_SMOKE = '1'
try {
    cargo test --locked --test smoke visible_desktop_interactive -- --ignored --exact --nocapture
} finally {
    Remove-Item Env:WINDOW_PIN_VISIBLE_SMOKE
}
```

The Off-record capture test opens visible fixtures and samples the desktop. Same conditions apply:

```powershell
cargo test --locked --bin pingleam core::mirror::tests::mirror_capture -- --ignored --exact --nocapture
```

Off-record changes also need a check with a remote viewer in a real meeting app. A desktop capture alone doesn't show what a meeting client sends.

### UI checks

`node ui/tests/panels.cjs` runs headless checks of the board and flyout. It needs Playwright and Chromium. The landing page in `site/` has no build; see [site/README.md](site/README.md) to preview it.

## Commits and pull requests

- Keep one change per commit, with a short plain subject line in the imperative ("Fix flyout height with zero pins").
- Commit only files that belong to your change.
- If you change behavior, update [HANDOFF.md](HANDOFF.md) under the right heading, with what you verified, what is built but not verified, what is next, and any gotchas.
- Never rewrite files with PowerShell 5.1 `Get-Content` and `Set-Content`; they garble UTF-8.
- Don't commit secrets. The updater signing key stays out of the repository.

## Reporting a security problem

Don't open a public issue. See [SECURITY.md](SECURITY.md).
