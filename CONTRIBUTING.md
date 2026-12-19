# Contributing to PinGleam

Bug reports, ideas and pull requests are welcome. For a larger change, open an issue first so we can agree on the shape of it.

## Ground rules

These come from [CLAUDE.md](CLAUDE.md) and apply to every change.

- **Respect other apps.** Limit changes to window styles, stacking order and Off-record placement. Do not extract app content, process memory or files, or inject code. Local window identity metadata and Windows' live thumbnail display support pinning and Off-record.
- **Describe Off-record precisely:** "Windows leaves this out of screen shares and recordings. Cameras and phones still see it." Do not build features that evade monitoring or disguise the process.
- **Marketing:** notes on top for recording and presenting. Follow the wording rules in CLAUDE.md.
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

For app changes, from `src-tauri/`:

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node --check ../ui/app.js
node --check ../ui/picker/picker.js
```

CI runs the same commands on Windows.

For documentation and media changes, check relative links, image sizes and decoding, external destinations, and `git diff --check`. Rust tests are not needed when app code is unchanged. All contributions follow the [Code of Conduct](CODE_OF_CONDUCT.md).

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

`node ui/tests/panels.cjs` runs headless checks of the board and flyout, `node ui/tests/a11y.cjs` runs axe-core and keyboard/High Contrast checks, and `node ui/tests/update-card.cjs` checks the update card and refreshes its screenshots in `ui/shots/update-card/`. They need Playwright and Chromium (plus `axe-core` for the accessibility suites). The landing page in `site/` has no build; see [site/README.md](site/README.md) to preview it.

## Releasing

Cut a release from a clean `main` branch using `release.ps1` at the repository root (Windows PowerShell 5.1 compatible):

```powershell
.\release.ps1 0.1.1 "Short summary of what changed." -DryRun
.\release.ps1 0.1.1 "Short summary of what changed."
```

The script checks that `main` is clean and the tag does not exist locally or on `origin`, validates the Store MSIX version mapping (`(major+1).minor.patch.0` via `packaging/msix/version.ps1`), updates `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, and `CHANGELOG.md` as UTF-8 without BOM, runs `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked`, commits `Release vX.Y.Z`, tags `vX.Y.Z`, and pushes `main` and the tag atomically to `origin`. It prints a summary and asks `y/N` before making any change (`-Yes` skips the prompt; `-DryRun` changes nothing). Pushing the tag triggers `.github/workflows/release.yml` to build, sign, verify, and draft the GitHub Release and `latest.json`.

The script requires a version newer than the app's current version. It does not bootstrap the existing 0.1.0 version or publish a draft. Review the built installer, signed manifest, release notes and final checksum before publishing through the owner's release process.

## Commits and pull requests

- Keep one change per commit, with a short plain subject line in the imperative ("Fix flyout height with zero pins").
- Commit only files that belong to your change.
- If you change behavior, update [HANDOFF.md](HANDOFF.md) under the right heading, with what you verified, what is built but not verified, what is next, and any gotchas.
- Never rewrite files with PowerShell 5.1 `Get-Content` and `Set-Content`; they garble UTF-8.
- Don't commit secrets. The updater signing key stays out of the repository.

## Reporting a security problem

Don't open a public issue. See [SECURITY.md](SECURITY.md).
