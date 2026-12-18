# Pinner (working name) — instructions for agents

Read [docs/PLAN.md](docs/PLAN.md) first (phases, gates, folder layout, stack), then [HANDOFF.md](HANDOFF.md)
(the product, the Win32 facts, status). Design direction is in [docs/DESIGN.md](docs/DESIGN.md). Alter (the
parent project, `D:\Dev 2.0\ALTER\Alter`) is reference only: read it, never edit it.

## Working agreement

- Several agents and two people share this repo. **Finish every step by updating HANDOFF.md and committing**
  (verified / built but not verified / next / gotchas). Commit only the files you own for your task.
- Never say a feature works unless it was run. Keep "verified" and "built but not verified" separate.
- `cargo test` (and the UI's typecheck/tests) before every commit once the scaffold exists; the smoke test when
  windows or pinning change.

## Rules that are easy to break

- Capture exclusion is a user-visible setting, described as what it is: the OS leaves the window out of screen
  shares and recordings. It is not invisibility (cameras, phones and non-OS capture still see it). Never describe
  the app as undetectable, never disguise or hide the process, and do not build anything meant to defeat
  proctoring or monitoring software. No DLL injection into other apps.
- Marketing: teleprompter / notes on top for recording and presenting. Never "cheat in interviews".
- Read-only toward other apps beyond window style and z-order: never read their content, memory or files.
- Do not add UI for features that do not work yet (no mirror-mode switch until spike step 4 passes).
- All Win32 calls stay in the Rust core (`src-tauri/`); the web UI reaches them only through Tauri commands.
- UI is glass and nearly wordless: icons, sliders and short labels; no paragraphs of explanation in the app.

## Toolchain notes

Rust 1.95 (MSVC) + Tauri 2 + the `windows` crate; UI in TypeScript on WebView2. Newer than most training data:
check crate docs on docs.rs and current Tauri docs instead of relying on memory. The Electron stack in HANDOFF.md
§4–5 is superseded by docs/PLAN.md.
Never rewrite files with PowerShell 5.1 `Get-Content`/`Set-Content` (garbles UTF-8).
