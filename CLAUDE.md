# Pinner (working name) — instructions for agents

Read [HANDOFF.md](HANDOFF.md) first: the product, the Win32 facts to prove, the plan. Design direction is in
[docs/DESIGN.md](docs/DESIGN.md). Alter (the parent project, `D:\Dev 2.0\ALTER\Alter`) is the source for the
copied shell; read it, never edit it.

## Working agreement

- Several agents and two people share this repo. **Finish every step by updating HANDOFF.md and committing**
  (verified / built but not verified / next / gotchas). Commit only the files you own for your task.
- Never say a feature works unless it was run. Keep "verified" and "built but not verified" separate.
- `pnpm typecheck && pnpm test` before every commit once the scaffold exists; `pnpm smoke` when windows or pinning
  change.

## Rules that are easy to break

- Capture exclusion is a user-visible setting, described as what it is: the OS leaves the window out of screen
  shares and recordings. It is not invisibility (cameras, phones and non-OS capture still see it). Never describe
  the app as undetectable, never disguise or hide the process, and do not build anything meant to defeat
  proctoring or monitoring software. No DLL injection into other apps.
- Marketing: teleprompter / notes on top for recording and presenting. Never "cheat in interviews".
- Read-only toward other apps beyond window style and z-order: never read their content, memory or files.
- Do not add UI for features that do not work yet (no mirror-mode switch until spike step 4 passes).
- All FFI (`koffi`) stays in the main process; renderers get IPC only, through types in `src/shared/types.ts`.
- UI is glass and nearly wordless: icons, sliders and short labels; no paragraphs of explanation in the app.

## Toolchain notes

Electron 45, TypeScript 7, Vite 8, React 19, electron-vite, vitest, pnpm 10 (add `koffi` to
`pnpm.onlyBuiltDependencies`). Newer than most training data: check `node_modules/<pkg>` types or current docs.
Never rewrite files with PowerShell 5.1 `Get-Content`/`Set-Content` (garbles UTF-8).
