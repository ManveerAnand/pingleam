# Handoff: window pinner (spin-off from Alter)

Written 2026-12-18 from the Alter repo, to be copied into the new project's folder as its first `HANDOFF.md`.
**Nothing in this document has been run.** The Windows API facts below are from Microsoft's documentation and
experience; the "Step 0 spike" exists to prove or kill each one before any UI is built.

Working name: **Pinner** (owner to rename).

## 1. The product in one paragraph

A small Windows tray app. You point at any window already on your screen (Notepad, a PDF reader, Obsidian, a
browser tab, anything) and it becomes a floating "teleprompter": always on top of everything, including a
full-screen meeting or recording app, with adjustable opacity, optionally click-through, and optionally kept out
of what you share or record. You keep using your own apps with their own interface; there is **no AI, no
transcription, no cloud**. Market it as a teleprompter / notes-on-top tool for recording yourself and presenting.

## 2. What the user does (v1)

1. Press a hotkey (or click the tray icon → "Pick a window"); the cursor becomes a picker that outlines the window
   under it; click to choose. Shortcut path: a hotkey that pins whatever window is in front.
2. The window is now pinned: on top of everything, at the opacity last used.
3. Hotkeys / tray: opacity up/down, click-through on/off, unpin this, **unpin all (always works, the escape
   hatch)**.
4. Tray menu lists pinned windows (app icon + title) with per-window opacity and unpin.
5. Quitting the app, or the app crashing, puts every window back exactly as it was.

## 3. The hard part: what Windows lets you do to *another* app's window

Alter only ever changed its **own** windows. This product changes windows owned by **other processes**, and that
changes what is possible. Four capabilities, each with its Win32 call:

| Capability | Call | Works on another process's window? |
|---|---|---|
| Always on top | `SetWindowPos(hwnd, HWND_TOPMOST, 0,0,0,0, SWP_NOMOVE\|SWP_NOSIZE\|SWP_NOACTIVATE)`; undo with `HWND_NOTOPMOST` | Yes. Blocked for windows of an **elevated** (admin) process when Pinner is not elevated (UIPI). Some apps reset their own z-order. |
| Opacity | add `WS_EX_LAYERED` to `GWL_EXSTYLE`, then `SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA)` | Usually yes. Can fail or misdraw on apps that already use layered windows / `UpdateLayeredWindow`, and on some GPU-composited apps (Chromium/Electron like Obsidian, UWP). **Spike must test each target app.** |
| Click-through | add `WS_EX_TRANSPARENT \| WS_EX_LAYERED` | Same as opacity. You can no longer click the window, so the hotkey/tray to turn it off is mandatory. |
| Hide from screen share / recording | `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` (this is what Alter's `setContentProtection` does) | **No.** The docs say the window must belong to the calling process. Expect it to fail on a foreign window (spike confirms and records the error code). |

So "pin + opacity + click-through" on the real window is straightforward. "Hidden from the share" on the real
window is **not**, and needs a different design:

### Hiding from capture: options

- **A. Mirror window (recommended to spike).** Pinner opens its *own* window, excludes it from capture (exactly as
  Alter does), and shows a live picture of the target inside it with a **DWM thumbnail**
  (`DwmRegisterThumbnail(ourHwnd, targetHwnd)` + `DwmUpdateThumbnailProperties` for position, opacity, client-area
  only). GPU-cheap, live, no injection. The real window can sit behind or on another monitor.
  - Unknowns the spike must answer: (1) is a DWM thumbnail inside a `WDA_EXCLUDEFROMCAPTURE` window actually
    excluded from capture; (2) does a thumbnail draw into an Electron window at all (it may not on a
    `transparent: true` / layered window, in which case the host is an opaque window and opacity comes from the
    thumbnail's own `opacity` property); (3) a **minimized** source shows nothing, so Pinner must keep the source
    restored (it can be covered or moved aside).
  - Limit: a mirror is a **picture**. Interaction options, cheapest first: forward the mouse wheel to the source
    with `PostMessage(WM_MOUSEWHEEL)` (works for classic Win32 apps, probably not for Chromium/Electron apps; spike
    per app); a "touch" hotkey that brings the real window forward for editing (tell the user it is visible to the
    share while they do that).
- **B. DLL injection into the target to call `SetWindowDisplayAffinity` from inside it.** Rejected: antivirus flags
  it, it breaks on protected or updated apps, and injecting into other processes to hide them is the territory
  Alter's rules keep out of (section 7).
- **C. Free win to document, no code:** when the user shares **one window or one tab** instead of the whole screen
  (Zoom, Meet, Teams all offer this), nothing floating on top is in the share at all. A pinned real window is
  enough for that case. Put this in onboarding.

v1 = real-window pinning (A is v1.1 only if the spike passes).

## 4. Stack recommendation

**Electron 45 + TypeScript + `koffi` (FFI) for `user32` / `dwmapi` calls**, built with the same toolchain as
Alter (electron-vite, Vite 8, TypeScript 7, React 19, vitest, pnpm, electron-builder via `npx`). Reason: both
people already know this stack, and most of the shell (tray, hotkeys, settings, overlay window, packaging,
smoke-test style) can be copied from Alter. The Win32 work is a few dozen FFI declarations either way.

Trade-off to know: an Electron tray utility is ~150 MB installed. If size matters later, the same Win32 calls port
directly to Rust (Tauri / `windows` crate) or C#. Do not switch before v1 ships.

Get an `HWND` for Pinner's own Electron windows with `win.getNativeWindowHandle()` (a Buffer holding the handle).
Keep all FFI in the main process; renderers get only IPC.

## 5. What to copy from Alter (and what not)

Copy and trim:

| Alter file | Why |
|---|---|
| `src/main/windows.ts` | `createOverlayWindow` (frameless, `alwaysOnTop` at the `'screen-saver'` level so it beats full-screen meeting windows, `skipTaskbar`), `harden()`, the sandboxed `webPreferences`, `applyCaptureVisibility()` → reuse for the picker overlay and the v1.1 mirror window. |
| `src/main/index.ts` | Tray + `globalShortcut` registration and `will-quit` → `unregisterAll` pattern; single-instance launch behaviour. Strip everything about sessions/LLM. |
| `src/main/settings.ts` | `SettingsStore`: write-then-rename save with the Windows EPERM retry. Drop the `safeStorage` key encryption (no keys here). |
| `src/shared/types.ts` | The pattern only: settings / IPC types defined once, shared by main and renderer. |
| `src/preload/` | contextBridge pattern with sender checks. |
| `electron.vite.config.ts` | Build config and the CSP-injection plugin (CSP in HTML breaks `pnpm dev`). |
| `package.json` | Scripts, `pnpm.onlyBuiltDependencies` (`electron`, `esbuild` — add `koffi`), `dist` via `npx electron-builder@26.18.0`. |
| `src/main/smoke.ts` | The approach: launch the real app, take an OS-level screen capture, measure whether a window appears in it. That is exactly the test the mirror mode needs. |
| `src/main/license/` | Only if this is sold: offline per-PC access keys + `pnpm keygen`. |
| Alter `CLAUDE.md` + `HANDOFF.md` structure | Working agreement and handoff protocol (section 8). |

Do not copy: `llm/`, `stt/`, `speech/`, `session/`, `context/`, `project/`, `vocabulary/`, `models/`, `history/`,
the capture window, model downloads, sherpa-onnx / onnxruntime.

Alter gotchas that still apply (from its HANDOFF.md):

- pnpm 10 skips install scripts unless the package is in `onlyBuiltDependencies`.
- `pnpm add` failed with `EBUSY … symlink` on this PC with VS Code open; close editors watching the folder.
- Never rewrite repo files with PowerShell 5.1 `Get-Content`/`Set-Content` (garbles UTF-8); use `git commit -F file`
  for messages with quotes.
- `transparent: true` removes the OS resize border on Windows; draw your own grip.
- `webContents.capturePage()` can hang (`UnknownVizError`); time-box it.
- OS screen-capture tests fail when the display is asleep or the session locked; run them at an active desktop.
- The screenshot is of the display under the pointer; multi-monitor tests must account for it.

## 6. Edge cases the design must handle

- **Restore on exit and after a crash.** Before changing a window, save `{hwnd, pid, exe, className, originalExStyle,
  wasTopmost}` to disk. On quit, restore all. On next launch, restore any saved window that still exists *and*
  still has the same pid and class (HWNDs are reused). Unpinning must restore the original ex-style exactly, not
  just remove the bits Pinner added.
- **Window closes while pinned:** `SetWinEventHook(EVENT_OBJECT_DESTROY)` or a cheap `IsWindow` poll; drop it from
  the list.
- **Picking the right window:** `WindowFromPoint` then `GetAncestor(GA_ROOT)`; skip Pinner's own windows, the
  desktop, the taskbar. UWP apps live under an `ApplicationFrameWindow`; pin that. Outline using
  `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` (GetWindowRect includes the invisible resize border).
- **Elevated targets:** calls fail silently or with access denied; tell the user "this app runs as administrator;
  Pinner can't change it" instead of pretending.
- **DPI / multi-monitor:** Win32 rects are physical pixels; Electron's `screen` API is DIPs. Convert with
  `screen.screenToDipRect` / `dipToScreenRect`.
- **Z-order fights:** other topmost windows (Zoom's floating controls, other pinners) share the topmost band; the
  last one raised wins. Re-assert on `EVENT_SYSTEM_FOREGROUND` only if testing shows it is needed.
- **Click-through + opaque = stuck:** the "unpin all" hotkey and tray item always work, regardless of state.

## 7. Rules carried over from Alter (keep these in the new CLAUDE.md)

- Capture exclusion is a user-visible setting, described as what it is: the OS leaves the window out of screen
  shares and recordings. It is **not** invisibility (cameras, phones, and non-OS capture still see it). Never
  describe the app as undetectable, never disguise or hide the process, and do not build anything meant to defeat
  proctoring or monitoring software. No DLL injection into other apps.
- Marketing: teleprompter / notes on top for recording and presenting. Not "cheat in interviews".
- Read-only toward other apps beyond window style and z-order: never read their content, memory or files.
- Never say a feature works unless it was run; keep "verified" and "built but not verified" separate.
- Do not add UI for features that do not work yet (no mirror-mode switch until the spike passes).

## 8. Plan

**Step 0 — spike (one script, no UI; ~half a day).** A Node/Electron script with `koffi` that, against Notepad,
a PDF reader (SumatraPDF or Acrobat), Obsidian, Edge, and one UWP app (Calculator):

1. pins topmost + 50 % opacity, then unpins and checks the ex-style is back to the original;
2. toggles click-through;
3. tries `SetWindowDisplayAffinity` on the foreign window and records the result;
4. shows a DWM thumbnail of the target in an Electron window with `setContentProtection(true)`, then takes an OS
   screen capture (Alter's `desktopCapturer` approach) and checks the thumbnail is absent; repeat once in a real
   Zoom/Meet/Teams whole-screen share;
5. forwards `WM_MOUSEWHEEL` into each mirrored app and notes which scroll.

Write the results as a table in the new HANDOFF.md. Steps 1–3 decide v1; steps 4–5 decide whether v1.1 exists.

**Step 1 — v1.** Repo scaffold (copied shell from section 5), tray, "pin foreground window" hotkey, pin/unpin,
opacity, click-through, unpin-all, restore-on-exit/crash, settings (default opacity, hotkeys). Unit tests for the
state/restore logic with the FFI layer behind a small interface so tests run without Win32. Smoke test: pin a test
window the app opens itself, check topmost/ex-style via FFI, quit, check restored.

**Step 2 — click-to-pick** overlay with outline.

**Step 3 (only if spike 4 passed) — private mirror mode**, with its own smoke check: OS capture shows the mirror
0 % with hiding on, 100 % with it off (same check Alter's smoke test runs on its overlay).

**Later, not now:** auto-scroll teleprompter text, macOS (different APIs entirely: no cross-app window control
without Accessibility permission, and no foreign-window capture exclusion), installer signing, start with Windows.

## 9. New-repo housekeeping

- New folder, new git repo; do not branch off Alter. Copy files from section 5, not the history.
- First commit: this file as `HANDOFF.md`, a `CLAUDE.md` with section 7 plus Alter's working agreement (two people,
  one plan, update HANDOFF.md and commit at the end of every step), and the scaffold.
- Handoff protocol, same as Alter: `pnpm typecheck && pnpm test` before every commit, `pnpm smoke` when windows or
  pinning change; update HANDOFF.md (verified / not verified / next / gotchas); commit with a plain message.
