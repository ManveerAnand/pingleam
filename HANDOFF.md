# Handoff: PinGleam development log

## SEO & AI-discovery pass (website + GitHub) - 2026-12-27

Branch `main`. Addressed on-page, technical, and structured-data SEO gaps across the landing site and GitHub repository.

**Changed:**
- `site/index.html`: improved `<title>`, `<meta name="description">`, added `robots`/`author`/`application-name`, fixed Open Graph property ordering (`og:image:*` before `og:video*`), added `WebSite` JSON-LD with `name` + `alternateName` (`"Pin Gleam"`, `"PinGleam App"`), upgraded `SoftwareApplication` JSON-LD (`codeRepository`, array `sameAs` linking GitHub + Microsoft Store, `softwareVersion: "0.1.1"`, `keywords`, `screenshot`, `softwareRequirements`), fixed `VideoObject` `uploadDate` to ISO-8601 UTC (`2026-12-19T00:00:00Z`) + `embedUrl`, updated canonical internal links from `privacy.html` to `/privacy`, added 4 visible + JSON-LD synced FAQs covering what PinGleam is, Peek & Remember, PowerToys/OnTopReplica comparison, and the GitHub repo, and sharpened hero aside copy while keeping zero banned words and respecting `DESIGN-v3.md`.
- `site/privacy.html`: added `robots`, Open Graph, and Twitter Card metadata.
- `site/_headers`: added `https://pingleam.pages.dev/*` `X-Robots-Tag: noindex` to stop the production `pages.dev` host from competing with `pingleam.manveer.live`, plus `/llms.txt` cache rule.
- `site/sitemap.xml`: bumped `lastmod` to `2026-12-27`.
- `site/llms.txt`: created concise, factual AI-crawler summary with canonical website, GitHub, Microsoft Store, and release links.
- `README.md` & live GitHub repo metadata (`gh repo edit`): put `PinGleam` at the front of the GitHub About description, updated installer filename to `PinGleam_0.1.1_x64-setup.exe`, and strengthened the intro paragraph and official website anchor text.

**Verified:** Node validation passed for all 4 JSON-LD blocks, 15/15 HTML↔JSON-LD FAQ parity, CSP inline script SHA-256 hash across all 3 HTML pages, zero banned words, Open Graph property ordering, canonical links, and `_headers`. Live Cloudflare Pages production deploy and live HTTP header/body checks run in the same session.

**Not verified / next:** Playwright (`site/check.cjs`) was not re-run because `%TEMP%\pw` was not present; off-page indexing/authority tasks remain for the owner (Google Search Console + Bing Webmaster Tools verification & sitemap submission, publishing YouTube trailer + dev.to/launch posts + AlternativeTo/download directories, and getting external backlinks).

## Off-record automatic live restart consent - 2026-12-20

Branch `feat/offrecord-auto-live`, based on `main` `7cf3460` (including the owner's verified
Electron exit handling fix and labelled Restart live control). This section supersedes the older
Off-record restart instructions below.

**Changed.** Turning Off-record on for a `Chrome_WidgetWin_*` source uses PinGleam's live-launch
attribution and per-executable consent. Sources already launched live just turn Off-record on.
Other Chromium sources show a compact glass **Restarts <app> / Restart / Cancel** row the first
time; Restart saves the normalized executable path in `settings.json` `liveApps` before starting
the existing close/end/relaunch/re-pin flow. Future toggles for that executable start it immediately.
Cancel leaves the current Off-record mirror on, without saving consent, and exposes Restart live.
Clicking that manual pill also saves consent. Confirmation state comes from the backend and is
shared by the board and flyout. Non-Chromium sources and remembered **Open live** launches retain
their existing behavior. Consent compares full paths case-insensitively with slash normalization;
a changed installation path can require consent again.

The same serialized restart pipeline still releases/restores the old source before closing,
waits for actual process exit, adds the live flag, discovers the stable replacement window, and
restores opacity, click-through and Off-record. Existing app-owned normal-launch recovery,
creation-time guards, lifecycle logs and auto-pin suppression are retained. Added consent-needed,
saved, reused and declined log events. The busy card's Unpin button and Delete now use the existing
backend cancellation/recovery route instead of disabling Unpin. The pill has a real text span so
updating its label preserves its SVG icon.

**Verified:** all seven UI suites from `%TEMP%\pingleam-autolive-ui`, using
`NODE_PATH=%TEMP%\pw\node_modules`; the new suite covers confirm, cancel, saved-consent reuse,
already-live/non-Chromium behavior and Unpin while restarting in board/flyout and dark/light.
The consent controls also pass axe, forced-colors and 150% text checks. Screenshots were generated
in that disposable test root and inspected at board and flyout widths. Default and Store clippy
with `--all-targets -- -D warnings` passed. `cargo fmt --check`, JavaScript syntax checks and
`git diff --check` passed. `cargo test --locked` passed **108 tests, 0 failures, 10 ignored**
(103 bin + 4 smoke helpers + 1 updater); `cargo test --locked --features store` passed
**102 tests, 0 failures, 10 ignored** (97 bin + 4 smoke helpers + 1 updater).

The opt-in `tray_instance_restart_and_recovery_on_private_desktop` passed with the built
`restart_fixture.exe`. It additionally checks first-use consent, persisted-consent restart
decisions and the already-live decision against the real fixture and live tracker, alongside
normal app-owned reopening, close-to-tray, whole-instance termination, independent-instance
survival, live-flag delivery and re-pin at 73% with click-through and Off-record. This tests
production components, not the full Tauri command/watcher UI. The explicit ignored app-smoke
run returned successfully but **all six hidden-desktop entries skipped** because PID 48704
was running; the visible entry also skipped without opt-in. Those skips are not app-smoke
verification.

**Release built, not launched:** `D:\cargo-target\pingleam-autolive\release\pingleam.exe`,
14,537,216 bytes; SHA-256 `76F584F71135E0A29B0F0422FE38371CD591A7E79F714EEAAE13A0A0444077FB`.

**Built but not verified live:** the new automatic flow has not been exercised on the owner's
real ChatGPT Desktop. Running PinGleam PID 48704 and Claude Desktop are untouched; no owner windows,
shortcuts, app data or browser profiles were controlled. The normal app-smoke guard remains in
place, so a running PinGleam must not be bypassed for a full Tauri smoke. The private fixture uses
only its own app instance and a never-shown desktop. No push, merge, installation or deployment.

Current public documentation is in [README.md](README.md); the [launch audit](docs/LAUNCH-AUDIT.md) records publication checks and remaining owner tasks. Older sections below preserve the design and verification history; dated preview references link to the current website.

[PinGleam is live on Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R), verified 2026-12-19. See [Microsoft Store launch](#microsoft-store-launch) for badge changes, release-body text, screenshots and validation. winget PR #511494 remains open.

Written 2026-12-18 from the Alter repo, to be copied into the new project's folder as its first `HANDOFF.md`.
**Phase 0a and Phase 1 complete (G1 and G4 passed).** See [Spike results](#spike-results) and [Phase 1 core app](#phase-1-core-app).
[docs/PLAN.md](docs/PLAN.md) supersedes the original Electron stack, phases and package commands below.

Product name: **PinGleam** (owner decision 2026-12-18). See [Phase 2 desktop](#phase-2-desktop)
for the current executable, window behavior and verification. Earlier sections record the original plans and checks.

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

## Spike results

**Verified 2026-12-18 · G1 passed on 4/4 installed targets.** Windows 11 build 26300, Rust 1.95 MSVC,
`windows` 0.62.2. The [standalone probe](docs/archive/spike/README.md) ran against separate disposable windows.
Notepad used a 300-line text file, Edge a local page with the same text, Obsidian a temporary vault
and note, and Calculator its UWP `ApplicationFrameWindow`. Neither SumatraPDF nor Acrobat was found
in the installed-app lists, PATH or standard install locations. Neither PDF reader was tested.

| Target | Ex-style in hex, original → pinned → restored | Topmost before/pin/after · alpha read | Click-through on → off (hex) · center hits before/on/off | Foreign WDA · GetLastError | Opaque host off / on | Layered host off / on | Wheel at source · child probe |
|---|---|---|---|---|---|---|---|
| Notepad | 00000110 → 00080118 → 00000110 | 0/1/0 · 128 | 00080138 → 00080118 · yes/no/yes | false · 5 | 98.5777% / 0% | 98.5777% / 0% | No 0% · Edit scrolled 6.4624% |
| Calculator | 00200100 → 00280108 → 00200100 | 0/1/0 · 128 | 00280128 → 00280108 · yes/no/yes | false · 5 | 99.8693% / 0% | 99.8693% / 0% | No 0% · CoreWindow 0% |
| Edge | 00200100 → 00280108 → 00200100 | 0/1/0 · 128 | 00280128 → 00280108 · yes/no/yes | false · 5 | 98.6626% / 0% | 98.6626% / 0% | No 0% · no child found at center |
| Obsidian | 00000100 → 00080108 → 00000100 | 0/1/0 · 128 | 00080128 → 00080108 · yes/no/yes | false · 5 | 98.2227% / 0% | 98.2227% / 0% | No 0% · renderer scrolled 11.7454% on separate run |

- Pinning used `HWND_TOPMOST` and `LWA_ALPHA` at 128/255. Readback measured alpha, not visual fidelity.
  `WindowFromPoint` followed by `GetAncestor(GA_ROOT)` checked hit delivery without injecting clicks.
  All four original ex-styles matched again after the mirror probes. Foreign
  `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` returned access denied in every case.
- Desktop `BitBlt(SRCCOPY | CAPTUREBLT)` sampled a 540 × 360 rectangle. **Off** is the percentage of
  pixels differing from the empty gray host with the DWM thumbnail shown. **On** is the percentage
  differing from the white window behind the protected host. A change means any RGB channel differs
  by more than 16. Both hosts showed nonuniform thumbnails in the controls, read affinity 17 when
  protected and yielded the backdrop in capture. Reverting to off reproduced the first control
  with 0% change in the tabulated runs. The layered host used `WS_EX_LAYERED` and constant alpha 255.
- `PostMessageW(WM_MOUSEWHEEL)` sent −360 then +360. Wheel percentages compare the opaque mirror
  before and 850 ms after scrolling down. Idle drift and return deltas were 0% on the reported probes.
  Top-level posts succeeded with no visible scroll. Calculator had no scrolling document. Obsidian's
  `Chrome_RenderWidgetHostHWND` accepted the message when found, but it was not consistently available
  at the center. The table uses the settled note for mirror measurements. Earlier loading frames varied.
- The probe restored the target styles before testing mirrors. All disposable windows were closed.
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` passed in `spike/`
  (2 pixel-comparison tests, 0 failures).

**Built but not verified.** Zoom/Meet/Teams whole-screen share — **not run, needs owner**.
The [manual check](docs/archive/spike/README.md#manual-share-check) offers longer frame holds. No live call,
Windows.Graphics.Capture, elevated target, minimized source or per-pixel layered host was tested.

**Next.** Phase 1 is a separate Rust/Tauri task. No application scaffold or product smoke test yet.
Keep mirror UI deferred until the owner verifies real sharing and the app has its own capture test.

**Gotchas.** Excluding the mirror leaves the real source visible wherever it is on the shared desktop.
BitBlt results alone cannot establish what a meeting client transmits. Treat child wheel forwarding
as app-specific. The probe's cleanup guard covers normal errors and unwinding, not forced termination.

## Phase 5 Off-record core · 2026-12-18

**Built, desktop behavior unverified.** `src-tauri/src/mirror.rs` implements option A. The source stays restored
outside the full virtual desktop. Before moving it, the board saves physical bounds, normal workspace bounds and
show state in the existing restore journal. Off, unpin, quit and startup recovery retry failed placement repairs.
Each Off-record pin gets a borderless layered host with its own message pump, DWM thumbnail opacity, click-through, mapped
child wheel posts and resize tracking. Touch returns the real source for editing and suspends click-through.
**The real window is visible to the share while editing.** The board attempts to resume on loss of focus.

**Alter reference.** The owner reports Meet omitted Alter's own window. Its `src/main/windows.ts` and
`src/main/index.ts` set content protection at creation before first show and on a setting change. PinGleam calls
`SetWindowDisplayAffinity(host, WDA_EXCLUDEFROMCAPTURE)` on each enable, checks readback before and after
showing, and destroys the host on disable. It requests topmost at creation and again with `HWND_TOPMOST`
when showing or resizing, following Alter's `alwaysOnTop` and Electron `screen-saver` intent. Full-screen
ordering still needs testing. Alter's `harden()` handles browser navigation. This native host has no browser.

**Verified.** In `src-tauri/`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and
`cargo test --locked --bin pingleam` passed (20 passed, one ignored). Six new unit tests cover physical layouts,
DPI scaling, signed wheel mapping, old and mixed journals, failed writes, startup rollback and recovery retries.
No app launch, capture, desktop fixture or input during the owner's recording.

**Lead wiring after the UI lands.** `core.rs` already includes the module. Add `off_record: bool` to
`shell::Row` and `off_record: pin.off_record(),` to its initializer (`offRecord` on the wire). Add these commands
in `shell.rs`, register `shell::set_off_record, shell::touch_source,` in the handler in `main.rs`, and remove the
temporary `#[allow(dead_code)]` on `Board::touch_source`. In the existing prune loop use
`Err(e) => { refresh(&app); warn(&app, &e) }` to clear a stopped host's indicator. No new hotkey.

```rust
#[tauri::command]
pub fn set_off_record(app: AppHandle, hwnd: Hwnd, on: bool) -> Result<()> {
    change(&app, |b| b.set_off_record(hwnd, on))
}
#[tauri::command]
pub fn touch_source(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    change(&app, |b| b.touch_source(hwnd))
}
```

Place **Off-record** below each pinned row's opacity slider. Tooltip exactly “Windows leaves this out of screen
shares and recordings. Cameras and phones still see it.” Warn before Touch that the shared screen shows the
window while editing. Keep the switch off while editing until `pins-changed` confirms resumption.

**Next and gotchas.** After recording, on an idle desktop, run
`cargo test --locked --bin pingleam mirror_capture -- --ignored --nocapture` from `src-tauri/`. This opens visible
fixtures and samples a small desktop region via BitBlt, including a separate unprotected thumbnail control for
live off-screen repaints. Parking is provisional. Neither parking nor alpha 1/255 could be measured this session.
Test real apps, mixed DPI, maximized restore, wheel, click-through, crash recovery and a remote viewer in
Meet/Zoom/Teams before release. An app or display change can put the source back on screen before the next
350 ms board check. If a host stops, the board retains the placement for Unpin and warns that the source may
be visible. Separate windows, direct sharing of the source and non-OS capture are outside this control.

## Phase 1 core app

**Status 2026-12-18 · Gate G4 passed.** Rust + Tauri 2 app in `src-tauri/` with a zero-build static
placeholder page in `ui/`. Product name lives in one place (`src-tauri/tauri.conf.json` -> `"productName": "Pinner"`),
read via `shell::app_name()` (`app.config().product_name`). No mirror/capture-hiding UI or code path yet (Phase 5).

### Architecture & files

- `src-tauri/src/core.rs` + `src-tauri/src/core/tests.rs`: `Board<W, J>` state/restore machine behind `Windows`
  and `Journal` traits; `Settings` defaults (`defaultOpacity: 80`, `minOpacity: 15`, `maxOpacity: 100`, `step: 5`,
  hotkeys `Ctrl+Alt+Shift+P/U/ArrowUp/ArrowDown/T/Backspace`).
- `src-tauri/src/win.rs`: Win32 `Desktop` implementation (`GetForegroundWindow`, `SetWindowLongW`,
  `SetLayeredWindowAttributes`, `SetWindowPos`, `GetLayeredWindowAttributes`, elevation check via
  `OpenProcessToken`/`TokenElevation`, skips own windows, desktop, taskbar, popup menus, minimized/child windows).
- `src-tauri/src/store.rs`: atomic `settings.json` and `restore.json` writes (write `.tmp`, `sync_all`, rename with
  Windows `ERROR_ACCESS_DENIED`/`ERROR_SHARING_VIOLATION`/`ERROR_LOCK_VIOLATION` retry).
- `src-tauri/src/icon.rs`: extracts target window/app icon as a 32×32 RGBA PNG (for tray submenus and UI data URLs).
- `src-tauri/src/shell.rs` + `src-tauri/src/main.rs`: single-instance guard, tray icon + dynamic menu listing
  pinned windows (per-window opacity +/-, click-through toggle, unpin, plus Pin foreground, Unpin all, Quit),
  global hotkeys (reserving `unpin_all` first), startup crash recovery before applying settings, background 350 ms
  closed-window prune and last-targetable-foreground tracker, restore-all on `ExitRequested` / `Exit`.
- `ui/`: bare placeholder (`index.html`, `app.js`, `app.css`) with no JS build step.

### Tauri commands & events (Phase 2 UI contract)

The frameless `main` window loads `index.html`. The frameless `flyout` loads
`index.html?view=flyout`. Mark draggable areas with `data-tauri-drag-region`. Use
`window.__TAURI__.window.getCurrentWindow().hide()` to dismiss main. The flyout hides on blur
and Escape. The picker lives separately in `ui/picker/`. Only its WebViews call the internal
`finish_picker` command with a local click point or null for cancel. Main and flyout use the table below.

Commands (`window.__TAURI__.core.invoke` / `@tauri-apps/api/core`):

| Command | Arguments | Returns | Notes |
|---|---|---|---|
| `list_pinned` | none | `Row[]` | `{ hwnd: number, title: string, exe: string, icon: string ("data:image/png;base64,..."), opacity: number, clickThrough: boolean }` |
| `set_opacity` | `{ hwnd: number, opacity: number }` | `void` | Clamped to `settings.minOpacity..=settings.maxOpacity` |
| `toggle_click_through` | `{ hwnd: number }` | `void` | Toggles `WS_EX_TRANSPARENT` on the pinned window |
| `unpin` | `{ hwnd: number }` | `void` | Restores exact original ex-style, topmost, and layered attributes |
| `unpin_all` | none | `void` | Always works regardless of click-through state |
| `pin_foreground` | none | `void` | Pins foreground window, or last targetable window if focus is on tray/own window |
| `product_name` | none | `string` | Reads `productName` from `tauri.conf.json` |
| `start_picker` | none | `void` | Dismisses flyout and opens the click-to-pin overlay |
| `get_hotkeys` | none | `{ pin, unpin, opacityUp, opacityDown, clickThrough, unpinAll, picker }` | Each value is a display string such as `Ctrl+Alt+Shift+P`. Picker defaults to `Ctrl+Alt+Shift+W`. |
| `hide_flyout` | none | `void` | Hides the flyout |
| `open_main` | none | `void` | Hides the flyout and brings the board to the front |

Events (`window.__TAURI__.event.listen` / `@tauri-apps/api/event`):

- `pins-changed`: payload `Row[]` — emitted after any pin/unpin/opacity/click-through/prune update.
- `pin-error`: payload `string` — emitted when a pin/unpin/style operation fails (e.g., elevated target).

### Build, test, and run commands (from `src-tauri/`)

```powershell
# Run the desktop app in dev/debug mode
cargo run --locked

# Format, lint, and unit tests (no Win32 required for core state tests)
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked

# Interactive smoke test (run on an unlocked desktop with no normal tray instance open)
cargo test --locked --test smoke -- --ignored --nocapture
```

### Verified (2026-12-18)

- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed (0 warnings).
- `cargo test --locked` — passed: 9/9 unit tests in 0.01 s (`pin_persists_before_apply_and_unpin_restores_exact_state`,
  `crash_restore_restores_matching_windows_and_clears_journal`, `hwnd_reuse_with_different_pid_or_class_is_skipped`,
  `restore_originally_layered_window_preserves_alpha_and_topmost`,
  `unpin_all_from_click_through_state_restores_all_and_handles_partial_error`, `opacity_step_clamps_to_min_and_max`,
  `closed_window_pruned_and_failures_roll_back`, `settings_validation_rejects_bad_ranges`,
  `settings_and_journal_roundtrip_atomically`).
- Interactive smoke test (`cargo test --locked --test smoke -- --ignored --nocapture`) — passed in 2.03 s:
  - Fixture window pinned by `Ctrl+Alt+Shift+P` (`0x00040100 -> 0x000c0108`, alpha 204, `restore.json` written)
    and unpinned by `Ctrl+Alt+Shift+U` (restored `0x00040100`, journal cleared).
  - Opacity down/up (`Ctrl+Alt+Shift+ArrowDown` / `ArrowUp`: alpha `191`/`204`) and click-through toggle
    (`Ctrl+Alt+Shift+T`: `0x000c0128`).
  - Simulated crash (`child.kill()` without cleanup) left `0x000c0128` + journal entry; relaunch immediately
    restored `0x00040100` and cleared `restore.json`.
  - `Ctrl+Alt+Shift+Backspace` (unpin-all) and clean exit from click-through state both restored `0x00040100`.
- Real Notepad hotkey test (`TEST_NOTEPAD_HWND` against a fresh Windows 11 Notepad window) — passed in 0.96 s:
  pinned `0x00000110 -> 0x00080118` (alpha 204) by `Ctrl+Alt+Shift+P` and restored `0x00000110` by `Ctrl+Alt+Shift+U`.

### Built but not verified

- Live manual interaction with the tray menu UI, placeholder WebView2 window buttons, and single-instance second-launch
  focus handoff (implemented and compiled; not manually clicked in a live desktop session).
- Live elevated (admin) target window rejection dialog (elevation check and access-denied mapping are implemented;
  only unit-tested via mock apply failure, not run against an actual elevated process).
- Live app-icon extraction rendering across multiple apps (implemented in `icon.rs`; not visually inspected).
- Zoom/Meet/Teams whole-screen share check from Phase 0 still needs owner.

### Next

- Phase 2 (after G2 owner approval): port the glass prototype from `design/` into `ui/` wired to the commands/events
  above, and add the click-to-pick overlay (`WindowFromPoint` + `GetAncestor(GA_ROOT)` + `DWMWA_EXTENDED_FRAME_BOUNDS`).
- Keep mirror/capture-hiding deferred to Phase 5 until owner share verification passes.

### Gotchas

- `tests/smoke.rs` requires an unlocked desktop and no already-running `pingleam.exe` tray instance (single-instance
  causes the test child to exit immediately).
- In `SendInput` tests on Windows, arrow keys (`VK_UP`/`VK_DOWN`) must set `KEYEVENTF_EXTENDEDKEY` + scan codes, and
  background test runners need an input tap (`VK_MENU`) before `SetForegroundWindow` can claim focus.
- `app.package_info().name` returns the lowercase Cargo package name (`pingleam`). Use
  `shell::app_name(app)` for the display name (`PinGleam`).

### 07 Orchid Prism · 2026-12-18

The app and site use the artwork in `brand/final/`. Run `node export.mjs` there to regenerate the Windows
assets, favicon and [native-size preview](brand/final/preview.png). The script lists the required packages.
At startup, the app chooses a monochrome tray icon for the Windows taskbar theme and small-icon size.
Restart the app after changing the theme or display scale.

`cargo build` and `cargo test --locked` passed (9 unit tests, 1 interactive test ignored). The app launched
with `cargo run --locked` and quit cleanly using the isolated test profile.

**Owner check pending.** The tray icon is built but visually unverified in Windows. Open the hidden-icons
flyout and check that the pane and circle look distinct, with white ink on dark or dark ink on light.
The auto-hidden taskbar required foreground mouse control, so the live screenshot was skipped.

## Phase 2 desktop

**2026-12-18.** The executable is `pingleam.exe`, with product name **PinGleam** and identifier
`dev.windowtools.pingleam`. The [UI contract](#tauri-commands--events-phase-2-ui-contract) is implemented.
The board opens when the new settings file is first created. Left-click opens the compact tray flyout,
sized at open for one to three cards. Longer lists scroll. Right-click keeps the native menu, including
**Pick a window**. The picker also opens with **Ctrl+Alt+Shift+W**.

- Both glass windows load after Rust registers the session. Keep `create: false` in their Tauri configs.
  Otherwise WebView2 can invoke commands from the first page while building the second, before setup.
  The flyout starts unfocused and gets focus when shown. The existing foreground poll backs up page blur.
- At launch the app drains `%APPDATA%\dev.windowtools.pinning\restore.json` through the original identity
  checks. Success leaves an empty journal. Failed entries stay retryable. The new profile has its own
  settings and journal under `%APPDATA%\dev.windowtools.pingleam`. Smoke uses an isolated legacy subfolder.
- Each monitor gets a temporary, topmost transparent WebView. When `WindowFromPoint` hits a picker,
  Rust walks the windows behind it in z-order, ignoring hidden, cloaked and transparent windows.
  Desktop, taskbar and the app's own panels stop selection. Each overlay draws the DWM frame
  relative to its own physical origin and scale, with the chip on the pointer's monitor.
  Escape, Cancel and right-click dismiss every overlay. Clicking resolves the target again.

**Verified 2026-12-18.** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`
and `cargo test --locked` passed. The 12 unit tests include mixed-scale frame math with a negative
monitor origin, shell and own-window filtering, UWP frame selection and older shortcut settings.
`node --check` passed on both app and picker scripts. There is no UI package test runner.

The interactive smoke test passed with capture (6.41 s) and without (5.32 s). Ctrl+Alt+Shift+W
opened the picker. Escape and right-click cancelled, then a real simulated left-click pinned the fixture
at alpha 204. Unpin restored ex-style `0x00040100`. The flyout hid on blur and on Escape after reopening.
The flyout's WebView2 controller handles Escape locally because the page missed it on some reopens.
DWM reported backdrop type 3 (acrylic) and corner preference 2 (round) on the flyout.
Hotkey pin, opacity, click-through, kill/relaunch, simulated legacy recovery, unpin-all and clean exit
all passed. Both journal paths cleared after restoration.

**Visual checks.** The app's WebView2 captures show the [picker](ui/picker/shots/picker.png)
and [flyout](ui/picker/shots/flyout.png) with the disposable smoke fixture at 150% scale.
These are isolated WebView surfaces. The desktop and native compositor backdrop are outside the images.
Set `$env:WINDOW_PIN_SHOTS = '1'` before the interactive smoke command to refresh both images.
The test briefly moves the pointer to its own fixture, checks ownership before clicking, and restores
the original position if the pointer has stayed there.

**Built but not verified.** The smoke test opens the flyout through its Rust handler. Physical tray
button clicks, placement against the actual tray icon, dragging, live mixed-DPI monitors, elevated
targets and live UWP picker interaction still need hands-on checks. The picker uses rectangular hit
testing behind its overlay, so an irregularly shaped window may be selected through a transparent hole.
The board and first-run flow were not manually exercised in this Rust pass.

**Next.** G5 is the owner's day of use. Keep mirror mode deferred to Phase 5 and the real share test.

### G5 owner feedback · single glass pane · 2026-12-18

The board, flyout and first run now fill the native window. This supersedes the fixed board height,
three-card flyout limit and bundled UI fonts above. The Win32 host asks DWM for
[Desktop Acrylic](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/ne-dwmapi-dwm_systembackdrop_type)
and matches the explicit app theme. Windows draws the corners, border and shadow. CSS adds one top
highlight, grain and a 54% plum or 60% lilac tint. A failed request, disabled Windows transparency or
reduced transparency leaves an opaque Orchid surface. The app checks again on focus and theme changes.

- Removed the conic rim, inset, glow, diagonal sheen, nested cards and ornamental button gradients.
  Hairlines separate rows. A dot marks click-through. The 4px slider has a 14px frosted thumb.
- Segoe UI Variable replaces the three web fonts throughout the app, including the picker. The icon
  and sentence-case count replace the wordmark. The quiet picker and Unpin all put shortcuts in
  hover and keyboard tooltips. One fixed tooltip layer clears the scroll clip and shifts at edges.
- The page reports its intrinsic content height to `fit_panel`. Rust sizes in physical pixels at the
  destination DPI, caps at 70% of monitor work height and preserves the board top. Low placement can
  start scrolling earlier. Flyout resizing uses the tray anchor. Only the pin list scrolls at the cap.
- Off-record started as a mock-only switch. The [wiring pass](#off-record-controls-and-debug-fixtures)
  below supersedes that flag and the original row sizes. See the earlier
  [board preview](ui/shots/g5-fix/off-record-preview-dark.png) and
  [flyout preview](ui/shots/g5-fix/off-record-preview-light.png).

**Verified.** In `src-tauri/`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked` (21 unit and 4 smoke helper tests passed, 5 tests ignored including the updater)
and `cargo build --locked` passed. The new unit tests cover fractional scale, work-area caps and the
space below the board top. Node syntax checks passed. Run `node ui/tests/panels.cjs` with Playwright
and Chromium available for headless checks of sizing, scrolling, shrinking, tooltip hit testing and
Off-record controls. Before wiring, the mock measured the following sizes in CSS pixels in both themes.

| View | Empty | One pin | Three pins |
|---|---:|---:|---:|
| Board | 380 × 140 | 380 × 226 | 380 × 382 |
| Flyout | 320 × 130 | 320 × 176 | 320 × 316 |

[All captures](ui/shots/g5-fix/) are **headless Chromium simulations**. They render the actual page
and dev mock over a synthetic notes and presentation image. The enclosing iframe simulates native
rounding, shadow, 18px blur and dark or light acrylic backing. Comparisons use the same rows and
background with the earlier UI from `57c87c3` on the left. See the [empty board](ui/shots/g5-fix/compare-main-0-light.png),
[one pin](ui/shots/g5-fix/compare-main-1-dark.png), [three pins](ui/shots/g5-fix/compare-main-3-light.png)
and [flyout](ui/shots/g5-fix/compare-flyout-3-dark.png). Additional checks covered all three first-run
steps, 18-row overflow, the opaque fallback, and [theme](ui/shots/g5-fix/tooltip-dark.png) and
[hide](ui/shots/g5-fix/tooltip-light.png) tooltip placement.

For the mock contrast check, compare foreground colors with sampled rendered pixels behind the
hidden text and icons. Across the board and flyout over both bright and dim images the sampled
minimum was 6.66∶1 for text and 3.41∶1 for control icons. The light picker glyph uses darker
apricot `#A04808` because the slider's `#E0731F` failed the icon threshold against dim backgrounds.

**Built but unverified on desktop.** No live app, installer, desktop capture or hotkey run during
the owner's recording. After recording, with the normal tray instance closed, check real DWM blur,
fallback with Windows transparency disabled, light and dark wallpaper edges, native focus and
tooltips, mixed-DPI movement, top anchoring, tray placement and the interactive smoke test.

### Off-record controls and debug fixtures

**2026-12-18.** Completed the Phase 5 shell wiring and optional debug hooks described in this file.
The board and flyout each expose a per-pin switch below opacity. `set_off_record({ hwnd, on })`
requests a change. The switch follows `Row.offRecord` from the initial list and `pins-changed`.
A stopped host triggers a refresh before the warning. An older startup response cannot override
a newer event. The pencil calls `touch_source({ hwnd })` only on active rows.

**The real window shows in shares while editing.** The Touch tooltip and accessible description
warn about this. The switch stays off until a host resumes. The click-through dot represents the
saved preference. Touch temporarily suspends it on the real source even across opacity hotkeys.
The mirror receives click-through and opacity together. No new shortcut was registered.

**Verified without opening the app.** Formatting, strict Clippy on all debug targets and the release
binary target, and `cargo test --locked` passed (27 unit tests, 4 smoke helper tests, 5 ignored).
Coverage includes row serialization, host effect routing and failure, Touch with opacity changes,
foreground validation, signed cursor coordinates and single-use picker actions.
`node ui/tests/panels.cjs` passed in headless Chromium for both themes and views. It checked delayed
confirmation, duplicate requests, startup races, Touch and resumption, failed restart, independent
click-through, scrolling and tooltips. Headless sizes for zero, one and three pins were 380 × 140,
260 and 484 high on the board and 320 × 130, 210 and 418 high in the flyout.

**Debug only.** Under `#[cfg(debug_assertions)]` with `WINDOW_PIN_TEST_DIR` set, a null foreground
can fall back to a live decimal HWND in `foreground`. Failed cursor reads fall back to signed `x,y`
in `cursor` or (0, 0). The picker consumes `picker-action` once for `cancel` or `click` and hit-tests
the latter at the current point. The existing hidden tests do not yet write these three files.

**Built but unverified on Windows.** No app runs, desktop input, live capture or ignored tests during
recording. After recording, close the regular tray instance and run these from `src-tauri/` on an idle,
unlocked desktop. Check the output for safety skips. The last two tests use visible fixtures.

```powershell
cargo test --locked --test smoke tray_startup_and_restore -- --ignored --exact --nocapture
cargo test --locked --test smoke hidden_desktop_recovery_and_hotkeys -- --ignored --exact --nocapture
$env:WINDOW_PIN_VISIBLE_SMOKE = '1'
try {
    cargo test --locked --test smoke visible_desktop_interactive -- --ignored --exact --nocapture
} finally {
    Remove-Item Env:WINDOW_PIN_VISIBLE_SMOKE
}
cargo test --locked --bin pingleam core::mirror::tests::mirror_capture -- --ignored --exact --nocapture
```

Separately verify the real switch, Touch focus and resumption, click-through, opacity and source
restoration from both panels. Verify the shared result with a remote viewer before relying on it.

### Moving an Off-record mirror · 2026-12-18

The whole interactive mirror now hit-tests as a caption for Windows dragging. Click-through keeps
the layered window transparent to input. The host records its physical bounds during moves and
uses the suggested rectangle on [DPI changes](https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged).
Source resizes use the new anchor and display scale. Touch, Off-record off, Unpin and Quit all
read the final bounds when retiring the host. An untouched maximized source keeps its original
state. Moving it instead restores a normal window at the mirror's current position and size.

The board writes changed placements on its 350 ms tick and wakes on drag completion. A crash
recovers the last **saved** rectangle, so a move still in progress or awaiting disk I/O can lose
its last few pixels. Failed writes retry. The journal format is unchanged, including support for
older entries without placement. Screen and [workspace coordinates](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-windowplacement)
are stored separately to account for taskbars and tool windows.

**Verified without starting PinGleam.** The debug build, `cargo fmt --check`,
`cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (34 unit tests and
4 smoke helpers passed, 5 ignored), and headless `node ui/tests/panels.cjs` passed. Tests cover
caption versus transparent hit tests, signed coordinates, fractional scaling, concurrent source
resize and monitor change, live restore before a save, old journals, failed restores and disk retries.

**Built but unverified on the desktop.** Leave the running release alone. Once the owner has closed
it and the desktop is idle, run the following from `src-tauri/`. The fixture now moves its private
host, checks both hit tests and checks restoration after a source resize.

```powershell
cargo test --locked --bin pingleam core::mirror::tests::mirror_capture -- --ignored --exact --nocapture
```

Then drag a disposable mirrored window by its center, try Windows Snap and move it between monitors
at different scales. Check wheel routing, click-through, opacity and capture exclusion. Repeat the
move before Touch, switching off, unpinning, quitting and recovering after a test crash. Check both
position and size each time. Edge resizing of the parked source was deferred because an app can
reject live size changes or move itself back on screen.

## Phase 3 brand and listing

**2026-12-18.** Rebuilt the brand brief, SEO head snippet, static landing page (`site/`) and root `README.md` on the
approved Orchid Glass look (`ui/tokens.css`, Orchid Prism icon in `brand/final/`, zero blue) with **PinGleam**,
`https://pingleam.manveer.live`, and `https://github.com/ManveerAnand/pingleam` baked in directly.

- `brand/brand-brief.md`: replaced the blue colour table with the real Orchid palette from `ui/tokens.css` (and
  `ui/picker/picker.css`) with computed WCAG 2.2 contrast ratios, updated typography (`Syne`, `Plus Jakarta Sans`,
  `JetBrains Mono`), and recorded the approved Orchid Prism icon standard.
- `brand/seo/head.html` & `brand/seo.md`: filled all `{ORIGIN}` placeholders with `https://pingleam.manveer.live`,
  updated OG/Twitter image alt text from blue ribbon to Orchid glass controls, and added free `SoftwareApplication`
  offer JSON-LD (`price: 0`, Windows 11/10).
- The original `site/` dropped the placeholder build step. [Landing page v2](#phase-3-landing-page-v2) replaces
  its screenshots and layout. The first release used `ui/tokens.css`, local
  fonts (`site/fonts/`), Orchid Prism favicons (`favicon.svg`, `favicon.ico`, `apple-touch-icon.png`, `icon.svg`),
  real app screenshots (`site/assets/` from `ui/shots/` and `ui/picker/shots/`), all 7 real hotkeys, `SoftwareApplication`
  + `FAQPage` JSON-LD, `robots.txt`, `sitemap.xml`, and a 1200×630 Orchid OG card (`site/og.png`).
- `README.md`: short GitHub-SEO-ready root README with Orchid Prism icon, dark/light theme-aware app screenshot,
  feature summary, all 7 hotkeys, install channels (at that date: Releases live link; Store & winget pending; Store is now live, see Store launch below), build
  steps (Rust 1.95 + `src-tauri/`), privacy commitments, and `TBD by owner` licence placeholder.

### Verified (2026-12-18)

- **WCAG contrast math:** computed exact contrast ratios for every dark and light Orchid token in `brand/brand-brief.md`
  (dark primary `17.86:1`, light primary `16.40:1`, ink-on-accent `7.03:1–13.47:1`, worst-case glass over white/black
  `8.44:1` / `8.96:1`).
- **Playwright + axe-core** against a local HTTP server serving `site/` across 4 viewports/themes (`1440×900` dark/light,
  `390×844` dark/light): `0` console/page errors, `0` failed requests, `0` broken images, `0` bad `#anchor` links,
  `0` horizontal overflow (`1440/1440`, `390/390`), theme toggle verified, and **`0` axe-core violations** (37 passes in
  each of the 4 runs).
- **Lighthouse** against the local server (Chrome headless):
  - Desktop: **Performance 100 · Accessibility 100 · Best Practices 100 · SEO 100**.
  - Mobile: **Performance 97 · Accessibility 100 · Best Practices 100 · SEO 100** (FCP 1.2 s, LCP 2.5 s).
- **Visual checks:** inspected `site/og.png` (1200×630) and the original desktop and mobile layouts.
  The current [Playwright captures](site/README.md#playwright-captures) supersede the first screenshots.
- **Local asset & schema validation:** both JSON-LD blocks parse cleanly; all `README.md` image paths exist; zero
  remaining `{ORIGIN}`/`{NAME}`/`{DOMAIN}` placeholders or prohibited marketing terms across owned files.

### Built but not verified

- **External URLs not yet live:** `https://pingleam.manveer.live/` returned `ENOTFOUND` (DNS/hosting not deployed yet),
  and `https://github.com/ManveerAnand/pingleam` + `/releases/latest` returned HTTP `404` (repository is still private
  until Phase 4 ship). Re-check live links, OG unfurls (Facebook/X/Discord card validators), and Google Rich Results
  after deployment and making the repo/releases public.
- **Screen-reader live pass** (NVDA/Narrator) and **live Cloudflare Pages / static host headers** (`Cache-Control`,
  HTTPS redirect, HSTS) are not verified here.

### Next

- Deploy `site/` (excluding `output/` and `shots/` if desired) to `https://pingleam.manveer.live` once DNS is ready.
- Set the final open-source or proprietary licence in `README.md` (currently `TBD by owner`), and update Store / winget
  availability notes once Phase 4 channels go live (Store completed 2026-12-19; winget PR #511494 is pending).

## Phase 3 landing page v2

**2026-12-18.** The [static site](site/README.md) now opens on an interactive eclipse presentation.
The notes window uses the app's 15–100% opacity range. With click-through enabled, the same point on the
notes activates the slide underneath. Pin replays the picker outline. The single P key is scoped to the
focused browser demo. The hotkey reference lists all seven actual app shortcuts with Ctrl, Alt and Shift.

- Replaced the icon cards, stacked sample titles, fixture screenshot and captions with one slide deck and
  matching speaker lines. The first screen has a plain headline, one sentence and the Windows 11 download.
- Removed the badge, gradient lettering, promotional section headings and purple blobs. The illustration
  is a local SVG landscape with CSS eclipse phases. Hotkeys and four visible FAQ entries replace the accordion.
- `site/controls.css` reuses the pane, card and slider from `ui/app.css` and the frame from `ui/picker/picker.css`.
  The control markup follows `ui/app.js` with a demo key and a visible click-through label. The tokens, fonts,
  icons, social card, robots file and sitemap are unchanged. The FAQ and both JSON-LD blocks reflect the new
  copy, including recovery on relaunch and GitHub update traffic. The page requires Windows 11 for the app.

**Verified locally.** Playwright in headless Chrome at 1440×900 and 390×844, both themes at 1× and 2×,
passed mouse and emulated touch drags, blocked and forwarded clicks, keyboard controls, picker feedback,
reduced motion, theme persistence and anchor checks. No failed requests or console or page errors.
axe-core 4.14.1 found zero violations before interaction and with click-through on in each configuration.
Both JSON-LD blocks parsed and the FAQ matched visible text. Across 133 sampled widths from 320 to 1920 px
all three slides kept clear of the controls without horizontal overflow or notes resizing.
Four viewport captures and [five interaction frames](site/README.md#playwright-captures) are lossless WebP
under 380 KB each. The browser scripts total under 4 KB uncompressed.

Mobile Lighthouse 13.9.0 scored **100 performance, 100 accessibility, 100 best practices, 100 SEO** on
localhost (FCP 1.05 s, LCP 1.36 s, CLS 0). `cargo test --locked` passed all 12 unit tests. Node syntax
checks passed for the site, app and picker. No native pinning or window code changed.

**Not verified / next.** No deployment, DNS change, live release check or physical device or screen reader
test in this pass. Check public download access and social previews when published. The separate
`brand/seo/head.html` template still lists an untested OS version. Use only Windows 11 if syncing it back.
The retained `og.png` is the original social preview, separate from the interactive page.

## Phase 4 Windows distribution

**2026-12-18.** PinGleam 0.1.0 uses the Cargo version, publisher Manveer Anand, the Orchid Prism ICO and
[per-user NSIS](https://v2.tauri.app/reference/config/#nsisconfig). The installer requests user privileges.
`src-tauri/build.rs` stages app, picker and font files under ignored `gen/ui`, excluding screenshots and the mock.
The native right-click menu reads [Start with Windows](https://v2.tauri.app/plugin/autostart/) from Windows.
Startup is off on a new install. No web permission was added.

Release builds quietly check [latest.json](https://github.com/ManveerAnand/pingleam/releases/latest/download/latest.json)
at launch. Only a newer download with a valid [Tauri signature](https://v2.tauri.app/plugin/updater/) and signed
version enables **Update and restart**. The installer waits in memory until selected or the app exits.
Selection restores pins first and stops if restoration fails. The Windows updater launches passive NSIS
and exits directly, bypassing the normal exit event. Debug and smoke builds skip the network check.
Before publication, clarify the README and site privacy copy to mention this GitHub request. Pinning stays local.

### Verified locally

- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` passed
  in `src-tauri/` (12 unit tests). Both UI scripts passed `node --check`. Actionlint 1.7.12 passed both workflows.
- From the repo root, `npx --yes @tauri-apps/cli@2.12.6 build --ci -- --locked -j 5` built NSIS and its
  detached signature with the two signing variables set locally. Also tested the release workflow's split
  build and bundle commands. The final `src-tauri/target/release/bundle/nsis/PinGleam_0.1.0_x64-setup.exe`
  is **3,884,801 bytes (3.70 MiB)**. Windows reports `NotSigned` for Authenticode, as planned.
  `cargo test --locked --test updater -- --ignored` generated `latest.json` beside it, loaded it in the
  actual updater plugin with a mock older app, verified the installed public key and signed version, and
  rejected an in-memory byte change. The manifest embeds the entire adjacent `.exe.sig` value.
- Checked for existing installs, running tray, shortcuts and startup entry before each silent test.
  Ran these PowerShell commands from the repo root, including on the final build, without launching the app.

  ```powershell
  $setup = (Resolve-Path 'src-tauri\target\release\bundle\nsis\PinGleam_0.1.0_x64-setup.exe').Path
  $dir = Join-Path $env:LOCALAPPDATA 'PinGleam'
  $install = Start-Process -FilePath $setup -ArgumentList '/S','/NS' -WindowStyle Hidden -Wait -PassThru
  $uninstall = Start-Process -FilePath "$dir\uninstall.exe" -ArgumentList '/S' -WindowStyle Hidden -Wait -PassThru
  ```

  Both exited 0. The HKCU uninstall entry showed PinGleam, Manveer Anand and 0.1.0. The installed
  `pingleam.exe` matched the release binary after accounting for Tauri's `UNK` to `NSS` bundle marker.
  No startup entry, launch or shortcuts appeared. The directory and uninstall entry disappeared.
  Removed the test's retained install-path preference under `HKCU\Software\Manveer Anand\PinGleam`
  after confirming it was new and contained only the test path. Left app data untouched.
- `cargo test --locked --test smoke tray_startup_and_restore -- --ignored --nocapture` passed. The real
  tray recovered a hidden fixture from `0x00080028` to `0x00000000`, emptied the isolated journal and quit.
  `winget validate --manifest brand/seo/winget.yaml --disable-interactivity` passed locally.

### Built but not verified

- The full interactive smoke run timed out waiting for fixture focus with Windows LogonUI running.
  On an unlocked desktop with the regular tray closed, rerun from `src-tauri/` with
  `cargo test --locked --test smoke -- --ignored --nocapture`. The hidden recovery check does not cover
  hotkeys, picker or flyout. Also check the tray toggle across sign-out and back, then turn it off.
- Hosted Actions, public downloads, live update and restart, WinGet submission and Store packaging
  remain pending. No push, release, tag, repository secret or visibility change was made.
- Windows Defender blocked the 0.6.1 NSIS helper archive used by Tauri CLI 2.13.1. No exclusion was added.
  Keep CLI 2.12.6 pinned for now. It uses the existing 0.5.3 helper. Verified both that DLL and NSIS 3.13
  against the [CLI's expected hashes](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.12.6/crates/tauri-bundler/src/bundle/windows/nsis/mod.rs)
  and staged them in `src-tauri/target/.tauri/NSIS` after a download timeout. A fresh runner downloads them.

### Owner release steps

1. Back up the encrypted key and password separately in secure storage. The originals are in the owner-only
   `%USERPROFILE%\.pingleam\` directory. Only `updater.key.pub` belongs in the app configuration.
   Losing the signing key breaks in-place updates for existing installations. In a private PowerShell
   session authenticated to GitHub as a repo admin, set the two Actions secrets via stdin.

   ```powershell
   $repo = 'ManveerAnand/pingleam'
   $keys = Join-Path $env:USERPROFILE '.pingleam'
   [IO.File]::ReadAllText("$keys\updater.key").Trim() | gh secret set TAURI_SIGNING_PRIVATE_KEY --repo $repo
   [IO.File]::ReadAllText("$keys\updater.key.password").Trim() | gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --repo $repo
   gh secret list --repo $repo
   ```

2. Allow Actions and the release job's `contents: write` permission. Restrict `v*` tag creation to trusted
   maintainers. **The repository or its release assets must be public** for unauthenticated updates.
   GitHub drafts and private releases are inaccessible to the app. If keeping the source private, point
   the config, release upload, manifest test and listing links at a separate public release repo before
   building and provide a token scoped to that repo. Never embed credentials in PinGleam.
3. Once the lead has pushed the approved commit and CI passes, tag that commit with
   `git tag -a v0.1.0 -m "PinGleam 0.1.0"` and `git push origin v0.1.0`. Future tags must match
   `src-tauri/Cargo.toml` and its lockfile. Review the draft's EXE and `latest.json`, then publish as
   the latest stable release. Test both links signed out. For the next version, verify an earlier install
   offers the update, restores pins and restarts at the new version.
4. Replace the local hash in [the WinGet draft](packaging/winget/) with `Get-FileHash -Algorithm SHA256`
   of the **published** EXE. Rebuilds change its hash. Confirm the licence field, validate again, then
   submit as `manifests/m/ManveerAnand/PinGleam/0.1.0/ManveerAnand.PinGleam.yaml` to microsoft/winget-pkgs.
   GitHub and WinGet are free and unsigned and may show SmartScreen. Follow the
   [Store checklist](brand/seo/microsoft-store.md) for a separate free, Microsoft-signed MSIX.

## Hidden-desktop smoke tests

**2026-12-18.** Updated `src-tauri/tests/smoke.rs` so `cargo test --locked --test smoke -- --ignored` is safe to run
while the owner is working or recording (zero new dependencies; `src-tauri/src/` and `ui/` untouched).

### How to run (from `src-tauri/`)

```powershell
# Pure unit tests (including smoke guard/env-block/shortcut-id unit tests; opens no windows)
cargo test --locked

# Hidden-desktop smoke tests (safe while working/recording; skips if PinGleam or hotkeys are active)
cargo test --locked --test smoke -- --ignored --nocapture

# Opt-in visible-desktop interactive test (only when unlocked, not working/recording, and PinGleam is closed)
$env:WINDOW_PIN_VISIBLE_SMOKE = '1'
cargo test --locked --test smoke visible_desktop_interactive -- --ignored --nocapture
Remove-Item Env:WINDOW_PIN_VISIBLE_SMOKE
```

### Safety guard and hidden-desktop isolation

- **Safety guard first (all `--ignored` smoke tests):** Before creating a desktop, window, or child process,
  `safety_guard_skip_reason()` checks (1) `CreateToolhelp32Snapshot` for any running `pingleam.exe` or
  `CARGO_BIN_EXE_pingleam` process, (2) `OpenMutexW("dev.windowtools.pingleam-sim")` for the single-instance lock, and
  (3) `RegisterHotKey` + immediate `UnregisterHotKey` for all 7 default `Ctrl+Alt+Shift+*` shortcuts (only probed when
  no PinGleam process/mutex is found). On any conflict it prints `SKIPPED <test>: <reason>` and returns without
  killing, focusing, or messaging the running instance.
- **Hidden Win32 desktop:** `HiddenDesktop` calls `CreateDesktopW` with `HIDDEN_DESKTOP_ACCESS` (`0x000F_00CF`,
  deliberately omitting `DESKTOP_SWITCHDESKTOP`), attaches a fresh worker thread via `SetThreadDesktop`, creates all
  fixture windows on that thread, and spawns `pingleam.exe` via `CreateProcessW` with
  `STARTUPINFOW.lpDesktop = "<winsta>\\PinGleamSmoke-..."` and `WINDOW_PIN_TEST_DIR` in a Unicode environment block.
  `SwitchDesktop`, `SendInput`, and `SetCursorPos` are never called in hidden-desktop tests.

### What it covers vs. what stays opt-in visible-desktop

- **Covered on the hidden desktop (`tray_startup_and_restore`, `hidden_desktop_recovery_and_hotkeys`):**
  - Tray app launch (`App::start`), `ready` handshake, and clean `quit` exit on a private desktop with no `explorer.exe`.
  - Unobstructed `WindowFromPoint` hit-testing on the hidden desktop (no other app's topmost window can cover fixtures).
  - Crash recovery (`restore.json`) and legacy identifier journal drain (`legacy/restore.json`) restoring exact ex-styles
    from `WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT` + alpha 204/191.
  - Direct `PostMessageW(WM_HOTKEY)` dispatch to the child's `global_hotkey_app` window on the hidden desktop (using
    `tauri_plugin_global_shortcut::Shortcut::id()`), with zero `SendInput`.
- **Kept in opt-in `visible_desktop_interactive` (`WINDOW_PIN_VISIBLE_SMOKE=1`) and why:**
  1. **Hotkey pin / opacity / click-through / unpin / unpin-all / live kill-relaunch / flyout blur:** Win32
     `GetForegroundWindow()` returns `NULL` on any non-active desktop (`ptiCurrent->rpdesk != grpdeskRitInput`).
     Because `src-tauri/src/win.rs` (`win::foreground()`) calls `GetForegroundWindow()`, `"hotpin"`
     (`shell.rs:366`) fails with `"Focus an app window first."` and the 350 ms tick (`shell.rs:547`) immediately hides
     the flyout (`0 != flyout_id`).
  2. **Picker overlay hover outline, Escape cancel, right-click cancel, left-click pin:** Win32 `GetCursorPos()` and
     `SetCursorPos()` fail with `ERROR_ACCESS_DENIED` on a non-active desktop, so `src-tauri/src/picker.rs:200`
     (`GetCursorPos(&mut cursor)?`) aborts `picker::run()` before overlays even appear. `GetAsyncKeyState(VK_ESCAPE)`
     also returns `0`, and `SendInput` targets only the active visible desktop.
  3. **Real OS input delivery to WebView2** (`ui/picker/picker.js` click/contextmenu/keydown, `win::flyout_escape`
     `AcceleratorKeyPressed`, optional `WINDOW_PIN_SHOTS`, and `TEST_NOTEPAD_HWND`) requires an active input desktop.

### Optional minimal `src/` hooks to move pin/opacity/unpin/picker logic onto the hidden desktop

If the lead wants live hotkey pinning, opacity, click-through, unpin, unpin-all, crash-after-pin, flyout blur, and
picker hit-testing/cancel/select to run inside the hidden-desktop suite without `WINDOW_PIN_VISIBLE_SMOKE=1`, add
these two `#[cfg(debug_assertions)]` fallbacks (no release-build impact):

1. **`src-tauri/src/win.rs` (`pub fn foreground() -> Hwnd`):** fall back to `WINDOW_PIN_TEST_DIR/foreground` only when
   `GetForegroundWindow()` returns `0`:

   ```rust
   pub fn foreground() -> Hwnd {
       let real = unsafe { GetForegroundWindow().0 as usize };
       #[cfg(debug_assertions)]
       if real == 0
           && let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR")
           && let Ok(raw) = std::fs::read_to_string(std::path::Path::new(&dir).join("foreground"))
           && let Ok(id) = raw.trim().parse::<usize>()
           && unsafe { IsWindow(Some(handle(id))).as_bool() }
       {
           return id;
       }
       real
   }
   ```

2. **`src-tauri/src/picker.rs`:** replace both `GetCursorPos(&mut cursor)?` calls (lines 200 and 218) with a
   `cursor_pos()` helper that, in `#[cfg(debug_assertions)]` when `WINDOW_PIN_TEST_DIR` is set and `GetCursorPos`
   returns `Err`, reads `x,y` from `WINDOW_PIN_TEST_DIR/cursor` (defaulting to `(0, 0)`), and poll a one-shot
   `WINDOW_PIN_TEST_DIR/picker-action` file (`"cancel"` -> `Ok(None)`, `"click"` -> `hit_test(overlays, cursor)`).
   Even with these hooks, keep `visible_desktop_interactive` for true OS `SendInput` -> WebView2 DOM/accelerator checks.

### Verified (2026-12-18)

- `rustfmt --edition 2024 --check tests/smoke.rs` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed (0 warnings).
- `cargo test --locked` — passed: 20/20 unit tests in `src/main.rs` + 4/4 unit tests in `tests/smoke.rs`
  (`process_entry_layout_matches_win32`, `matches_pingleam_release_and_debug_executables`,
  `env_block_overrides_test_dir_case_insensitively`, `desktop_path_and_default_shortcut_ids_are_valid`).
- `cargo test --locked --test smoke -- --ignored --nocapture` while owner's release `pingleam.exe` (PID 28028) was
  running — passed in 0.02 s: `visible_desktop_interactive` skipped on missing `WINDOW_PIN_VISIBLE_SMOKE=1`, and both
  `tray_startup_and_restore` and `hidden_desktop_recovery_and_hotkeys` detected PID 28028 and printed clear `SKIPPED`
  messages without creating any desktop/window or touching the running instance.
- `WINDOW_PIN_VISIBLE_SMOKE=1 cargo test --locked --test smoke visible_desktop_interactive -- --ignored --nocapture`
  while PID 28028 was running — passed in 0.01 s: safety guard detected PID 28028 and skipped cleanly.

### Built but not verified

- **Full hidden-desktop pass (`tray_startup_and_restore` and `hidden_desktop_recovery_and_hotkeys` actually executing
  on `CreateDesktopW`):** not run because the owner's `pingleam.exe` is currently running while recording. The lead
  needs to close `pingleam.exe` and run `cargo test --locked --test smoke -- --ignored --nocapture` to verify WebView2
  initialization, `WindowFromPoint`, journal recovery, and `PostMessageW(WM_HOTKEY)` inside the private desktop.
- **Full `visible_desktop_interactive` pass (`WINDOW_PIN_VISIBLE_SMOKE=1`)** and the live hotkey-conflict branch of the
  safety guard (when `pingleam.exe` is closed but another app holds one of the 7 hotkeys) are built but not yet run.
- **Gotcha:** WebView2 spawns `msedgewebview2.exe` child processes that inherit the hidden desktop from
  `STARTUPINFOW.lpDesktop`; if WebView2 initialization ever fails on a private desktop without `explorer.exe` on a
  future Windows/WebView2 build, that will show up during the lead's hidden-desktop run (as `DesktopApp::start` timing
  out waiting for `ready`).

## Lead verification on the owner's desktop (2026-12-18, commit 7d53cfe)

Run by the lead with no PinGleam instance running and the owner's permission to use the screen:
- `cargo test --locked --test smoke -- --ignored --nocapture`: `tray_startup_and_restore`,
  `hidden_desktop_recovery_and_hotkeys`, `visible_desktop_interactive` (skipped without the env var) passed, 3.18 s.
- `WINDOW_PIN_VISIBLE_SMOKE=1 cargo test --locked --test smoke visible_desktop_interactive -- --ignored --nocapture`:
  passed, 6.19 s (real SendInput hotkeys, picker, flyout on the visible desktop).
- `cargo test --locked mirror_capture -- --ignored --nocapture`: passed, 3.36 s (Off-record fixture absent from the
  desktop capture with Off-record on, present with it off).
Still not verified: a real Google Meet / Zoom share with a remote viewer, mixed-DPI monitors, Snap of Off-record hosts.

## Public README, release notes and site media · 2026-12-18

Rewrote `README.md` as the public product page, added `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`,
`docs/release-notes/v0.1.0.md` (GitHub release body; absolute raw.githubusercontent.com media URLs on `main`),
bug and feature issue templates in `.github/ISSUE_TEMPLATE/`, and refreshed `site/`. The page now opens on the
muted looping `media/hero.mp4` and has an Off-record section with `media/off-record-meeting.mp4`. The interactive
slide demo moved to a "Try it" section. Reduced motion keeps the poster plus native controls, others get a Pause
button, and clips start after load and only while visible. The comparison table cites `docs/research/features.md`.

**Verified.** Headless Chrome with temporary placeholder clips (removed afterwards): axe 0 violations at 1440 and
390 px in both themes and with reduced motion, no console or network errors, no horizontal overflow. Lighthouse
desktop 99-100 / 100 / 100 / 100, mobile 98 / 100 / 100 / 100. Relative links in all my files resolve except the
media below.

**Not verified / open.**
- **Media does not exist yet.** README needs `media/{hero,pick,opacity,click-through,off-record-recording,off-record-meeting,unpin-all}.gif` and
  `media/app-{dark,light}.png`. The site needs `site/media/{hero,off-record-meeting}.mp4` and `-poster.webp`: run
  `pwsh site/sync-media.ps1` once `media/*.mp4` exist, then commit `site/media/`. Re-run Lighthouse with the real clips.
- **Off-record claims are written as working** (README, site, release notes) but the desktop capture test, Meet/Zoom/Teams
  check and drag/Touch behavior are still unverified above. Do not publish before the media captures or those tests pass.
- **License is "to be decided"** in the README badge and footer (owner has not chosen). WinGet manifest needs it too.
- Release-note checksum is a placeholder (`SHA256: filled by the lead`); CHANGELOG date is unset until tagging.
- Repo, releases, site domain and raw media URLs are not live yet, so badges and absolute links will 404 until publication.
- SECURITY.md assumes GitHub private vulnerability reporting is enabled on the repo (Settings > Security).

## Off-record browser receiver · 2026-12-18

**Built.** [Receiver and instructions](demo/meeting/README.md). From the root, run
`node demo/meeting/run.mjs 12` on an approved, clean single-monitor desktop. Wait for
`RECORDING` before demo actions and `SAVED` plus exit 0 before using
`demo/meeting/out/meeting.webm`. The runner launches its own temporary Chrome profile and
minimizes its preview before recording the raw monitor track.

**Verified.** The headless receiver test passed with synthetic video, wrong-surface rejection,
early-stop handling and loopback upload checks. After screen approval, a two-second live Chrome
monitor check with a moving topmost test pattern reported 2560×1600 at 30 fps. FFprobe counted
54 VP9 frames. Four decoded samples matched the moving colors. Test recordings were deleted.
`cargo test --locked` passed (38 passed, 5 ignored), as did UI syntax and headless panel tests.

**Gotcha and next check.** A first fullscreen fixture lost its expected colors when the receiver
took focus. Verify that the scene stays in front through that change. Astra owns the real
PinGleam footage and final comparison. The local stream does not establish the Windows backend
in use or what a remote participant receives after transport. The owner still needs a real call.

## Support link (pay what you like) · 2026-12-18

Support URL set by the owner on 2026-12-18: `https://buymeacoffee.com/manveeranand`.
It appears in:

1. `.github/FUNDING.yml` (`custom:`; GitHub shows the Sponsor button)
2. `README.md`, "Support PinGleam" section (two sentences, one link)
3. `site/index.html`, footer "Support" link (the FAQ "Is it free?" answer, visible and in JSON-LD, has text but no link)
4. `src-tauri/src/shell.rs`, `SUPPORT_URL`, used by both the tray item and the `open_support` command. The UI never holds the URL.

Behavior. The tray menu has **Support PinGleam** above Quit. The board footer has a small heart icon button (ink-muted,
tooltip "Support PinGleam") that calls `open_support`. Both call `win::open_url`, a `ShellExecuteW("open")` wrapper, so
there is no new dependency, no new web permission and no new CSP entry. It opens only on click. No pop-ups, reminders,
counters or gating; the flyout has no heart. `CHANGELOG.md` mentions it under 0.1.0.

**Verified.** In `src-tauri/`: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` and
`cargo test --locked` (34 unit, 4 smoke helpers, 5 ignored) passed. `node --check` on `ui/app.js` and `ui/dev-mock.js`.
`ui/tests/panels.cjs` passed headless in both themes with unchanged sizes (board 140/260/484, flyout 130/210/418).
Site, headless with placeholder clips: axe 0 violations at 1440 and 390 px in both themes and with reduced motion.
Lighthouse desktop 96/100/100/100. Accessibility, best practices and SEO were 100 on mobile too.

**Not verified.**
- The tray item and the heart were **never clicked**: no app was started, because a demo capture may be running.
  `ShellExecuteW` and the layout of the heart in the real window are compiled but unseen. Check that the link opens
  the default browser and that the heart sits clear of "Unpin all" at 150% scale.
- Mobile Lighthouse scored 73-79 here with a heavy machine load. The previous commit's site scored 69-74 under the
  same load, so it is the machine, not this change (mobile was 98 on an idle machine). Re-run when idle.
- The placeholder URL is not a real page yet. Also add the real account to the repository's Sponsor settings if wanted.

## Release demo capture · 2026-12-18

**Verified on Windows 11.** [The recording guide](media/README.md) covers the one-command
capture, offline encoding and checks. The release binary in `D:/cargo-target/pingleam-demo`
ran at 2560 × 1600, 150% scaling with no debug hooks. The real picker pinned classic
Notepad, the board slider changed its layered alpha, two clicks reached the eclipse deck
through the notes, and Unpin all restored both windows. The heart clears Unpin all on
the actual acrylic board. Both themes and the native compact flyout are in `media/`.
The flyout was positioned directly for its still. No support link or tray icon was clicked.

The Off-record host moved and returned under caption drags. Windows reported exclusion
before and after the drags. Both FFmpeg and the local Chrome monitor stream omitted the
notes during the same run. The left side is a separate pass with Off-record off. The
script closed the disposable windows and the release journal ended empty. Raw takes,
including the full monitor WebM, stay in ignored output directories.

**Checks.** `demo/record.ps1 -Test` passed three tests including FFmpeg testsrc. The
offline encode and `python -B demo/verify.py` passed on all 18 assets, including the
notes-region check on 706 comparison frames. Reviewed the four stills and sampled
frames from each GIF and MP4. `cargo test --locked` passed 34 unit and four smoke
helper tests with five ignored. Headless `ui/tests/panels.cjs` and Node syntax checks passed.

**Next.** Sync the site assets with `site/sync-media.ps1` and match the root README
alt text to the single pinned notes row. A real meeting with a remote viewer, mixed DPI
and alternate capture software remain separate checks.
## Accessibility pass (Microsoft Store gate) · 2026-12-18

Branch `ManveerAnand/accessibility-pass-pingleam-store`.

- **High Contrast / forced colors:** Added `@media (forced-colors: active)` styles for the main board, tray flyout,
  onboarding (`ui/app.css`) and picker overlay (`ui/picker/picker.css`) using system colors (`Canvas`, `CanvasText`,
  `ButtonFace`, `ButtonText`, `ButtonBorder`, `Highlight`, `HighlightText`), visible outer/button/switch borders,
  visible focus rings, and explicit forced-color slider track/thumb styles. Picker keeps its overlay body transparent
  so desktop windows remain visible behind the `Highlight` frame. In Rust (`src-tauri/src/win.rs`, `panel.rs`,
  `shell.rs`), `win::high_contrast()` queries `SystemParametersInfoW(SPI_GETHIGHCONTRAST)` to disable Desktop Acrylic
  (`DWMSBT_NONE`) while High Contrast is on, and `panel::watch_settings` subclasses `main` and `flyout` to react to
  `WM_SETTINGCHANGE` / `WM_THEMECHANGED` and emit `material-changed`.
- **Screen readers (Narrator / NVDA in WebView2):** Every icon button has an accessible name; empty `<h1>` headings
  carry `aria-label="PinGleam"` with decorative icons marked `aria-hidden="true"`; each pin row is a focusable
  `role="listitem"` named by its window title via `aria-labelledby`; sliders expose `aria-valuetext` like
  `"Opacity 64 percent"`; both click-through and Off-record use `role="switch"` with `aria-checked`; `#sr-status`
  (`role="status" aria-live="polite"`) announces `"Pinned <title>"`, `"Unpinned"`, `"Off-record on/off"`,
  `"Click-through on/off"`, and `"All windows unpinned"`.
- **Keyboard & picker alternative:** Full tab order with visible focus rings; sliders explicitly handle
  `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown` (±1%), `PageUp`/`PageDown` (±10%), `Home` (15%), and `End` (100%);
  `Delete` on a focused pin row unpins and moves focus to the next row or Pick button; `Escape` closes the flyout.
  In the picker (`src-tauri/src/picker.rs`, `ui/picker/`), `Tab`/`Shift+Tab`/arrow keys cycle visible z-ordered
  candidate windows (`picker_key` command) and move the outline and chip while announcing `"<Title>, <n> of <total>"`
  on the focused overlay's polite live region; `Enter` pins, `Esc` cancels, and pointer movement (>3 px) seamlessly
  returns to cursor hit-testing.
- **Reduced motion & 150% text scaling:** Disabled transitions, animations, and thumb hover scaling under
  `@media (prefers-reduced-motion: reduce)` across board, flyout, and picker; converted UI typography to `rem` and
  fixed heights to `min-height` with wrapping flyout footer so 150% Windows text size renders without clipping.

### Verified (2026-12-18)

- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` — passed (0 warnings).
- `cargo test --locked` — passed: 38 unit tests + 4 smoke helpers (including new tests for `acrylic_allowed`,
  `should_refresh_material`, `cycle_candidate` wraparound/missing-target order, pointer jitter deadzone, and picker
  announcement formatting).
- `cargo test --locked --test smoke -- --ignored --nocapture` (no `pingleam.exe` running, without
  `WINDOW_PIN_VISIBLE_SMOKE`) — passed in 3.78 s (`tray_startup_and_restore` and `hidden_desktop_recovery_and_hotkeys`
  ran on the hidden Win32 desktop; `visible_desktop_interactive` skipped cleanly).
- `node --check ui/app.js` and `node --check ui/picker/picker.js` — passed.
- Headless Playwright + axe-core (`node ui/tests/panels.cjs` and `node ui/tests/a11y.cjs`) — passed with **0 axe
  violations** across main board, flyout, onboarding, and picker in dark, light, and `forcedColors: 'active'`
  emulation, plus ARIA/switch/slider-valuetext/live-region/keyboard/Delete/Escape/picker-cycling/reduced-motion and
  150% root text-scaling checks.

### Built but not verified on live desktop

- Real Windows Contrast Theme toggle (`Alt+LeftShift+PrintScreen`) verifying live `WM_SETTINGCHANGE` DWM acrylic
  drop/restore and visual appearance in Windows 11 High Contrast themes.
- Live Narrator and NVDA speech output in WebView2 on main board, flyout, and multi-monitor keyboard picker cycling.
- Live Windows Settings → Accessibility → Text size 150% visual check and `visible_desktop_interactive` smoke pass
  (deferred until demo recording ends).

## Phase 4 Microsoft Store MSIX · 2026-12-18

**Built.** [Packaging and installed checks](packaging/msix/README.md) and the
[listing draft](brand/seo/microsoft-store.md) cover the Windows 11 x64 Store channel.
The manual [Store workflow](.github/workflows/store.yml) builds an upload artifact only.
The tag-triggered NSIS job is unchanged. Store releases use the same picker, Win32
hotkeys, DWM thumbnails, Off-record and recovery code. The `store` feature skips the
updater and Run-key plugins. The tray uses `PinGleamStartup` instead, initially off.
Windows policy and a user block in Task Manager take precedence.

**Verified locally.** Formatting, locked all-target Clippy with warnings denied and
locked tests passed (default 42, Store 43, five ignored in each). Both UI syntax
checks, headless panels and accessibility tests, and actionlint passed. Reproduce
the dry run from the repository root.

```powershell
npm.cmd ci --prefix packaging/msix --ignore-scripts
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/msix/build.ps1 -DryRun
```

SDK 10.0.26100.0 indexed all 80 Orchid PNGs, packed a full-trust desktop app and
signed the separate test MSIX. Inspected the ZIP and package manifest. The test
upload contains a single unsigned x64 MSIX, with startup disabled. The executable
contains neither the GitHub updater endpoint nor its tray command. The test signer
matches the generated public certificate. The build removes its private PFX and
leaves certificate trust unchanged.

- Dry run only, **never submit** `packaging/msix/out/test/PinGleam_0.1.0_x64.msixupload`.
  It uses the disposable `PinGleam.LocalTest` identity.
- [Store version requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering)
  rule out the earlier draft's zero major. Map Cargo `major.minor.patch` to
  `(major+1).minor.patch.0` permanently, starting at `1.1.0.0` for `0.1.0`.
- The Store app uses `ApplicationData.LocalFolder` for the existing atomic journal
  and settings format, under `%LOCALAPPDATA%\Packages\<PackageFamilyName>\LocalState`.
  It does not drain the NSIS or legacy journals. Restore pins in the old channel
  before switching. Uninstall removes package-local recovery data.

### Reserved Store product and installed parity · 2026-12-18

The owner reserved [PinGleam](https://apps.microsoft.com/detail/9PF1BBPR810R).
Both the workflow and local builds read [the public Partner Center values](packaging/msix/identity.json).
Run the same build command without `-DryRun` for the Store. No secrets or Actions
variables are needed. Verified the manifest name, publisher, display name, x64
version `1.1.0.0` and derived family `ManveerAnand.PinGleam_j5yg2k9v28awe`.

- **Store upload** — `packaging/msix/out/store/PinGleam_0.1.0_x64.msixupload`,
  5,057,790 bytes, SHA-256 `275971946030CF2A466FB138C6A810DD6E63DC2616172E0E85C242F1C74DDD03`.
  The archive has one unsigned package. Its executable and all 80 PNGs matched
  the signed local test package byte for byte. Executable SHA-256
  `A6A4922BE36347B87B6B31A3E835726AA044F52200C56F0C236F6B6C5D3BCE26`.
- **Installed test** — Windows first rejected the self-signed package with
  `0x800B0109`. Temporarily trusted the exact one-day test signer in Local Machine
  Trusted People, verified the signature, installed with `Add-AppxPackage` and
  removed the trust entry immediately. Status was OK, Developer signature,
  development mode false. Launched the installed app from AppsFolder.
- **Tray and startup** — sent the installed tray's left and right click notifications,
  checked flyout visibility and dismissal, then used real menu clicks. No updater
  item. Start with Windows went unchecked → checked → unchecked. Windows recorded
  `UserEnabledStartupOnce=1` and final `State=0`.
- **Disposable windows** — picker and pin shortcut both produced alpha 204.
  The opacity shortcut changed it to 191. Click-through delivered a real click to
  the window below. In a 64 × 64 FFmpeg desktop capture the background RGB was
  (32, 0, 64), the visible pin gave (199, 144, 36), and Off-record restored
  (32, 0, 64). The host still occupied the source bounds and reported exclusion.
- **Crash and cleanup** — terminated only the test app while the source was parked.
  Its LocalState journal retained the original placement. Relaunch restored
  (435, 410, 560, 320), exact extended style `0x100`, and cleared `restore.json`
  to `[]`. Quit via the tray and uninstalled. Verified the registration, LocalState
  directory and temporary certificate trust were gone.
- **Listing** — five [1440 × 794 RGB screenshots](packaging/msix/listing/) extracted
  from the recorded demo and reviewed. [Privacy page](site/privacy.html) and sitemap
  entry added. Headless local checks at 360 and 1440 px passed in both themes with
  no axe violations or overflow. Formatting, both locked test suites, UI syntax,
  panels, accessibility and workflow lint passed again.

**Pending.** Verify an actual sign-in launch, the published privacy URL, support
destination, Windows App Certification Kit and hosted workflow. Complete IARC
before submission. No Store submission, site deployment or push was made.

## Site on Cloudflare Pages: preview published · 2026-12-18

Pages project `pingleam` (direct upload, production branch `main`) exists on the owner's account. Only a **preview**
deployment (branch `preview`) was made. [Current website](https://pingleam.manveer.live). No production deploy, no custom domain,
no DNS change, no API token. The other Pages project on the account was not touched.

**Verified on the live preview** (headless Playwright, fresh profile, desktop 1440 and mobile 390):
- `/`, `/privacy` (`/privacy.html` answers 308 to `/privacy`, which is the URL in the sitemap), `/robots.txt`,
  `/sitemap.xml`, `/og.png`, `/media/hero.mp4` all 200 with the right content types.
- Hero and Off-record clips play muted (the second only starts once scrolled into view on mobile). No console errors,
  failed requests or CSP violations. axe: 0 violations on both pages at both sizes. All 5 in-page anchors exist.
- Lighthouse (headless, repeated runs): accessibility 100, best practices 100, desktop performance 100, mobile
  performance 94–100 (one run scored 67 with a 5 s TBT spike while the PC was busy). SEO scores 69 **only** because
  the preview sends `x-robots-tag: noindex` (`is-crawlable`); it should reach 100 on the real domain. The new
  "agentic browsing" category scores 50 (`llms-txt`, `ard-schema`): not needed, ignored.
- OG and Twitter tags are present and absolute, pointing at `https://pingleam.manveer.live/og.png`, so social
  previews of the pages.dev URL will show the card only after launch.
- `x-robots-tag: noindex` is added by Pages on every preview deployment. `_headers` does not set it, so production
  stays indexable.
- Response headers on the preview: CSP (script and style limited to `'self'` plus the hash of the one inline theme
  script in `index.html` and the one inline `<style>` in `privacy.html`), Referrer-Policy, X-Content-Type-Options,
  Permissions-Policy. Cache: HTML revalidates, CSS/JS one day, fonts one year immutable, media/assets 30 days.
- External links: `github.com/ManveerAnand/pingleam` and `/releases/latest` return 404 (repo private, expected);
  `github.com/ManveerAnand` 200; `buymeacoffee.com/manveeranand` returns 403 to curl (bot block, not checked in a browser).

**Not verified / gotchas**
- Unknown paths (`/nope`, `/README.md`) return 200 with `index.html`, because the site has no `404.html` and Pages
  falls back to the single-page behaviour. Add a small `site/404.html` before launch so missing pages are a real 404.
- If `index.html` or `privacy.html` change their inline `<script>` or `<style>`, recompute the sha256 in the CSP in
  `site/_headers` or the browser blocks it (the console reports the expected hash).
- Media and asset filenames are not fingerprinted: after replacing `site/media/*` or `site/assets/*`, rename the file
  or purge the cache, otherwise visitors keep the old copy for up to 30 days.
- Wrangler 4.160 tried to delegate `pages project create` to Workers and failed; wrangler 4.176 with `--force`
  created the project. The project now exists, so deploys need no `--force`. Use `wrangler@latest`.
- The checks used a one-off script in a temp folder; there is no committed test for the live site.
- CSS/JS are cached for a day. After changing any site .css or demo.js, bump the `?v=N` on their links in index.html, privacy.html and 404.html, or returning visitors get new HTML with old styles (broken layout).

**Deploy command (preview or production).** Pages has no ignore file for direct uploads, so deploy from a clean copy
(`.assetsignore` is a Workers feature and does nothing here). From the repo root in PowerShell:

```powershell
$dst = "$env:TEMP\pingleam-site"; if (Test-Path $dst) { Remove-Item $dst -Recurse -Force }
robocopy site $dst /E /XD output dist shots .playwright-cli /XF README.md *.ps1 *.mjs .gitignore /NFL /NDL /NJH /NJS
npx --yes wrangler@latest pages deploy $dst --project-name pingleam --branch preview --commit-dirty=true   # preview
```

`robocopy` exits 1 when it copies files; that is success.

**Launch-day steps** (owner approval needed for each outward-facing step):
1. Add `site/404.html`, make sure `site/media/` holds the final clips, then commit and push.
2. Rebuild the clean copy as above, then deploy to production with the **same command but `--branch main`**. Preview and
   production are separate deployments; production serves at <https://pingleam.pages.dev> and carries no noindex.
3. Attach the domain: Cloudflare dashboard → Workers & Pages → `pingleam` → Custom domains → Set up a domain →
   `pingleam.manveer.live`. The zone `manveer.live` is already on Cloudflare, so the CNAME
   (`pingleam` → `pingleam.pages.dev`, proxied) is created for you. Wait for the status to read Active and the
   certificate to issue (a few minutes). Do not edit any other record in the zone.
4. Optional afterwards: keep `pingleam.pages.dev` working or add a redirect from it to the custom domain.
5. Checks on `https://pingleam.manveer.live`: `/`, `/privacy`, `/robots.txt`, `/sitemap.xml`, `/og.png` all 200;
   `curl -I` shows the CSP, Referrer-Policy, Permissions-Policy, no `x-robots-tag`; a missing path returns 404;
   both clips play muted; no console errors; axe 0; Lighthouse SEO 100. Then check the OG card in a social-card
   validator, submit `sitemap.xml` in Search Console, and re-check that the GitHub, Download and Support links
   resolve once the repo is public. The Store listing's privacy-policy URL is `https://pingleam.manveer.live/privacy`.

## Release script, 12-hour updater cadence, and Orchid update card · 2026-12-18

**Built.**
- **`release.ps1` + `packaging/msix/version.ps1`:** Windows PowerShell 5.1 release script (`.\release.ps1 <semver> "<notes>" [-DryRun] [-Yes]`). Checks clean `main` branch and absent local/remote tag, validates the shared MSIX version mapping (`(major+1).minor.patch.0`), updates `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`, and `CHANGELOG.md` using `[IO.File]` UTF-8 without BOM, runs `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` (rolling back on failure), prints a summary and prompts `y/N` before committing `Release vX.Y.Z`, creating annotated tag `vX.Y.Z`, and pushing `main` and the tag atomically. Documented in [CONTRIBUTING.md](CONTRIBUTING.md#releasing).
- **12-hour updater cadence & tray item (`src-tauri/src/shell/updates.rs`):** Quiet check on launch plus every 12 hours (±15 min jitter) on the existing 350 ms background tick, strictly single in-flight, and zero plugin registration or network traffic in debug builds, when `PINGLEAM_DISABLE_UPDATER=1`, when updater config is disabled/empty, or in `--features store` builds. Right-click tray menu includes **Check for updates**, showing `Checking for updates…`, `Up to date` (for 10 s), `Couldn’t check for updates` (for 10 s), or `Update and restart (X.Y.Z)` in the tray menu and tooltip only (no modal pop-ups).
- **Orchid glass update card (`src-tauri/src/shell/updates/card.rs`, `ui/update.js`, `ui/update.css`):** Small frameless `update` window (`index.html?view=update`, `role="dialog"`) using the same Orchid glass tokens, DWM acrylic (`set_material` + `watch_settings`), and dynamic `fit_panel` height anchored above the tray. Slides in on reveal (`prefers-reduced-motion: reduce` respected), never steals focus (`focusable(false)`, `WS_EX_NOACTIVATE`, `SW_SHOWNOACTIVATE`), `skipTaskbar`, `alwaysOnTop`, and fails closed unless `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` confirms both before and after showing. Displays app icon, `PinGleam X.Y.Z is ready`, up to 3 short lines of markdown-stripped release notes from `latest.json`, `Update now`, `Later`, and `×`. Clicking **Update now** streams progress from the updater download callback into the progress bar and polite live region, switches to `Restarting…`, restores all pinned windows via `Board::unpin_all()` (which restores exact Win32 ex-styles/placements and atomically clears `restore.json`; if the process were ever terminated before `unpin_all()` finishes, the existing `restore.json` journal stays on disk for the relaunched app to recover on startup), verifies the signature + signed version, and launches NSIS passive install (`/UPDATE /R`) to relaunch; failures show one plain line and **Retry** without installing over unrestored pins. Persists the shown version in `update-shown` under the app config directory so each version shows at most once, suspends/defers while the picker is open, and is completely compiled out (and `update.js`/`update.css` omitted in `build.rs`) under `--features store`. `src-tauri/tests/updater.rs` also extracts the matching `CHANGELOG.md` section into `latest.json`'s `notes` field during release manifest generation.

**Verified.**
- Rust checks: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`), `cargo test --locked` (default: 45 unit + 4 smoke helpers + 1 updater = 50 passed, 5 ignored; `--features store`: 39 unit + 4 smoke helpers + 1 updater = 44 passed, 5 ignored). Unit tests cover 12-hour jittered cadence, single in-flight, manual click joining background check, 10 s feedback expiry, disabled/unconfigured gating, once-per-version marker & picker deferral, markdown stripping & 3-line capping, progress clamping, and changelog note extraction.
- UI & Playwright checks: `node --check` on `ui/app.js`, `ui/update.js`, `ui/picker/picker.js`, and `ui/tests/update-card.cjs`; headless Playwright + axe-core (`ui/tests/update-card.cjs`, `ui/tests/panels.cjs`, `ui/tests/a11y.cjs`) passed with **0 axe violations** across `ready`, `downloading 40%`, `restarting`, and `error` in dark, light, forced-colors, reduced-motion, and 150% text scaling. Reviewed all 8 dark/light screenshots in [ui/shots/update-card/](ui/shots/update-card/).
- `release.ps1` verified in Windows PowerShell 5.1 against an isolated clone + local bare remote: rejected `v`-prefixed/equal/overflow versions, empty notes, dirty tree, non-`main` branch, and duplicate tags; verified `-DryRun` leaves tree unchanged, failed `cargo clippy` rolls back all 4 files cleanly, `-Yes` writes UTF-8 without BOM, commits `Release v0.1.1`, creates annotated tag `v0.1.1`, pushes atomically, and `cargo metadata --locked` validates the bumped `Cargo.toml` + `Cargo.lock`.

**Built but not verified yet (held during live Meet test).**
- Real visible-desktop end-to-end `0.1.0 -> 0.1.1` update check (local signed `0.1.1` installer + local `latest.json`, live card appearance, `WDA_EXCLUDEFROMCAPTURE` + non-focus clickability, download progress, pin restoration, NSIS install + relaunch, and cleanup) is held while the owner runs PinGleam in a live Google Meet test; ready to run once the desktop is free.
- Live Store MSIX build binary check (`packaging/msix/build.ps1 -DryRun`) not re-run (no release rebuild requested yet).

## Site v3: redesign · 2026-12-18

Rebuilt the look of `site/` after the owner called v2 unprofessional and the light theme weak. Plan, palettes, wireframes
and three self-critique passes are in [site/DESIGN-v3.md](site/DESIGN-v3.md); before/after captures in `site/shots/v3/`.
Copy, SEO head, JSON-LD, Off-record wording, fonts and the app's glass controls are unchanged. No app code touched.

**What changed**
- Clips fill their frames exactly. Each `.shot` is an `overflow:hidden` frame with the crop as four source-pixel numbers in
  `site.css`; no letterbox bands, no floating pill. The control is a 44 px round button inside the clip's bottom-right corner
  (visible at rest, full opacity on hover or focus). Reduced motion keeps the poster and native controls.
- Hero: copy row, then a wide monitor. Desktop crop shows the app at roughly 0.85x so the notes, picker outline and panel read
  at 1440; below 640 px it bleeds edge to edge and crops to the notes window. No re-encode, no new media.
- Light theme is its own composition (paper `#FBF7F4`, desk `#EFE4F2`, ink `#1D1424`, darkened apricot and orchid), with the
  clips in a dark plum monitor. Body 18 px desktop / 16 px mobile.
- New rhythm: hero + monitor, centred Try-it desk, full-bleed Off-record band whose two labels are the headline, one keyboard
  plate for hotkeys, single-column Questions, closing with Download, GitHub, Support, Privacy, MIT licence and
  pending-channel copy at that date (superseded by the Store launch below). Motion: hero entrance only.
- `privacy.html` and `404.html` restyled through new `page.css` (no inline `<style>`). `_headers` `style-src` is now `'self'`
  only; the theme-script hash is unchanged. `404.html` now serves as a real 404 on the preview.
- Posters are regenerated at full clip width; `sync-media.ps1` does the same. Video playback starts 3 s after load
  (this took mobile TBT from 250–620 ms to 0–40 ms).

**Verified** (headless Playwright, fresh temp profiles, local server sending the `_headers` CSP, then the live preview)
- axe (wcag2a/aa, 2.1, 2.2, best-practice): 0 violations on `/`, `/privacy`, `/nope` at 1440, 390, 360, 1920 and 768, both
  themes, and with reduced motion at 1440 and 390. No console errors or CSP violations, no horizontal overflow, CLS 0.
- Lighthouse live preview, mobile, 4 runs after the final deploy: performance 100, 100, 100, 100 (LCP 1.2 s, TBT 0–40 ms);
  accessibility 100 and best practices 100 every run; SEO 69 only from the preview's `x-robots-tag: noindex`.
  Desktop 100, 100. Earlier runs on the first deploy were 95, 84, 94 with TBT 250–620 ms while the PC was busy, before the
  video start was deferred. Local runs: 99 mobile.
- Hero clip plays and pauses from the button and the keyboard (Chrome channel, fresh profile); focus ring is visible on it.
  Demo: slider, pin outline, click-through, slide advance and theme switch all work in both themes.
- Contrast: ink on page 16.7:1 light, secondary text 9.7:1 light / 10.4:1 dark, orchid link 7.7:1 light.
- Historical preview: branch `preview`, not production; no push. [Current website](https://pingleam.manveer.live).

**Not verified / gotchas**
- Safari and Firefox were not run. `light-dark()` and `aspect-ratio` need a current browser (2024 or later).
- The Off-record clip is small on a 360 px phone (the notes are a pale block, not readable). It still shows the point; a
  vertical re-cut would be better.
- The hero take has empty wallpaper right of the panel; a tighter re-record would use the width better.
- Crops are tied to the current takes (`.shot-hero`, `.shot-off` numbers). Re-recording means re-measuring.
- Lighthouse SEO drops to 69 on the preview only because of `noindex`.
- Old v2 captures in `site/shots/` were removed; the README now links `shots/v3/`.

## Off-record mirror resize and minimize · 2026-12-18

**What changed** (`src-tauri/src/mirror.rs`, `src-tauri/src/mirror/tests.rs`, `src-tauri/src/core.rs`, `src-tauri/src/shell.rs`, `src-tauri/tests/smoke.rs`)
- **Dedicated host class & clean frame redraw:** Replaced the `STATIC` (`SS_BLACKRECT`) subclass with a registered `PinGleamOffRecordHost` class (`CS_HREDRAW | CS_VREDRAW`, `BLACK_BRUSH`, `IDC_ARROW`), `WS_POPUP | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX | WS_SYSMENU`, and `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED` (keeping `SWP_NOACTIVATE` on programmatic show/draw and `WS_EX_TRANSPARENT` for click-through, while allowing interactive clicks to focus the mirror for `Win+Arrow` / `Alt+Space`). `WM_NCCALCSIZE` returns `WVR_REDRAW` on `wParam != 0`, `WM_ERASEBKGND`/`WM_PAINT` clear to pure `BLACK_BRUSH`, `WM_NCPAINT`/`WM_NCACTIVATE` suppress non-client framing, `WM_GETMINMAXINFO` caps maximize bounds to the monitor work area, `DWMWA_BORDER_COLOR = DWMWA_COLOR_NONE`, `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_DONOTROUND`, `DWMWA_TRANSITIONS_FORCEDISABLED = 1`, and resizes/restores refresh `DwmEnableBlurBehindWindow` + `RedrawWindow` so no stale top-left frame lingers.
- **DPI-aware edge/corner resize & 1:1 source reflow:** `WM_NCHITTEST` hit-tests ~8 px (scaled by `GetDpiForWindow`) along all 8 edges/corners (`HTLEFT`..`HTBOTTOMRIGHT`), keeps the interior `HTCAPTION` (and maximized edges `HTCAPTION`), and keeps click-through `HTTRANSPARENT`. Resizing, snapping, or maximizing the host resizes the parked source via `resize_parked` (keeping it strictly outside the virtual desktop and within `i16` wheel coordinates, async-throttled during live `WM_ENTERSIZEMOVE` drags and settled synchronously after `WM_EXITSIZEMOVE` / maximize / snap) using the `Anchor` DPI ratio (`source_size_for_host` / `thumbnail_size`). Thumbnail `rcDestination` always matches the mapped source size 1:1 (never stretches), and turning Off-record off restores the real window at the mirror's current position and size. `Board::target` also recognizes a focused mirror host HWND.
- **Minimize & restore without dropping Off-record:** Minimizing the source hides the mirror host (`SW_HIDE`, thumbnail invisible) while keeping the host thread and `off_record() == true` alive (`check_parked` skips iconic windows). Minimizing the mirror (`WM_SYSCOMMAND(SC_MINIMIZE)` / `Win+Down` / `ShowWindow(SW_MINIMIZE)`) hides the mirror and minimizes the source (`ShowWindowAsync(SW_MINIMIZE)`). Restoring the source from the taskbar verifies the source stays parked off-screen at the mirror's size, re-verifies `WDA_EXCLUDEFROMCAPTURE`, and shows the mirror back at the exact same bounds. `WM_CLOSE` on the mirror host is ignored so `Alt+F4` cannot tear down the host unexpectedly.
- **Hidden-desktop tests & release build:** Added unit tests for DPI-scaled edge/corner/maximized/click-through hit-testing, 1:1 and mixed-DPI `Anchor` host/source reconciliation, off-screen parked resize relocation, and `Board::target` mirror matching; added an in-process hidden-desktop (`CreateDesktopW`, no `DESKTOP_SWITCHDESKTOP`) test `core::mirror::tests::hidden_desktop_mirror_resize_maximize_and_minimize` and a child-process hidden-desktop smoke test `hidden_desktop_off_record_resize_and_minimize` in `src-tauri/tests/smoke.rs` (backed by a debug-only `off-record` smoke file hook in `shell.rs`). Built release binary to `D:\cargo-target\pingleam-next\release\pingleam.exe`.

**Verified**
- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) and `cargo clippy --locked --release --bin pingleam -- -D warnings` — passed (0 warnings).
- `cargo test --locked` — passed: 49 bin tests (including `core::mirror::tests::hidden_desktop_mirror_resize_maximize_and_minimize` on a private hidden desktop verifying edge/corner/click-through hit-testing, 640×420 host resize -> 1:1 source + thumbnail, maximize -> 1:1 source + thumbnail, unmaximize, minimize source -> host hidden & Off-record retained through `prune()`, restore source -> host shown at exact rect with `WDA_EXCLUDEFROMCAPTURE` and source still parked, mirror `SC_MINIMIZE` and `SW_MINIMIZE` -> host hidden & source minimized + restore, and Off-record off -> source restored to exact host rect) + 4 smoke helper tests + 1 updater test = 54 passed, 0 failed, 6 ignored.
- `cargo test --locked --test smoke -- --ignored --nocapture` — compiled and passed with safety guard cleanly skipping child-process smoke tests because `%LOCALAPPDATA%\PinGleamTest\PinGleam.exe` (pid 29724) was running.
- `CARGO_TARGET_DIR=D:\cargo-target\pingleam-next cargo build --locked --release --bin pingleam` — built `D:\cargo-target\pingleam-next\release\pingleam.exe` (14,090,752 bytes).

**Built but not verified on live desktop**
- Visual DWM compositing check on the active desktop (confirming zero stale top-left artifact during live mouse edge-drag, Aero Snap, double-click maximize, and `Win+Arrow` on Notepad/browsers, plus live mixed-DPI monitor drag and real Google Meet remote viewer check) — held while the owner's `PinGleam.exe` is running; run the release binary `D:\cargo-target\pingleam-next\release\pingleam.exe` once ready.
- Child-process hidden-desktop smoke test `hidden_desktop_off_record_resize_and_minimize` (`cargo test --locked --test smoke -- --ignored --nocapture`) — skipped cleanly while `PinGleam.exe` is active; run after closing `PinGleam.exe`.

**Gotchas**
- `ShowWindow(host, SW_MINIMIZE)` sends `WM_SIZE(SIZE_MINIMIZED)` synchronously before completing its visibility update, so calling `ShowWindow(host, SW_HIDE)` only inside `WM_SIZE` can leave the iconic host visible; `Host::run` re-enforces `hide_for_minimize()` whenever `IsWindowVisible(host)` is true while minimized or awaiting `ShowWindowAsync(source, SW_MINIMIZE)`.
- `Mirror::start` captures and applies the caller's `GetThreadDesktop` on the worker thread before any Win32 call so in-process hidden-desktop tests never create a window on the interactive desktop.
- In `src-tauri/src/mirror/tests.rs`, `Fixture::snapshot` now reads `was_topmost` from the fixture's actual `GWL_EXSTYLE` instead of hardcoding `true`.

## Site v3, second pass: support, FAQ, footer, social card · 2026-12-18

- **Support:** the closing now has a secondary **Buy me a coffee** button next to Download (own inline SVG cup, no script or
  image, link to `https://buymeacoffee.com/manveeranand`) and one polite line under it. The footer Support link stays.
- **FAQ** grew from 5 to 10, in the page and in the FAQPage JSON-LD together: what you need, the SmartScreen warning,
  which windows work, updates, uninstall. Facts checked against the code and README: installer is 3.9 MB (so "about 4 MB",
  not 5), update check on start and every 12 h ± 15 min with a card that asks before downloading (`updates.rs`, `card.rs`),
  elevated targets are refused (`win.rs`), exclusive full-screen is not supported (README).
- **Footer:** © 2026 Manveer Anand, links to GitHub, Changelog, Report a bug (`issues/new/choose`), Support, Privacy,
  Security (`SECURITY.md`), MIT licence, and pending-channel copy at that date (superseded by the Store launch below).
- **`og.png`** regenerated at 1200 × 630 from the real hero frame (`site/media/hero-poster.webp`), solid headline, no gradient
  text. Filename unchanged, so social caches only refresh on the platforms' schedule. `og:image:alt` updated.
- **JSON-LD** SoftwareApplication now has `softwareVersion` 0.1.0, `license` MIT and `author`; it already had Windows 11,
  UtilitiesApplication, price 0 and the releases `downloadUrl`. **Bump `softwareVersion` on each release.**
- **`privacy.html`** now says the installer version checks at start and about every 12 hours, fetches only a small version
  file, downloads only when the user chooses Update and restart, and that nothing else leaves the PC. Removed a gendered
  pronoun. Sitemap got `lastmod`.
- All CSS/JS links are `?v=4`. Bump it again when any of them changes.

**Verified** (headless Playwright, CSP from `_headers`): axe 0, no console errors, no overflow at 1440, 390, 360, 1920 and
768 in both themes (42 page/theme/size runs); JSON-LD parses; local Lighthouse mobile 99 ×4 (a first run read 71 while the
machine was at 100 % CPU, so measure when quiet).
**Live preview** (historical branch `preview`; [current website](https://pingleam.manveer.live)): axe 0 on `/`, `/privacy`, `/nope` at 1440 and 390
in both themes, no console or request errors; `og.png` serves 200. Lighthouse mobile raw runs, all with accessibility 100 and
best practices 100: 77, 83, 85 (PC at 100 % CPU, TBT 590–1090 ms), then once quiet 90, 72, 100, 100, 100, 100, 95 (TBT
420, 2110, 60, 60, 60, 20, 270 ms). LCP 1.1–1.5 s and CLS 0 in every run, so the dips are TBT spikes from other work on the
machine; the same code scores 99 ×4 locally. Desktop 99. SEO 69 is the preview's `noindex` only.

**Not verified / open**
- The FAQ says apps running as administrator can't be pinned. Whether PinGleam started as administrator can pin them is
  allowed by `win.rs` but untested, so the site does not claim it.
- GitHub links (Changelog, issues, SECURITY.md) 404 until the repo is public.
- `security.txt`, an RSS/releases feed link and a visible version number are not added (see the report).

## Peek (hold key to see through all pins) · 2026-12-18

Branch `ManveerAnand/peek`.

**What changed** (`src-tauri/src/core.rs`, `src-tauri/src/core/tests.rs`, `src-tauri/src/mirror.rs`, `src-tauri/src/mirror/tests.rs`, `src-tauri/src/win.rs`, `src-tauri/src/shell.rs`, `src-tauri/src/main.rs`, `src-tauri/tests/smoke.rs`, `ui/index.html`, `ui/app.css`, `ui/app.js`, `ui/dev-mock.js`, `ui/tests/panels.cjs`, `README.md`, `site/index.html`, `CHANGELOG.md`)
- **Hotkey & settings (`core.rs`, `shell.rs`):** Added `hotkeys.peek` with `#[serde(default = "peek_key")]` defaulting to `Ctrl+Alt+Shift+Space` (no clash with the 7 existing shortcuts; older `settings.json` files load cleanly). Exposed `peek` from `get_hotkeys` and added `set_peek` Tauri command + `peek-changed` event.
- **Core & Off-record mirror state (`core.rs`, `mirror.rs`):** Added `Board::start_peek`, `Board::end_peek`, and `Board::is_peeking` using `PEEK_EFFECT` (`opacity: 10` -> alpha 26/255, `click_through: true`). Each pin's real `pin.effect` and `restore.json` `Original` entry are never overwritten with peek values, so pins added, removed, closed, or edited mid-peek—and double presses or duplicate releases—cannot corrupt saved state or crash recovery. Off-record mirror hosts receive `PEEK_EFFECT` immediately (`Mirror::update` wakes the host message loop via `WM_NULL`), keep `WDA_EXCLUDEFROMCAPTURE` verified throughout, and return to their exact prior thumbnail opacity and `WS_EX_TRANSPARENT` state on release.
- **Release detection & safety net (`shell.rs`, `win.rs`):** Handles `ShortcutState::Pressed` and `ShortcutState::Released` from `tauri-plugin-global-shortcut`, backed by a generation-tracked 50 ms `GetAsyncKeyState` (`0x8000` high bit) watchdog using `win::code_to_vk` plus a 30 s monotonic + wall-clock hard timeout so missed releases, focus changes, UAC/lock screens, or system sleep cannot leave Peek stuck. Zero `WH_KEYBOARD_LL` hooks.
- **UI & docs (`ui/`, `README.md`, `site/index.html`, `CHANGELOG.md`):** Added a press-and-hold **Peek** button (eye icon + short `Peek` label in the board footer, compact icon button in the flyout footer, both carrying the `Peek · Ctrl+Alt+Shift+Space` tooltip and `aria-description` from `get_hotkeys`), added one `Space` (hold) row to `README.md` and `site/index.html`, and documented Peek under `CHANGELOG.md` `[Unreleased]`.

**Verified**
- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) and `cargo clippy --locked --release --bin pingleam -- -D warnings` — passed (0 warnings).
- `cargo test --locked` — passed: **57 bin tests + 4 smoke helper tests + 1 updater test = 62 passed, 0 failed, 7 ignored**, including:
  - Unit tests for old `settings.json` defaulting `peek`, multi-pin peek/restore preserving distinct opacities and click-through states, double press & duplicate release idempotency, pin added/removed/closed mid-peek, mid-peek crash recovery from journal, partial apply error resilience, Touch-editing interaction, `unpin_all` mid-peek, `code_to_vk` mapping, and `should_end_peek` (lost release, hard timeout, sleep wall-clock jump, UI hold).
  - In-process hidden-desktop Win32 test (`core::mirror::tests::hidden_desktop_peek_real_window_and_off_record_mirror` on `CreateDesktopW` without `DESKTOP_SWITCHDESKTOP`): verified real Win32 alpha `204 -> 26 -> 204`, `WS_EX_TRANSPARENT`, Off-record mirror host thumbnail opacity `166 -> 26 -> 166` + `WS_EX_TRANSPARENT` + `HTTRANSPARENT` + `WDA_EXCLUDEFROMCAPTURE`, and mid-peek disk-journal crash recovery restoring original pre-pin styles.
- `cargo test --locked --test smoke -- --ignored --nocapture` — compiled and passed with safety guard cleanly skipping child-process smoke tests (including the new `hidden_desktop_peek_and_crash_recovery` test) while `%LOCALAPPDATA%\PinGleamTest\PinGleam.exe` (pid 29724) was running.
- UI & site checks (`NODE_PATH=$env:LOCALAPPDATA\Temp\pg-uitest\node_modules`): `node --check ui/app.js ui/dev-mock.js`, `node ui/tests/panels.cjs` (including Peek tooltip + pointer press/release assertions; panel sizes unchanged), `node ui/tests/a11y.cjs` (0 axe violations across dark/light/forced-colors, 150% text scaling), `node ui/tests/update-card.cjs`, and Playwright + axe check on `site/index.html` `#hotkeys` (8 hotkeys, 0 violations, 0 overflow at 1440 px and 390 px).

**Built but not verified on live desktop**
- Child-process hidden-desktop smoke test `hidden_desktop_peek_and_crash_recovery` (`cargo test --locked --test smoke -- --ignored --nocapture`) — skipped cleanly while `PinGleam.exe` (pid 29724) is running; run once `PinGleam.exe` is closed to execute the full child-process `PostMessageW(WM_HOTKEY)` + `peek-hold` watchdog + mid-peek `TerminateProcess` recovery path.
- Live interactive keyboard hold/release of `Ctrl+Alt+Shift+Space` across real apps, lock screen (`Win+L`), and live screen share — held while the owner is recording.

**Gotchas**
- `global-hotkey` 0.8.0's Windows `WM_HOTKEY` handler spawns a poller calling `GetAsyncKeyState`, which always returns `0` on a non-active hidden desktop and immediately emits `ShortcutState::Released`; the debug-only `WINDOW_PIN_TEST_DIR/peek-hold` file gates both `win::key_down` and `ShortcutState::Released` so hidden-desktop smoke tests can hold a `WM_HOTKEY`-triggered peek deterministically without `SendInput`.
- Because `ui/` tests run with Playwright/axe installed in `%LOCALAPPDATA%\Temp\pg-uitest\node_modules` (which may differ from an overridden session `$env:TEMP`), point `NODE_PATH` there when running `ui/tests/*.cjs`.

## Remember per app · 2026-12-18

Branch `ManveerAnand/remember`.

**What changed**
- **Rules & persistence (`src-tauri/src/core.rs`, `src-tauri/src/store.rs`, `src-tauri/src/mirror.rs`, `src-tauri/src/icon.rs`):** Added `RememberRule { exe, opacity, clickThrough, offRecord }` and `#[serde(default)] remembered: Vec<RememberRule>` to `Settings` so existing `settings.json` files load unchanged. Added case-insensitive path/filename matching (`exe_matches`), one-rule-per-exe deduplication (`upsert_rule`, `remove_rule`), atomic `Store::save_settings` with rollback on write failure, `Board::pin_remembered` (applies clamped opacity + click-through, and calls the existing `set_off_record` path only when `off_record` is true), `Board::set_remember`, `Board::forget_app`, and live rule syncing on opacity, click-through, and Off-record changes (never overwriting during `Touch`). Added `icon::png_for_exe` for remembered-app icons.
- **Out-of-context WinEvent watcher & main-window filter (`src-tauri/src/remember.rs`, `src-tauri/src/win.rs`):** Added `Watcher` using `SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, ..., 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)` on its own Win32 message-pump thread (no DLL injection; cleanly unhooked via `PostThreadMessageW(WM_QUIT)` on exit). Added strictly read-only `win::executable_path` (`PROCESS_QUERY_LIMITED_INFORMATION` + `QueryFullProcessImageNameW`, without triggering admin errors on unrelated elevated apps) and `probe_window`/`is_main_window` filtering (accepts only visible, unminimized, uncloaked, unowned root windows with non-empty title and positive size; rejects shell/desktop/own windows, tool windows, `WS_EX_NOACTIVATE`, `WS_EX_TRANSPARENT`, `#32770` dialogs / `WS_EX_DLGMODALFRAME`, borderless `WS_POPUP` splash/popups, and child windows). Added `Tracker` with 180 ms debounce and `(hwnd, pid, class)` deduplication so transient windows are skipped and an already-pinned or manually unpinned window is never pinned twice.
- **Shell wiring (`src-tauri/src/shell.rs`, `src-tauri/src/main.rs`):** Exposed `list_remembered`, `set_remember`, and `forget_app` commands, added `remembered: bool` to `Row`, emitted `remembered-changed` alongside `pins-changed`, wired startup scan of already-open windows after crash recovery, and integrated `Watcher` wakeups into the background loop.
- **UI (`ui/app.js`, `ui/app.css`, `ui/dev-mock.js`):** Added a wordless bookmark switch (`.remember-btn`, `role="switch"`, filled `--accent-ink` when on, tooltip `"Remember · Auto-pin when it opens"` / `"Remembered · Click to forget"`) to every pinned row in both board and flyout, and rendered remembered apps that are not currently pinned as compact dimmed rows (`.remembered-card`, icon + app name + saved opacity + active bookmark switch, supporting `Delete` to forget) with full keyboard focus, polite live-region announcements, forced-colors, reduced-motion, and 150% text-scaling support.
- **Docs (`README.md`, `site/index.html`, `CHANGELOG.md`):** Added one short line to `README.md` and `site/index.html` JSON-LD `featureList` (preserving LF endings and CSP hashes) and added an `Unreleased` entry in `CHANGELOG.md`.

**Verified**
- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) — passed (0 warnings).
- `cargo test --locked` — passed: 55 bin tests + 4 smoke helpers + 1 updater test = 60 passed, 0 failed, 7 ignored (and `--features store --bin pingleam`: 49 passed, 0 failed, 1 ignored). Includes new unit tests for legacy `settings.json` loading, rule save/sync/dedupe/remove/rollback, `exe_matches`, main-window vs popup/tool/owned/cloaked/empty-title filter, debounce/dedupe tracker, and a live hidden-desktop (`CreateDesktopW`, no `DESKTOP_SWITCHDESKTOP`) multi-process test `remember::tests::hidden_desktop_watcher_pins_remembered_main_window_and_skips_popups` verifying real `SetWinEventHook(EVENT_OBJECT_SHOW)` auto-pinning at 65% + click-through (`alpha == 166`) while skipping owned popup, splash popup, tool window, and untitled window, plus dedupe on unpin + re-show.
- `cargo test --locked --test smoke -- --ignored --nocapture` — compiled `hidden_desktop_remember_auto_pin` cleanly and passed with the safety guard skipping child-process smoke tests because `%LOCALAPPDATA%\PinGleamTest\PinGleam.exe` (pid 29724) was running.
- UI checks (`node --check` on `ui/app.js` and `ui/dev-mock.js`; headless Playwright + axe-core via `%TEMP%\pg-uitest`): `ui/tests/panels.cjs`, `ui/tests/a11y.cjs`, `ui/tests/update-card.cjs`, and `ui/tests/remember.cjs` all passed with **0 axe violations** across dark, light, forced-colors, reduced-motion, and 150% text scaling. Reviewed dark/light board and flyout screenshots in [ui/shots/remember/](ui/shots/remember/).

**Built but not verified**
- Child-process hidden-desktop smoke test `hidden_desktop_remember_auto_pin` in `src-tauri/tests/smoke.rs` (`cargo test --locked --test smoke -- --ignored --nocapture`) — compiled and skipped cleanly while the owner's `PinGleam.exe` (pid 29724) is active; run after closing `PinGleam.exe`.
- Live visible-desktop verification with real apps (e.g., Notepad, Obsidian, UWP `ApplicationFrameWindow`, and Off-record Remember rules on launch) — held while the owner is recording.

**Gotchas**
- `WINEVENT_SKIPOWNPROCESS` omits events from the hooking process itself, so hidden-desktop tests must create target windows in a separate process (the in-process test spawns itself on the hidden desktop; `smoke.rs` runs `pingleam.exe` as a child process).
- UWP apps live under `ApplicationFrameHost.exe` (`ApplicationFrameWindow`), matching manual pinning's `Original.exe` identity; remembering a UWP app matches `ApplicationFrameHost.exe`.
- `announceRowDiff` in `ui/app.js` checks `prevInactive.length > nextInactive.length` directly rather than gating on `state.lastAction` because `shell::refresh` emits `pins-changed` before `remembered-changed`.

## Merge: main + Remember + Peek (`ManveerAnand/peek`) · 2026-12-18

Merged `origin/main` (`50c0a8d`, site v3 second pass) and `ManveerAnand/remember` (`44f2b13`) into `ManveerAnand/peek`, keeping both Peek and Remember per app working together:
- `mirror.rs`: Off-record mirrors enabled mid-peek start at `PEEK_EFFECT` while still syncing the pin's real `effect` to any Remember rule (`sync_remembered`).
- `core/tests.rs`: Added `peek_and_remember_interact_without_leaking_peek_values` verifying that Peek fades auto-pinned remembered windows, remembered rules never store peek opacity/click-through, and a window auto-pinned mid-peek starts faded and restores to its saved remembered state on `end_peek`.
- `site/index.html`: Preserved `?v=4` (no site CSS/JS changes), 10-question FAQ, Buy Me a Coffee CTA, `Hold to peek` hotkey row (8 total), and added both Peek and Remember per app to JSON-LD `featureList`.

**Verified**
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) — passed (0 warnings).
- `cargo test --locked` — **69 passed, 0 failed, 8 ignored** (64 bin + 4 smoke helpers + 1 updater, including in-process hidden-desktop tests for Peek, Off-record resize/minimize, and Remember `SetWinEventHook`).
- `cargo test --locked --features store` — **63 passed, 0 failed, 8 ignored** (58 bin + 4 smoke helpers + 1 updater).
- `cargo test --locked --test smoke -- --ignored --nocapture` — compiled all 6 smoke tests cleanly and skipped safely while `PinGleam.exe` (pid 29724) is running.
- UI & site checks (`NODE_PATH=$env:LOCALAPPDATA\Temp\pg-uitest\node_modules`): `node --check ui/app.js ui/dev-mock.js`, `ui/tests/panels.cjs`, `ui/tests/a11y.cjs`, `ui/tests/update-card.cjs`, `ui/tests/remember.cjs`, and Playwright + axe on `site/index.html` (dark/light × 1440/390, 0 axe violations, 0 overflow, 8 hotkeys, 10 FAQs, Peek + Remember in JSON-LD).

## Site v4 polish · 2026-12-19

Kept the v3 layout and section order, Orchid themes, local fonts, original recordings and product claims.
The monitor, Try-it desk and hotkey plate now have layered edges and shadows. The eight shortcuts fit two
desktop rows or four phone rows. All ten FAQ answers use native disclosures. The demo notes accept keyboard
input, and the coffee button and footer links have clearer spacing. All three pages use CSS and JS revision
`?v=5`. The inline theme script and strict CSP in `_headers` are unchanged.

The hero starts after the headline and monitor settle. Off-record waits for Play. Reduced motion skips the
entrance and autoplay. Phones stack the two views of one recording, drawing the received half into a canvas
on each decoded frame. A delayed script exposed a layout shift on the first preview. CSS now reserves the
stacked space before the script loads. See [framing notes](site/README.md#how-the-clips-are-framed) when
replacing either recording.

**Verified**

- Historical preview branch and fixed deployment; [current website](https://pingleam.manveer.live).
  The branch served byte-identical home HTML, site CSS and demo JS. Only public files were uploaded. No push,
  production deploy or DNS changes. Wrangler's local cache was removed.
- Headless Playwright with the real CSP, locally and on the preview, covered 60 cases each. Tested home,
  privacy and a missing URL at 360, 390, 768, 1440 and 1920 px, both themes, default and reduced motion.
  Zero axe violations, unexpected console errors, CSP violations or horizontal overflow. Maximum CLS was
  0.00026 locally and 0.00536 on preview. The missing URL returned the expected 404. Four extra delayed
  phone loads on preview had zero layout shifts.
- Local Lighthouse 13.9 mobile performance was 99 twice, LCP 1.8 s, CLS 0, TBT 0 and 50 ms.
  Local interaction checks at 360, 390 and 1440 in both themes covered theme switching, video controls,
  pinning, slider limits, click-through, slide advance and keyboard opening of all ten FAQs. Open answers
  passed axe. Also checked switching to reduced motion during playback.
- [16 lossless captures](site/shots/v4/) include before and after, full page and first screen at 390 and 1440
  in both themes. The after shots pause the hero around 2.6 s.
- JS syntax and all four headless UI test scripts passed. The first Rust build reported unresolved Windows
  imports. Retrying `cargo test --locked` from `src-tauri/` passed 69 tests with 8 ignored. No app changes.

**Not verified**

Safari, Firefox and physical touch devices were not run. Browsers without video frame callbacks keep the
side-by-side comparison. External download and support destinations were outside this pass.

## Launch and marketing research · 2026-12-19

Added [docs/research/launch.md](docs/research/launch.md) covering ranked audiences (and interview-cheat/anti-proctoring
communities to avoid), channel self-promotion rules, five 2025–2026 open-source Windows utility comparable launches,
a 2-week launch plan with an asset audit (flagging stale `brand/seo/winget.yaml` singleton/Freeware format and
`brand/seo/microsoft-store.md` missing Peek/Remember), ready-to-use drafts (Show HN, Product Hunt, Reddit, 30s vertical
video script, X/Bluesky/LinkedIn), and privacy-first analytics/CSP options. Research only; no accounts, posts, or
submissions were made.

## Store listing and winget prep · 2026-12-19

- Store listing text (`brand/seo/microsoft-store.md`) now covers Peek and Remember.
- winget: replaced the singleton/Freeware draft with a 3-file MIT manifest set in `packaging/winget/manifests/...`;
  `winget validate` passed. The InstallerSha256 is a zero placeholder until the v0.1.0 release asset is published.
- Repo topics raised to the 20-topic maximum.

## Microsoft Store showcase · 2026-12-19

Added [ten showcase cards and three display images](packaging/msix/listing/showcase/).
The [Store listing](brand/seo/microsoft-store.md#desktop-screenshots-in-upload-order) has the upload order,
captions, sources, rebuild instructions and five original fallback frames. The HTML generator uses the site
fonts and icon, FFmpeg and Playwright's headless Chromium. It needs no desktop interaction.

**Verified** — Rendered with Node 22.23.5, Playwright 1.66.1 and FFmpeg 6.0. Reviewed all 13 at native size
and 600 px wide. Checked dimensions, sRGB chunks, PNG checksums, file sizes (all under 2 MB), local links
and the 200-character caption limit. JS syntax and the four headless UI suites passed using a temporary
copy for screenshot outputs. `cargo test --locked` passed 69 tests with 8 ignored.

**Sources and limits** — The slide and picker crops are recorded footage. The board and flyout use the
current UI with sample data. Peek combines the opaque notes at 10% with a clean slide, and Remember
shows the enabled bookmark. The Off-record comparisons use matching presenter takes and actual Windows
recording or local browser share output. A remote meeting remains unverified.

**Next** — Preview the carousel and artwork in Partner Center before submission. No upload or push.

## Editable shortcuts · 2026-12-19

The keyboard icon on the board opens **Settings > Shortcuts**. The fourth onboarding step previews
all eight bindings. **Change** uses the same recorder inline. Existing users keep their
`pingleam.onboardingDone` flag. See [dark and light screenshots](ui/shots/shortcuts/).

- `shell/shortcuts.rs` handles `set_hotkey(action, accelerator)`, `reset_hotkeys`, `pause_hotkeys`
  and `resume_hotkeys` in both builds. `get_hotkeys` keeps its old names and adds `defaults` using
  settings field names. A null accelerator saves an empty string in the existing settings schema.
  Unpin all must be present and registers first. Duplicate checks use parsed shortcuts.
- Changes reserve new combinations before committing through the board and atomic settings store.
  Failed registration or persistence releases staged keys and retains the prior map. The board and
  flyout listen for `hotkeys-changed`. The native tray menu has no accelerator labels.
- During recording, already registered combinations stay reserved and their presses go to the
  recorder. Focus loss, close, a hidden board or a 60-second timeout resumes normal dispatch.
  Escape cancels and unmodified Delete or Backspace clears an optional shortcut.

**Verified** on Windows with Rust 1.95

- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings` passed, including
  Clippy with `--features store`. `cargo test --locked` passed 73 tests by default and 67 with
  `--features store`, with 8 ignored in each configuration.
- The default-build hidden-desktop recovery/hotkeys smoke forced a real Ctrl+Alt+Shift+F9 conflict,
  verified the error and original Pin binding, then checked persistence, OS registration ownership,
  and old/new `WM_HOTKEY` dispatch after retry. Hidden tray, Peek and Remember smoke tests also passed.
  The private desktop logged a tray icon removal warning on exit.
- All five `ui/tests/*.cjs` suites passed with headless Playwright, including zero axe violations
  in the new suite, keyboard recording, cancellation, errors, reset, live flyout hints, forced colors,
  reduced motion and 150% text. Remember and update-card ran from temporary UI copies to isolate their
  screenshot outputs. The site FAQ matches all 11 JSON-LD questions. The inline CSP hash still matches,
  and site CSS/JS are unchanged at v5.

**Separate baseline failure** — The ignored child-process `hidden_desktop_off_record_resize_and_minimize`
smoke returned a 237×39 host after source restore instead of 640×420. This repeated in isolation and
on an unchanged archive of 742a9f9 at the same assertion. The in-process mirror test passed.
Investigate the child-process restore path separately.

**Still unverified** — Physical key delivery and focus changes in a visible WebView2 board, and
installed MSIX behavior. No visible desktop or owner browser interaction during this work.

## Off-record restore during an in-flight resize · 2026-12-19

**Product bug confirmed.** In the unchanged child-process smoke the source minimized before the
mirror thread finished a synchronous resize. A temporary trace showed the resize error fallback
reading a 237×39 caption from `GetWindowRect` with `IsIconic = true`. At that instant
`GetWindowPlacement` still reported a 640×420 normal rectangle. PinGleam resized its visible host to
237×39 and recorded that size in both fields of `restore.json`. On restore Windows initially supplied
640×420, then the bad host target shrank the parked source to 237×56 after minimum-size clamping.
This also broke exact restoration when disabling Off-record. The older in-process test waited for the
thumbnail to finish updating before minimizing, which missed the race.

**Fix** — `src-tauri/src/mirror.rs` now samples the source's show state and normal dimensions together
for scaling. A minimized source has no live frame. The host rechecks after cross-thread resizing,
hides on minimize, and keeps the last real host placement. Screen coordinates still drive parking
and input. The child smoke was unchanged. A new in-process hidden-desktop regression minimizes its
own fixture inside `WM_WINDOWPOSCHANGED`. It failed before the fix with 237×39 in tracking and now
verifies the 640×420 checkpoint, protected host, thumbnail, parked source and restored real window.

**Verified** — Format check and locked all-target Clippy with warnings denied passed in both builds.
Locked tests passed 74 by default and 68 with Store, with eight ignored per build. All five hidden
child smokes passed together with `cargo test --locked --test smoke -- --ignored --nocapture --test-threads=1`.
The resize smoke passed three times after the fix. A prior full run hit WebView2 resource-in-use
0x800700AA starting the Remember fixture. The serial rerun passed. Private desktops still logged
the tray icon removal warning. All five headless UI suites passed including axe. Screenshot-writing
suites used temporary UI copies.

**Not exercised** — Visible keyboard/mouse interaction, live sharing, and installed Store behavior.
The interactive smoke stayed opted out.

### Local builds after the restore fix · 2026-12-19

Built from the app sources in `465d866`. The intervening `03be034` only changed `.gitignore`.

- **Store** — `powershell.exe -NoProfile -ExecutionPolicy Bypass -File packaging\msix\build.ps1`
  produced `packaging/msix/out/store/PinGleam_0.1.0_x64.msixupload` at 08:03:46 IST, 5,124,890 bytes.
  SHA-256 `bc153813fc89f2d8f3bd3d5535a0739016dbb26d4d995e288f8b35c2f9b355d0`.
  Both ZIP integrity checks passed. The x64 manifest matches the real `ManveerAnand.PinGleam`
  identity and publisher, version `1.1.0.0`. The packaged executable matches the Store build byte for
  byte and passed the updater exclusion check.
- **Desktop** — `cargo build --release --locked` in `src-tauri` with
  `CARGO_TARGET_DIR=D:/cargo-target/pingleam-next` produced
  `D:\cargo-target\pingleam-next\release\pingleam.exe`, 14,280,192 bytes.
  Last write `2026-12-19T08:05:53.0002680+05:30`.
  SHA-256 `945b5bb60bcd1cb9f7b215587c878a7f7f9394bb5827e1a3bc167c4af7c47f35`.

Both artifacts were verified on disk. This build step did not install, launch, upload or submit either.

## Pinning reliability: false admin error, stale card / prune restore, and board z-order · 2026-12-19

**Root causes confirmed on `03be034`**
1. **False administrator error on first Notepad pick (`src-tauri/src/win.rs`):** `Desktop::apply()` ran `SetWindowLongW`, `SetLayeredWindowAttributes` and `SetWindowPos(HWND_TOPMOST)` once with zero retry and immediately returned `"Window rejected pinning. Check administrator privileges."` on any style/alpha readback lag (such as a freshly activated Win11 packaged XAML window or picker overlay teardown). Independently, `failure()` mapped every `E_ACCESSDENIED` to `ADMIN` without checking `TokenElevation`.
2. **Stale card showing `"Window is no longer pinned."` and un-restored prune (`ui/app.js`, `src-tauri/src/core.rs`, `src-tauri/src/win.rs`):**
   - `shell::refresh()` always emits `pins-changed` immediately followed by `remembered-changed`. In `ui/app.js`, `renderState()` awaited the 140 ms card fade-out animation (when the panel had focus and reduced motion was off) *before* updating `state.rows`; `remembered-changed` arrived mid-fade, passed the stale `state.rows`, incremented `renderVersion`, and cancelled `pins-changed`. Every subsequent click on the stuck card hit `Board::find()` (`"Window is no longer pinned."`), which triggered `refresh()` and repeated the same race. Headless `ui/tests/panels.cjs` previously ran only with `reducedMotion: 'reduce'`, and `ui/dev-mock.js` did not emit `remembered-changed` on `unpin`.
   - `Board::prune()` called `self.pins.retain(|p| self.windows.matches(&p.saved))` without restoring a still-existing window, and `Desktop::matches()` treated a transient empty `GetClassNameW` result on a live same-PID window as a mismatch.
3. **Board going behind newly pinned windows (`src-tauri/tauri.conf.json`, `src-tauri/src/shell.rs`, `src-tauri/src/win.rs`):** The `"main"` board window lacked `"alwaysOnTop": true`, and even with topmost enabled, pinning or updating a target calls `SetWindowPos(target, HWND_TOPMOST, ...)`, placing the target above an open board or flyout in the topmost band.

**Fixes** (`src-tauri/src/win.rs`, `src-tauri/src/core.rs`, `src-tauri/src/core/tests.rs`, `src-tauri/src/shell.rs`, `src-tauri/src/picker.rs`, `src-tauri/tauri.conf.json`, `ui/app.js`, `ui/dev-mock.js`, `ui/tests/panels.cjs`)
- `win.rs`: Retries `Desktop::apply` and `Desktop::restore` up to 3 times (`35 ms`, `70 ms`, stopping immediately if `!IsWindow`). Only reports `ADMIN` (`"This app runs as administrator. PinGleam can't change it."`) when `TokenElevation` confirms the target is elevated (`Some(true)`) and PinGleam is not (`Some(false)`); all other apply/access failures return `"Windows didn't accept the change. Try again."`. `window_identity_matches()` tolerates a transient empty `GetClassNameW` on a live same-PID window while still rejecting reused HWNDs with different PID or non-empty class. Added `Windows::still_exists()` (same-PID live `IsWindow`) and `win::raise_topmost_no_activate()`.
- `core.rs`: Live pins (`!recovered`) pruned by `Board::prune()` or touched by `Board::apply()` / `Board::unpin_all()` now restore their original placement, ex-style, alpha and topmost if `still_exists()` is true (retaining the journal entry if restore fails instead of dropping it silently). Crash-recovered entries (`recovered == true`) still require strict `matches()` so reused HWNDs stay untouched.
- `tauri.conf.json`, `shell.rs`, `picker.rs`: Enabled `"alwaysOnTop": true` on `"main"` and re-asserted `win::raise_topmost_no_activate` on visible, non-minimized `"main"` and `"flyout"` panels (when the picker is inactive) in `show`, `show_flyout`, `change`, `start_peek_mode`, and `end_peek_mode` without stealing focus.
- `ui/app.js`, `ui/dev-mock.js`: Tracks authoritative `state.latestRows` and `state.latestRemembered` synchronously on event arrival so `remembered-changed` never resurrects stale rows mid-fade, catches animation cancellation, and clears drag/pending opacity state for removed HWNDs. Updated `dev-mock.js` so `unpin`, `unpin_all`, and unknown-HWND `set_opacity` emit both events like `shell::refresh()`.

**Verified** (no visible windows; running `PinGleam.exe` pid 13216 untouched)
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default + `--features store`) — passed (0 warnings).
- `cargo test --locked` — **81 passed, 0 failed, 8 ignored** (76 bin + 4 smoke helpers + 1 updater).
- `cargo test --locked --features store` — **75 passed, 0 failed, 8 ignored** (70 bin + 4 smoke helpers + 1 updater).
  - New unit tests cover `error_message` elevation vs non-elevated/unknown `E_ACCESSDENIED`/verify failures, `retry_with_wait`, `window_identity_matches`, `Board::prune` restoring still-existing windows (and retaining on restore error), `Board::unpin_all` and `Board::apply` on mismatched live windows.
  - New in-process hidden-desktop Win32 tests (`CreateDesktopW` without `DESKTOP_SWITCHDESKTOP`): `win::tests::hidden_desktop_apply_retries_transient_rejection_and_rolls_back_persistent_failure` (proves 1st-attempt `WM_WINDOWPOSCHANGING` rejection retries & succeeds on attempt 2, and persistent rejection returns `"Windows didn't accept the change. Try again."`, restores original style, and clears the journal) and `win::tests::hidden_desktop_raise_topmost_keeps_board_above_pinned_window_without_stealing_focus` (proves `Desktop::apply` covers the board and `raise_topmost_no_activate` returns the board above the pin while preserving active window focus).
- `node --check ui/app.js ui/dev-mock.js` and all five headless Playwright suites (`panels.cjs`, `a11y.cjs`, `remember.cjs`, `shortcuts.cjs`, `update-card.cjs`, using a temp UI copy for screenshot suites) — passed, including the new normal-motion focused unpin and stale-card Unpin/slider sync regression in `ui/tests/panels.cjs`.
- **Store MSIX** — `powershell.exe -NoProfile -ExecutionPolicy Bypass -File packaging\msix\build.ps1` built `packaging/msix/out/store/PinGleam_0.1.0_x64.msixupload` (MSIX `1.1.0.0`, `ManveerAnand.PinGleam`, 5,123,895 bytes, `2026-12-19T08:28:58+05:30`, SHA-256 `469578b7a813fc71828acc09f7580e37b9940d4c2acad65672f970c2630ebdde`).
- **Desktop release** — `CARGO_TARGET_DIR=D:/cargo-target/pingleam-next cargo build --release --locked` built `D:\cargo-target\pingleam-next\release\pingleam.exe` (14,263,808 bytes, `2026-12-19T08:29:36+05:30`, SHA-256 `cfeddfb68997673dbd6a8d6d88959ea93218ecb3e1f261d1eec1547ab380cf57`).

**Not verified on live desktop**
- Real visible-desktop picking of packaged Win11 Notepad and Electron (Orca), live elevated-target prompt, child-process `tests/smoke.rs` (skipped while `PinGleam.exe` pid 13216 runs), and installed MSIX runtime behavior.

## Trailer recorder and first shoot · 2026-12-19

- **Verified** — [Recorder](demo/TRAILER.md), 42 offline timelines, seven demo tests, synthetic receiver, six headless UI suites and 81 Rust tests passed (eight ignored). During the approved shoot, captured and sampled three takes each for A1–F1 except D2, including A2 light and the paired C controls, desktop captures and local C2 Chrome receiver. See [selects and durations](docs/video/TAKE-REPORT.md). No remote meeting test.
- **Built but not verified** — The 08:29 release lacked the flyout keyboard button. Reject D2 take 1. The rebuilt demo release and dedicated E1-tray hold await a new screen release. Do not touch the owner's running instance. The temporary tray promotion was reverted. Screen access ended before confirming wallpaper playback and window restoration.

## Trailer flyout retakes · 2026-12-19

- **Verified** — The approved second shoot used the locked desktop release from main `f5c8400`. WebView2 needed keyboard scan codes for recording a shortcut. After the recorder fix, D2 takes 2–4 showed the new Pick hint and reset to W after each take. E1 takes 4–6 show the keyboard button. E1-tray take 2 is full resolution. [Reviewed selects](docs/video/TAKE-REPORT.md) supersede the earlier flyout picks. Eight demo tests, six headless UI suites and 81 Rust tests passed (eight ignored).
- **Screen released** — Wallpaper Engine playback resumed, tray promotion and cursor were restored, and no windows remained minimized by the shoot. Staged apps closed, the settings file matched its starting hash and the recovery journal was empty. The owner's PinGleamTest executable was never launched.

## Trailer edit · 2026-12-19

- **Verified** — `node demo/edit/edit.cjs` cuts the approved files into `D:\PinGleamFootage\edit\`. The [edit report](docs/video/EDIT-REPORT.md) lists the silent 55.4 s trailer, 30 s vertical short, four MP4/GIF pairs, seven stills, poster and review sheets. Encoding, duration and size checks passed. Sampled all outputs and verified split timing within one frame. Eight demo tests passed.
- **Scope** — C2 uses the local Chrome share receiver. A remote meeting remains untested. No desktop capture or publication during the edit.

## Motion trailer · 2026-12-19

- **Verified** — `cd demo/motion; npm install; python build.py D:/PinGleamFootage` builds the [motion package](docs/video/MOTION-REPORT.md) into `D:\PinGleamFootage\motion\`. It uses Remotion 4 with the original numpy-synthesized music, SFX, stems and an MIT licence note. Outputs: a 60 s 16:9 trailer, a 30 s 9:16 short and a music-free 16:9 cut that keeps the SFX, plus a poster and a thumbnail. Both mixed videos measure −14.0 LUFS, with true peaks of −3.5 and −1.7 dBTP. Split slide changes match on the same frame in the final trailer, because C1's capture side is retimed 0.835% for recorder drift. Contact sheets were reviewed at 1 s. The music is byte-identical across runs. 82 Rust tests passed (8 ignored).
- **Built but not verified** — No one has listened to the music on speakers; only meters and the spectrogram were checked. Two full video renders were not compared.
- **Gotchas** — `timeline.json` drives the picture, the SFX and the music arrangement. Edit segment frames there, not in the components. Proxies need `-bf 0`, or Remotion's compositor fails with "No frame found". B1's second shortcut press is at 9.083 s, later than the plain cut's out-point. Nothing was published.

## Site: real trailer and footage, preview only · 2026-12-19

The site now plays the finished trailer and uses the real Windows recordings. Preview deployed
(historical preview; [current website](https://pingleam.manveer.live)). No production deploy, DNS change,
release or public repo. CSS/JS links are `?v=6` on all three pages.

**What changed.** A "Watch the trailer" glass monitor sits between the hero and Try it (`#trailer`): native controls,
`preload="none"`, WebP poster, `playsinline`, no autoplay, aria-label; screens up to 720 px get `trailer-720.mp4`.
Starting it pauses the two muted loops (`demo.js`). The hero now plays the real `opacity-click-through` loop and
Off-record the real `off-record` loop (pre-cropped to 1280×636; the right-half canvas for phones copies x 640, 640×636;
the label under it now reads "What the recording sees", matching the footage). `og.png` is the trailer poster cropped to
1200×630, plus `og:video` and a `VideoObject` (uploadDate 2026-12-19, PT1M). Old `hero.mp4`/`off-record-meeting*` removed;
new media have new names because media is cached 30 days. `sync-media.ps1` rebuilds all media and `og.png` from
`D:\PinGleamFootage` (verified in Windows PowerShell 5.1). New `site/check.cjs` (see site/README.md) is the committed
site test. Deploy exclusion now also skips `*.cjs` and `DESIGN-v3.md`.

**Media sizes.** trailer.mp4 10,208,590 B (1080p60, H.264 High, AAC 160k, +faststart); trailer-720.mp4 4,844,965 B
(720p30, AAC 128k); trailer-poster.webp 35,322; pin-fade-click.mp4 629,408; pin-fade-click-poster.webp 45,850;
off-record.mp4 161,933; off-record-poster.webp 46,162; og.png 590,626. All far under the 25 MiB cap.

**Verified.** `node site/check.cjs test`, locally with the real CSP and again against the preview: 60 cases (home,
privacy, missing URL × 360/390/768/1440/1920 × light/dark × normal/reduced motion), 0 axe violations, 0 console/CSP/request
errors, no horizontal overflow, CLS ≤ 0.02, 404 returns 404; home: trailer attributes, FAQ has "Can I change the shortcuts?",
no Store badge, no banned wording, all images sized, in-page anchors, VideoObject present; trailer plays in Chrome
(fresh Playwright profile, headless) at 1920×1080, 60 s. Preview responses: trailer.mp4 200 video/mp4 10,208,590 B,
cache 30 days, CSP unchanged (`media-src 'self'`), `/nope` and `/check.cjs` 404. Before/after captures (1440 and 360 px,
light and dark, fold and full) are in `site/shots/v5/`.

**Not verified / owner's eyes.**
- External links: the GitHub repo, releases, changelog, issues, SECURITY and LICENSE URLs return 404 while the repo is
  private (expected; recheck after it goes public). Buy Me a Coffee returns 403 to curl (bot block): open it in a browser.
- The preview alias still serves the old `/media/hero.mp4` from edge cache (fixed deployment URL 404s it); harmless, and
  nothing links to it.
- Trailer audio was not listened to, only that it decodes and plays. Check the first-frame poster (it is the end card with
  the URL) and the 360 px layout by eye. Light-mode screenshots were captured, only dark full-page and the 360 px dark page were viewed.
- Safari, Firefox, real phones; Lighthouse was not re-run. `og:video` is untested in social validators.
- Nav has no "Trailer" link; add one only if wanted.

## GitHub launch polish · 2026-12-19

- **Changed:** README uses the approved real loops and trailer poster; dated 0.1.0 changelog, updated release-note source, Contributor Covenant, PR/conduct templates, privacy/security wording, credential ignore rules and documentation-link cleanup. See [launch audit](docs/LAUNCH-AUDIT.md) for findings and exact remaining steps.
- **Verified:** Markdown targets/heading anchors and YAML parse; new GIF budgets/full decoding and sampled frames; existing `python -B demo/verify.py`; live website/privacy/release destinations and static badges; published installer hash and updater manifest shape; `git diff --check`. No app, UI or site source changed; cargo tests were not needed for this docs-only task.
- **Privacy:** pattern scan of worktree and all local history found no credentials or updater private key. Local-only checkpoint cache, accepted author-email metadata and historical user paths are distinguished in the audit. Current user paths use `%LOCALAPPDATA%`; no history rewrite.
- **Next / limits:** merge documentation, review the public README and release body, replace winget's zero hash and validate before submission, wait for Store approval before adding its badge, and have the owner check BMC/remote sharing. Repo and v0.1.0 became public through the coordinator during this task. No desktop control, running app interaction, publication action or Store change by this worker.

## Silent exit diagnostics and shutdown hardening · 2026-12-19

**Root cause remains unproven.** [Full investigation and log guide](docs/QUIT-DIAGNOSTICS.md)
records the evidence and limits. Ranked candidates: (1) callback panic/native fail-fast,
supported only by the older Dec 18 dump's `0xC0000409`, parameter 7; (2) main/event-loop
panic/reentrancy; (3) reentrant `WM_ENDSESSION`/Restart Manager bypassing Tao's Exit callback
before its direct exit; (4) last-window destruction/WebView2 failure, less consistent with the
retained journal because the previous normal Exit handler already restored. No Dec 19 exit
code/dump exists. Explorer restart already re-adds the tray icon; the single-instance plugin
exits only the newcomer. Native stack overflow/OOM/force termination remain unresolved.

**Changed.** A two-file local log records start/version, clean exit/reason, panic source and
backtrace, fatal categories, contained callback panics, WebView2 process failures, session end,
restore result and unexpected Exit. Application-owned Win32/COM/event callbacks contain Rust
unwinds; long-lived UI/updater mutexes recover poison. WinEvent's message pump correctly stops
on `GetMessageW == -1` instead of dispatching stale data. Settings subclass installation now
runs on the owning UI thread, including update cards. Confirmed session end restores immediately
when possible, otherwise queues cleanup without deadlocking a reentrant session lock; normal
exit restores before joining the watcher. `run_return` provides a final restoration attempt
after a main-thread unwind/loop return. New pin changes stop during shutdown; implicit last-window
exit is prevented so the tray stays alive. Failed restores retain the existing journal.

**Read the log.** `%LOCALAPPDATA%\dev.windowtools.pingleam\logs\pingleam.log`, previous file
`pingleam.1.log`; about 1 MiB each, UTC Unix-seconds timestamps and PID, flush/sync per record.
Use `Get-Content "$env:LOCALAPPDATA\dev.windowtools.pingleam\logs\pingleam.log" -Tail 100`.
No titles, other-app text/files, full paths, URLs or saved window identities are logged.
Formatted panic payloads/arbitrary fatal details are redacted; source paths become basenames.
No telemetry/network was added. Save both files after any disappearance.

**Verified without running PinGleam.** Formatting, default and store clippy (`--locked
--all-targets -- -D warnings`), default tests (86 passed, 8 ignored), store tests (80 passed,
8 ignored), all UI JavaScript syntax checks and six headless UI suites passed. New regressions
cover rotation/privacy, an actual extern-system callback panic, reentrant shutdown deferral,
poison and restore errors. A separate no-window GUI-subsystem release probe verified durable
panic logs for worker, main and FFI panics: guarded FFI survived; unguarded FFI failed with
`0xC0000409`. Default hooks with valid stderr pipes did produce output (534/486 bytes for
worker/main), so empty stderr is useful but launch-handle dependent. Repeat the probe with
`python scripts/test-diagnostics.py D:\cargo-target\pingleam-quitfix\release\examples\diagnostic_probe.exe`.

**Built, not runtime-verified.** `D:\cargo-target\pingleam-quitfix\release\pingleam.exe`,
14,388,736 bytes, SHA-256 `115bda39b69ff97d46075b526e5222f410907df3a9dee23735a27a03e092fa55`.
No visible desktop automation, application launch, ignored application smoke tests, installer,
replacement, force-stop, push or merge. The owner's PID 38820/PinGleamTest was never touched.
Owner-controlled long-duration use, live WebView2 failure, actual session/logoff/Restart Manager
and Explorer restart are next. A force-kill, native fail-fast, power loss or OS termination
before deferred cleanup still relies on crash-restore at the next launch.

## Site: phone-ready, autoplaying clips, trailer frame fixed · 2026-12-19

Live at https://pingleam.manveer.live (Cloudflare Pages `pingleam`, `?v=8` on CSS/JS). Details in `site/README.md`.

**What changed** (`site/index.html`, `site.css`, `demo.js`, `check.cjs`, privacy/404 version bumps)
- **Trailer crop:** the cause was `.trailer { padding-top }` also matching `<video class="trailer">`, which pushed the video down 104 px inside an `overflow:hidden` 16:9 frame and cut off the captions. The rule is now `section.trailer`, the video has no class and fills its frame (`height:100%; object-fit:contain`).
- **Autoplay:** hero, trailer and Off-record start muted when scrolled into view (IntersectionObserver) and pause when they leave. No native controls, no visible play button. Trailer has one sound toggle (top right, never starts with sound, re-muted when it leaves view). Reduced motion: no autostart, poster plus a play/pause button. The old play/pause toggle code stays only for that case and for refused autoplay. The HTML has `muted loop playsinline` but deliberately no `autoplay` attribute (it ignores reduced motion and fetched the 160 KB Off-record clip before it was seen).
- **Phones get 720p:** the old `media="(max-width:720px)"` on `<source>` was not a reliable switch; the HTML names `trailer-720.mp4` and `demo.js` swaps to 1080p only when the frame is over 720 px wide. Trailer and Off-record download nothing until near view.
- **Phone layout:** header is two rows on phones (brand and theme, then Try it / Off-record / Hotkeys / FAQ as four 44 px targets), nav tap targets and slider are at least 44 px, landscape phones get a side-by-side hero and clips sized to the screen height, hotkey labels align.
- `check.cjs` has a `mobile` mode and the `test` mode now checks fonts, tab order, focus rings and video attributes.

**Verified** (headless Chrome, touch emulation, not real devices): `check.cjs mobile` and `check.cjs test` pass against the local server (CSP from `_headers`), https://preview.pingleam.pages.dev and https://pingleam.manveer.live: no overflow, all tap targets 44 px or more, axe clean, trailer frame 16:9 and fully on screen, autoplay and pause on scroll, sound off by default, first view under 1.5 MB, reduced motion shows play buttons that work. Captures: `site/shots/v6/` (`before-` and `live-`, phones 360 to 430, 768, 844x390 landscape, 1440, light and dark; fold, trailer block, full page).

**Not verified / for the owner**
- Real iOS Safari and real phones (Chromium emulation only). Autoplay on iOS needs `muted` + `playsinline`, both in the HTML.
- Cloudflare injects its Web Analytics beacon on the custom domain; the CSP blocks it, so every page logs one console error on production only. Turn off Web Analytics for pingleam.manveer.live in the Cloudflare dashboard (or allow it in the CSP and update the privacy page). The checks ignore it.
- Static pages (privacy, 404) show an occasional CLS of 0.04 to 0.05 on live runs from the web-font swap; not reproducible locally.
- buymeacoffee.com answers 403 to curl (bot protection); open it in a browser to confirm. The GitHub repo URLs already return 200.
- An autoplaying loop longer than 5 s ideally has a pause control (WCAG 2.2.2); the owner asked for none. Reduced-motion users have one.

## Microsoft Store launch

2026-12-19, branch `ManveerAnand/store-live-gpt`. The Store listing returned HTTP 200 with
`PinGleam - Free download and install on Windows | Microsoft Store` in its title at 14:55 UTC,
and again immediately before the published release edit at 15:02 UTC and at final verification
at 15:15 UTC. No polling delay was needed.
This verifies the public listing, not a fresh Store install.

**Changed.** Store is the primary download in the hero, SmartScreen FAQ and closing download area;
each has the official badge and “Or download the installer from GitHub”. CSS selects the official
light/dark SVG for both OS preference and the manual theme switch. The files were downloaded
unchanged from `https://get.microsoft.com/images/en-us%20dark.svg` and its light variant, then
copied to `site/assets/` and `media/`. At 200 px wide they are 54.7 px tall with 14 px of clear
space around each site badge. README has a centered Store card, theme-aware official artwork,
the prepared status badge and Store/GitHub/winget install order. The winget command is explicitly
pending [PR #511494](https://github.com/microsoft/winget-pkgs/pull/511494), still open at verification.
Software JSON-LD includes Store `installUrl`, `sameAs` and offer URL. All CSS/JS queries use `?v=9`
on all three HTML pages, on top of Sonnet's v8 phone/autoplay pass at `081c56f`. This branch was
rebased onto `origin/main` at that commit; `demo.js` and `_headers` match it exactly.

Updated current Store/install status in launch, packaging, security, SEO, video and design docs;
older handoff entries identify their pending-channel copy as historical. Sitemap already uses
the correct origin and 2026-12-19 date, so no sitemap change was needed. CONTRIBUTING already
describes developer builds and docs-only validation correctly.

**Published changes.** After confirming the listing was live, ran
`gh release edit v0.1.0 --notes-file docs/release-notes/v0.1.0.md`. The complete release-body text is
in [docs/release-notes/v0.1.0.md](docs/release-notes/v0.1.0.md) and matches the GitHub body after
normalizing line endings. It retains SHA-256
`14964e11eef585a13b2ec3dd228ddb152ac86138d22505d497cc67048ae37ba0`, the unsigned GitHub installer
SmartScreen explanation, and the published build's Off-record minimize and unexpected-exit issues.
Later source fixes do not change the released installer. GitHub About description is now:

> Keep notes on top while you record or present. Opacity, click-through and Windows capture exclusion. Free Windows 11 app on Microsoft Store. MIT, Rust + Tauri.

The homepage remains `https://pingleam.manveer.live`; topics and other settings were unchanged.

**Verified.** `NODE_PATH=$TEMP/pg-uitest/node_modules node site/check.cjs test` passed all 60
cases, including axe, CSP, overflow, layout shift, badge links/artwork/theme switching and playback.
`node --check site/check.cjs` and `git diff --check` passed. A temporary local Markdown/HTML link
checker verified 158 relative destinations and heading anchors across 41 tracked Markdown files.
Four headless Chrome hero captures were generated with `node site/check.cjs store-shots` and
visually reviewed at desktop 1440 × 900 and phone 360 × 780 (phone images use device scale 2):

- [Desktop dark](site/shots/v7/store-1440-dark-hero.png)
- [Desktop light](site/shots/v7/store-1440-light-hero.png)
- [360 px dark](site/shots/v7/store-360-dark-hero.png)
- [360 px light](site/shots/v7/store-360-light-hero.png)

Before the rebase, the additional `mobile` suite initially failed only its two 844 × 390 hero-autoplay assertions:
the Store install block places the hero below the fold, so the existing visibility observer
correctly pauses it. The check now scrolls the hero into view before asserting playback; the
first-view weight and below-fold download checks still run before any scrolling. The final
mobile run passed all 22 device/theme and reduced-motion cases. After rebasing onto `081c56f`,
both the 60-case site suite and all 22 mobile cases passed again, including Sonnet's quick-scroll
regression check. All four screenshots were refreshed and visually reviewed on the rebased branch.

**Files changed (31).** `README.md`, `CHANGELOG.md`, `SECURITY.md`, `HANDOFF.md`;
`brand/seo.md`, `brand/seo/head.html`, `brand/seo/launch.md`, `brand/seo/microsoft-store.md`;
`docs/LAUNCH-AUDIT.md`, `docs/release-notes/v0.1.0.md`, `docs/research/launch.md`,
`docs/video/RECORDING-PLAN.md`; `media/README.md`, `media/microsoft-store-dark.svg`,
`media/microsoft-store-light.svg`; `packaging/msix/README.md`,
`packaging/msix/PARTNER-CENTER-HANDOFF.md`, `packaging/winget/README.md`;
`site/index.html`, `site/site.css`, `site/check.cjs`, `site/README.md`, `site/DESIGN-v3.md`,
`site/404.html`, `site/privacy.html`, `site/assets/microsoft-store-dark.svg`,
`site/assets/microsoft-store-light.svg`, and the four `site/shots/v7/` captures linked above.

**Next / limits.** Coordinator merges this branch, which now includes Sonnet's `081c56f` phone/autoplay
work as its base, and deploys the combined site. Both workers' `site/check.cjs` changes are preserved;
asset query versions are `v9`. The CSP still blocks the Cloudflare Web Analytics beacon; the owner
will disable that beacon separately. No push, merge, deploy, Store-listing edit, DNS change,
winget PR change, application launch, visible desktop control or interaction with the running
PinGleam was performed. Rust/app UI checks were not rerun because only site, docs and badge
assets changed; CONTRIBUTING permits docs-only checks. A fresh Store install remains unverified.

## Launch copy packet · 2026-12-20

**Changed.** Added ten files in [docs/marketing](docs/marketing/README.md): Show HN, five Reddit destinations (r/Windows11 is permission-only modmail), Product Hunt, X/Bluesky, LinkedIn, YouTube, AlternativeTo, directories, a 1,122-word Off-record article, and the posting/media plan. Copy retains published v0.1.0 minimize/self-close issues, unsigned GitHub installer/SmartScreen, Store-first downloads, full default shortcuts, Touch's capture-visible editing, and camera/phone/capture-method limits. Technical details follow source `c4a5707`; newer source is not presented as a fixed release.

**Verified.** Read and self-reviewed all ten files / 81 sections using the humanizer pass. Automated copy checks passed: banned wording and em dashes absent; Product Hunt name/tagline/description 8/52/422 characters; X blocks 184–251 characters, Bluesky launch 260; article length; all 17 relative links/anchors and referenced media paths. YouTube chapters match the 60-second timeline and meet minimum chapter lengths. Store and site returned HTTP 200 with expected titles; public GitHub release and mirror.rs permalink were readable. HN/PH/Microsoft/YouTube primary guidance was checked. `git diff --check` passed. Rust/UI tests were not run for documentation-only changes, per CONTRIBUTING.md.

**Next / limits.** Owner supplies a true maker story (or removes it), published article URL and uploaded trailer URL, selects launch dates, prepares PH gallery/logo exports, and posts. Reddit rule pages returned empty tables: live rules, exact flair labels, account eligibility and r/Windows11 moderator permission remain submission-time checks. Directory forms, a fresh Store install, remote sharing and final media/audio were not verified here. No posting, account creation, push, merge, app launch or changes to site/, src-tauri/ or ui/.

## Maker story and narrative research · 2026-12-20

**Changed.** Revised all ten docs/marketing files around the owner's supplied reason: keep a script in a familiar notes app while OBS or a camera app handles recording. Removed both story placeholders, tailored each platform opening, and added nine linked narrative sources in the marketing README. Research supports script-transfer friction, one-screen presentation/chat workflows and familiar editors; pricing copy states PinGleam's free/no-subscription facts without claiming every teleprompter is paid. Directory descriptions remain objective, with the maker story in submission notes too.

**Verified.** Self-reviewed all ten files / 82 sections. Wording, relative links/anchors, media paths and chapter checks pass; Product Hunt fields are 8/54/383 characters, X blocks 184–262, Bluesky launch 274, and the technical article is 1,177 words. Only article/trailer URL placeholders remain. The exact Off-record line, capture limits, published issues and install caveats remain in the copy. `git diff --check` passed; documentation-only scope, no Rust/UI tests.

**Next / limits.** Owner supplies published article/trailer URLs and handles the existing posting/media/rules checks. Research threads are examples of workflow needs, not PinGleam customers, runtime verification or permission to promote there. No posts, accounts, push, merge, application launch or app/UI/site edits.

## Off-record interactive input (type, click, scroll) · 2026-12-20

**Confirmed root cause.** In `src-tauri/src/mirror.rs`, `PinGleamOffRecordHost` had no `WS_EX_NOACTIVATE` or `CS_DBLCLKS`, and `hit_test()` returned `HTCAPTION` across the entire mirror interior (and entire maximized mirror). Every click therefore stole focus from the parked source window and began a caption move drag; no clicks, drags, double-clicks, or keys reached the source, and `WM_MOUSEWHEEL` used `GetWindowRect` (including the 7–9 px invisible frame) with `CWP_SKIPTRANSPARENT` (skipping Chromium/Electron's `WS_EX_TRANSPARENT` `Chrome_RenderWidgetHostHWND`). Full analysis and spike data are in [docs/offrecord-input.md](docs/offrecord-input.md).

**Changed** (`src-tauri/src/mirror.rs`, `src-tauri/src/mirror/tests.rs`, `src-tauri/tests/smoke.rs`, `docs/offrecord-input.md`)
- **Non-activating host + foreground keyboard routing:** Added `WS_EX_NOACTIVATE` and `CS_DBLCLKS` to `PinGleamOffRecordHost`. `WM_MOUSEACTIVATE` activates the parked `source` via `SetForegroundWindow(source)` while returning `MA_NOACTIVATE` (falling back to `MA_ACTIVATE` -> `WM_ACTIVATE` handoff if Windows' foreground lock refuses direct handoff). Real OS keyboard input, IME, and shortcuts route natively to the parked foreground `source` while the excluded mirror stays topmost. Stray `WM_KEYDOWN`/`WM_KEYUP`/`WM_SYSKEYDOWN`/`WM_SYSKEYUP`/`WM_CHAR` landing on the host forward to `GetGUIThreadInfo(source_tid).hwndFocus` (falling back to `source`) with no `TranslateMessage` duplication.
- **Pixel-exact DWM extended-frame coordinate mapping:** Uses `DWMWA_EXTENDED_FRAME_BOUNDS` (validated inside `GetWindowRect`, matching `DwmQueryThumbnailSourceSize`) and the live `thumbnail_rect` destination, with DPI-unaware target client scaling and clamped drag coordinates.
- **Title bar vs interactive interior (`WM_NCHITTEST`):** Outer 8 px (DPI-scaled) borders keep edge/corner resize; `Alt+Drag` returns `HTCAPTION` anywhere; interior queries `SendMessageTimeoutW(source, WM_NCHITTEST, SMTO_ABORTIFHUNG, 25 ms)` so empty title bars remain draggable (`HTCAPTION`), min/max/close buttons work on click-release (`HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE`), and content returns `HTCLIENT`. Hung apps fall back to a 32 px top drag strip.
- **Mouse, drag-selection, double-click, and wheel forwarding:** Forwards `WM_MOUSEMOVE` (throttled 16 ms hover / 8 ms drag with final-point flush), `WM_L/R/MBUTTON*`, `WM_XBUTTON*`, and `WM_*BUTTONDBLCLK` via `PostMessageW` to the `CWP_SKIPINVISIBLE | CWP_SKIPDISABLED | CWP_SKIPTRANSPARENT` child (hitting Win32 controls, Win11 Notepad `RichEditD2DPT`, and Chromium/Electron `Chrome_WidgetWin_1`). Forwards both `WM_MOUSEWHEEL` and `WM_MOUSEHWHEEL`, falling back to visible enabled transparent children (`Chrome_RenderWidgetHostHWND`) when the primary walk stops at top-level. Source never enters the virtual desktop. Existing **Touch** button stays unchanged as the honest fallback for controls that ignore posted mouse messages; no new UI added.

**Per-app hidden-desktop spike results (Windows 11 build 26300, 150% DPI)**

| Target App (Parked Off-Screen) | Title bar / Interior `WM_NCHITTEST` | Click (`PostMessageW`) | Drag / Caret | Keyboard | Wheel (`WM_MOUSEWHEEL`) | Limits |
|---|---|---|---|---|---|---|
| Classic Win32 fixture (`EDIT` + `BUTTON`) | `HTCAPTION` / `HTCLIENT` | Works (`Button` 0 → 1) | Works (`EM_GETSEL` moved) | Works (`"abc"` inserted) | Works (line 0 → 9) | `DwmQueryThumbnailSourceSize` `502×371` == `DWMWA_EXTENDED_FRAME_BOUNDS` (vs `520×380` `GetWindowRect`). |
| Windows 11 Notepad (`11.2609.11.0`) | Empty bar `2`, min `8`, close `20`, tabs/editor `1` | Editor (`RichEditD2DPT`) works (`rcCaret` `[24,24]` → `[66,24]` → `[192,105]`); XAML menu/tab bar ignored | Works (`RichEditD2DPT`) | Works (`rcCaret` `192 → 206 → 220`) | Works (`GetScrollInfo` `0 → 148`) | WinUI 3 `DesktopChildSiteBridge` menus/tabs ignore `PostMessageW` (use keyboard shortcuts `Alt+F`/`Ctrl+T`/`Ctrl+Tab` or Touch). |
| Microsoft Edge (Chromium, `--app` local telemetry) | `HTCAPTION` / `HTCLIENT` | Works on `Chrome_WidgetWin_1` (`btn_click:132,80`, `mousedown:ta@152,203`) | Focuses `<textarea>` | Works (`ta_input: "initialhi!"`) | Not delivered when occluded off-screen (`Chrome_RenderWidgetHostHWND` absent) | Chromium tears down `Chrome_RenderWidgetHostHWND` when occluded; keyboard scroll/arrows work. |
| VS Code (Electron) | Empty bar `2` / controls & editor `1` | Works on `Chrome_WidgetWin_1` (ignored on `Chrome_RenderWidgetHostHWND`) | Focuses editor | Works (`"spike_note.txt"` → `"● spike_note.txt"`) | Routed to `Chrome_RenderWidgetHostHWND` (`ex=0x20`, confirmed scrolling in Phase 0) | Clicks go to `Chrome_WidgetWin_1`; wheel targets `Chrome_RenderWidgetHostHWND`. |

**Verified (no visible desktop driven; running Store `pingleam.exe` PID 5100 untouched)**
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) — passed (0 warnings).
- `cargo test --locked` — **89 passed, 0 failed, 9 ignored** (84 bin + 4 smoke helpers + 1 updater).
- `cargo test --locked --features store` — **83 passed, 0 failed, 9 ignored** (78 bin + 4 smoke helpers + 1 updater).
  - New unit tests: `coordinate_mapping_accounts_for_thumbnail_rect_extended_frame_dpi_and_drag_clamp`, `focus_activation_and_move_throttling_rules`, expanded `hit_test_covers_all_edges_corners_interior_dpi_maximized_and_click_through`.
  - New in-process hidden-desktop integration test: `core::mirror::tests::hidden_desktop_off_record_mirror_click_type_and_scroll_keeps_source_parked` (verifies `WDA_EXCLUDEFROMCAPTURE`, `WS_EX_NOACTIVATE`, title-bar vs client hit-test, button click, `EDIT` caret move, drag selection, typing `"OFFRECORD_TYPED"`, `WM_MOUSEWHEEL` scroll, `WM_WINDOWPOSCHANGED` proof that the source never entered the desktop rect, and exact Off-record/unpin restore).
- All UI JS syntax checks (`node --check`) and all 6 headless Playwright suites (`panels.cjs`, `a11y.cjs`, `remember.cjs`, `shortcuts.cjs`, `update-card.cjs`, `flyout-shortcuts.cjs`, run on a temporary UI copy) — passed.
- Added child-process smoke test `hidden_desktop_off_record_input_routing` in `src-tauri/tests/smoke.rs`; confirmed its safety guard skips cleanly while PID 5100 is running.

**Built, not runtime-verified on live visible desktop**
- Release executable: `D:\cargo-target\pingleam-offinput\release\pingleam.exe` (14,273,536 bytes, SHA-256 `260cb47ea3cb83c8393ffd547c63cddd7d8e759271789b9fc3004116cbd5140a`).
- Real visible-desktop hardware keyboard/IME typing, live `SetForegroundWindow` transitions across apps (e.g., Chrome/Zoom → Off-record Notepad mirror), live Chromium/Electron wheel with an active DWM thumbnail, Win11 Notepad caret/selection feel, and child-process `tests/smoke.rs` (needs a free desktop with PID 5100 closed) remain for owner/coordinator verification. No push or merge performed.

## Off-record input fixes: ChatGPT & Claude Desktop owner-test bugs · 2026-12-20

Owner desktop testing of `c056d5e` confirmed Windows 11 Notepad works (typing, clicking, scrolling), and reported three bugs on ChatGPT Desktop and Claude Desktop. Branch: `offrecord-input-fix` (from `main` `f96cfbc`). Full findings in [docs/offrecord-input.md](docs/offrecord-input.md).

**Reproduced & root-caused (private `CreateDesktopW` desktop; owner windows untouched)**
- **App stacks:** Claude Desktop (`19.39161.4.0`, Electron 45.7.0, `Chrome_WidgetWin_1`, pre-layered `WS_EX_LAYERED` `LWA_ALPHA=255`, `titleBarOverlay` `HTMINBUTTON`/`HTMAXBUTTON`/`HTCLOSE`, PMv1 DPI); ChatGPT Desktop (`OpenAI.Codex_26.1215.2850.0`, OpenAI Owl Shell / Chromium 159.0.8154.108, `Chrome_WidgetWin_1`, non-layered, DOM Min/Close buttons + `HTMAXBUTTON` Max/Snap, PMv2 DPI).
- **Bug 1 (Cannot type in ChatGPT / Claude while Off-record is on):** Two causes:
  1. **Fixed in PinGleam:** `PinGleamOffRecordHost` had `WS_EX_NOACTIVATE`, which causes Windows to ignore `MA_ACTIVATE` returned by `WM_MOUSEACTIVATE`. Whenever PinGleam was not already foreground (e.g., after the tray flyout dismissed or after focusing another app), `SetForegroundWindow(source)` failed under Windows' foreground lock and `WM_ACTIVATE` never fired to hand off focus. Also stripped the newly pressed button bit on synthetic pre-down `WM_MOUSEMOVE`.
  2. **OS / Chromium occlusion limit (cannot bypass under `CLAUDE.md`):** Empirically reproduced on Edge Chromium (`--app` telemetry page): on-screen `requestAnimationFrame` ticked `33 → 100 → 146`, then parking the window outside all monitors triggered Chromium's `NativeWindowOcclusionTrackerWin` (`OCCLUDED` → `document.visibilityState === "hidden"`), freezing `requestAnimationFrame` permanently at `146` even while clicks and keys mutated the `<textarea>` (`"hello"` → `"helloxx"`). Because `cc::Scheduler` pauses compositing while occluded, DWM thumbnails of parked Chromium/Electron apps can visually freeze, and editors that throttle input while occluded may defer/drop updates. Moving the source onto a captured monitor would expose it to screen shares; DLL injection / flag tampering is forbidden. **Touch** remains the honest fallback for occluded Chromium/Electron editing.
- **Bug 2 (Closing with X while Off-record leaves a stuck translucent glass rectangle):** Clicking X in ChatGPT or Claude hides to the system tray (`ShowWindow(hwnd, SW_HIDE)`), keeping `IsWindow == true`, `IsWindowVisible == false`, `IsIconic == false`. `Host::run` and `Board::prune()` previously only checked `IsWindow` / `matches()`, stranding the mirror host on screen.
- **Bug 3 (After Off-record OFF and even after unpinning, Min/Max/Close buttons stop working):** Reproduced 100% on real ChatGPT Desktop. Normal visible `Pin → Off-record ON → Off-record OFF → Unpin` kept all caption buttons working (`IsIconic=true`, `IsZoomed=true`, `IsWindowVisible=false`). Breakage occurred whenever Bug 2 happened (`SW_HIDE`) and `mirror::restore()` then ran: `SetWindowPlacement` used `SW_SHOWNOACTIVATE`, forcibly re-showing a tray-dismissed Chromium/Electron window behind its back, after which Min/Max/Close all stopped responding (`IsIconic=false`, `IsZoomed=false`, `IsWindowVisible=true`).

**Changed** (`src-tauri/src/mirror.rs`, `src-tauri/src/core.rs`, `src-tauri/src/win.rs`, `src-tauri/src/mirror/tests.rs`, `src-tauri/tests/smoke.rs`, `docs/offrecord-input.md`)
- Removed `WS_EX_NOACTIVATE` from `PinGleamOffRecordHost` (keeping `WS_EX_TOOLWINDOW` and `SWP_NOACTIVATE` on `Host::draw`) so `WM_MOUSEACTIVATE` → `MA_ACTIVATE` → `WM_ACTIVATE` reliably hands foreground focus to the parked source across Windows' foreground lock. Stripped the newly pressed button bit on synthetic pre-down `WM_MOUSEMOVE`.
- Added `is_source_hidden(visible, iconic)` and `Windows::is_hidden` (`IsWindow && pid == saved.pid && !IsWindowVisible && !IsIconic`). `Host::run` immediately hides and exits the mirror host and wakes `Board::prune()` when a source hides to tray; `Board::prune()`, `Board::apply()`, `Board::apply_all_visual()`, `stop_mirror()`, and `set_off_record()` cleanly restore placement + styles and remove the pin.
- Fixed `mirror::restore()` to check `IsWindowVisible(h)` before calling `SetWindowPlacement`: when `!was_visible`, restores bounds/placement with `SW_HIDE` (never forcibly re-showing a close-to-tray window) and verifies bounds/placement directly without rejecting hidden HWNDs. Added `SWP_FRAMECHANGED` on `topmost_raw` and visible `mirror::restore()` so DWM/Chromium recalculates non-client frame metrics cleanly.
- Updated `smoke.rs` `clean_directory` to also remove the `logs/` diagnostics directory created by child processes.

**Verified (no visible desktop driven; no owner windows touched)**
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) — passed (0 warnings).
- `cargo test --locked` — **93 passed, 0 failed, 9 ignored** (88 bin + 4 smoke helpers + 1 updater).
- `cargo test --locked --features store` — **87 passed, 0 failed, 9 ignored** (82 bin + 4 smoke helpers + 1 updater).
  - New regression tests in `src-tauri/src/mirror/tests.rs`: `hidden_source_detection_and_restore_show_cmd_rules`, `prune_restores_hidden_to_tray_pin_and_clears_journal`, `hidden_desktop_off_record_close_to_tray_closes_mirror_and_restores_exact_state`, and `hidden_desktop_off_record_restore_preserves_exact_styles_and_caption_buttons` (tests both non-layered ChatGPT-like and pre-layered `LWA_ALPHA=255` Claude-like windows).
- Child-process hidden-desktop smoke tests (`cargo test --locked --test smoke hidden_desktop_off_record_ -- --ignored --test-threads=1`): **2 passed, 0 failed** (`hidden_desktop_off_record_input_routing`, `hidden_desktop_off_record_resize_and_minimize`).
- All UI JS syntax checks (`node --check`) and all 6 headless Playwright suites (`panels.cjs`, `a11y.cjs`, `remember.cjs`, `shortcuts.cjs`, `update-card.cjs`, `flyout-shortcuts.cjs`) — passed.

**Built, not runtime-verified on live visible desktop**
- Release executable: `D:\cargo-target\pingleam-offinput2\release\pingleam.exe` (14,277,120 bytes, SHA-256 `BCE0F117F98FADA0EB4DCCCD2DCF131D53E2876D1AA5F3E05CA3075B7E2AF546`).
- Live visible-desktop re-testing against the owner's ChatGPT Desktop and Claude Desktop (cross-app focus handoff without `WS_EX_NOACTIVATE`, close-to-tray X teardown, post-restore Min/Max/Close buttons, and whether real DWM thumbnail repainting in ChatGPT/Claude still freezes under Chromium's off-screen `NativeWindowOcclusionTrackerWin`) remains for owner verification. No push or merge performed.

## Chromium / Electron Off-record occlusion investigation · 2026-12-20

Owner desktop testing of `1e53cba` confirmed Notepad works end-to-end, while ChatGPT Desktop and Claude Desktop take input during Off-record but show no visual update in the mirror until Off-record is turned off. Investigated all `CLAUDE.md`-compliant options on isolated copies of Microsoft Edge (`159.0.4402.72`), Google Chrome (`159.0.8154.112`), VS Code (`1.132.0`), Claude Desktop (`19.39161.4`, Electron `45.7.0`), and ChatGPT Desktop (`159.0.8154.108`, Owl Shell / Chromium 159) inside a private `CreateDesktopW` desktop (owner windows and PinGleam untouched). Full results and proposal in [docs/offrecord-input.md](docs/offrecord-input.md) §7.

**Verified (private desktop spike; docs-only commit, no app/UI code changed)**
- **Option 1 (user-chosen CLI switches):** `--disable-backgrounding-occluded-windows` (most consistent) and `--disable-features=CalculateNativeWinOcclusion` both kept Edge, Chrome, Claude Desktop (`app\claude.exe`), and ChatGPT Desktop (`app\ChatGPT.exe`) repainting live while parked `+32 px` outside the virtual desktop (`vis=visible`, `rAF=+164..165/s`, `PrintWindow(PW_RENDERFULLCONTENT)` `px_chg=true`). `--disable-renderer-backgrounding` alone did **not** prevent freezing on any of them. VS Code (`1.132.0`) already updated in the pixel probe even without flags and passes both flags through to Electron. Caveat: single-instance apps must be fully quit from the tray first, and MSIX apps (`claude-desktop.exe`, `chatgpt-desktop.exe` aliases) have no standard editable Start Menu `.lnk` target.
- **Option 2 (parking geometry, no flags):** Every zero-overlap position outside the virtual desktop (`+32 px`, `0 px` flush on all 4 edges, corner, `-20000`) was marked `OCCLUDED` on Edge, Chrome, Claude, and ChatGPT. Overlapping only 1 px of the 9 px non-painted Win32 resize border (`win.left = 2559`, `DWMWA_EXTENDED_FRAME_BOUNDS.left = 2568`, even with `WS_EX_TRANSPARENT`) kept Edge, Chrome, and Claude unoccluded because Chromium intersects its own `GetWindowRect`, **but failed completely on ChatGPT Desktop**, which has `insets=(L:0, R:0, B:0)` (`GetWindowRect == DWMWA_EXTENDED_FRAME_BOUNDS`, so `2559` puts 1 visible pixel inside the captured monitor). Recommended **not** to ship the 1 px border trick (fails ChatGPT, shadow/clamp leak risk, fragile to Chromium switching to extended frame bounds).
- **Option 3 (other mechanisms):** `RedrawWindow`/`WM_ACTIVATE`/`WM_NCACTIVATE` while parked failed; `DWMWA_CLOAK` on foreign HWNDs failed with `E_ACCESSDENIED` (`0x80070005`); on-screen `LWA_ALPHA=0` keeps Chromium `vis=visible` but makes `DwmRegisterThumbnail` blank and risks share leaks; on-screen empty `SetWindowRgn` stops pixel updates (`px_chg=false`); user-chosen Registry `WindowOcclusionEnabled=0` applies only to Chrome/Edge (not Electron/Owl Shell).
- **Proposed smallest honest product behaviour (no UI built yet):** Detect `Original.class_name.starts_with("Chrome_WidgetWin_")` and show a short inline hint on active Off-record Chromium/Electron rows (e.g., *"Preview may pause — use Touch to edit"*), while optionally documenting `--disable-backgrounding-occluded-windows` as a power-user tip.
- `git diff --check` clean; throwaway spike example removed; no Rust or UI source files modified.

**Not runtime-verified on live visible desktop**
- Live DWM mirror repainting of real ChatGPT Desktop and Claude Desktop launched via their MSIX App Execution Aliases (`chatgpt-desktop.exe --disable-backgrounding-occluded-windows`, `claude-desktop.exe --disable-backgrounding-occluded-windows`) after quitting the tray instances, and live interactive VS Code DWM mirror typing without flags. No push or merge performed.

## Hidden-source Unpin cleanup · 2026-12-20

Branch `ManveerAnand/unpin-hidden`, based on `main` `efe9651`.

**Root cause / reproduced.** The previous `1e53cba` fix correctly preserved `SW_HIDE`, but
`mirror::restore()` still returned a retryable error when a hidden app refused its saved bounds.
`Board::restore_at()` attempted style repair but propagated that geometry error, retaining the
card and recovery entry indefinitely. An owned Win32 fixture on a private, never-shown desktop
reproduced the exact "Windows could not restore the window position and size. Retry Unpin."
error before this change: `WM_CLOSE` calls `ShowWindow(SW_HIDE)`, then the fixture rejects
hidden moves/resizes through `WM_WINDOWPOSCHANGING`. Fake-desktop regressions also failed for
hidden restore rejection and destruction during restoration.

**Changed.** The shared `Board::restore_at()` now attempts both placement and style/opacity/z-order
restoration, then checks the source lifecycle again. Hidden-to-tray or vanished sources release
their pin even when those best-effort repairs fail; visible, still-existing sources keep their
errors and recovery entries for retry. Existing `SW_HIDE` placement behavior is unchanged, so
cleanup does not re-show tray-dismissed windows. This covers direct Unpin, Unpin all, prune,
quit/session shutdown, startup recovery, and hidden-source Off-record teardown through prune.
Reviewed every restore/placement caller in `core.rs`, `mirror.rs`, `win.rs`, and `remember.rs`:
the latter only filters/pins remembered windows and has no restore implementation. Production
`mirror.rs` and the panel UI are unchanged to avoid the other worker's feature changes.

The placement error requires saved Off-record placement: a card can show Off-record OFF after
its mirror stops while still retaining pending placement. A pin with no saved placement does
not enter that path; the owner's exact Claude mode history was not inspected. Coverage includes
ordinary pins, inactive mirrors with pending placement, and active Off-record mirrors.

**Verified.** All four failing regressions passed after the shared change. The native hidden-desktop
fixture checks Unpin, Unpin all (also the quit path), and automatic prune with Off-record on/off,
both non-layered and Claude-like pre-layered alpha-255 sources: pins disappear, sources stay hidden,
and saved ex-styles, opacity and z-order return. Fake-desktop coverage includes rejected style repair,
retained placement, recovery, disappearance during restoration, and journal clearing. Existing
visible restore-failure/retry and caption-button tests still pass.

- `cargo fmt` and `cargo fmt --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed, default and `--features store`.
- `cargo test --locked`: 95 passed, 0 failed, 9 ignored; `--features store`: 89 passed, 0 failed,
  9 ignored. Both include the native hidden-desktop regression.
- UI JavaScript syntax checks and all six headless suites passed: panels, accessibility,
  remembered apps, shortcuts, update card, and flyout shortcuts. Generated screenshot changes
  were discarded.
- Attempted `cargo test --locked --test smoke -- --ignored --nocapture --test-threads=1`.
  All six child-process hidden-desktop smokes safely SKIPPED because the owner's
  `D:\cargo-target\pingleam-offinput2\release\pingleam.exe` (PID 28392) was running;
  the opt-in visible test also skipped. These skips are not runtime smoke verification.

**Built but not runtime-verified.** `CARGO_TARGET_DIR=D:\cargo-target\pingleam-unpinfix cargo build
--release --locked --bin pingleam` produced
`D:\cargo-target\pingleam-unpinfix\release\pingleam.exe`, 14,277,120 bytes, SHA-256
`EA32B6FB4AD9B650481AB810B3CF4BB47099494B1BC3742A1BE34903D99B6381`.
The release executable was not launched or installed.

**Next / limits.** The owned fixture, rather than a real Claude/ChatGPT copy, was used for this reproduction. Live
Claude/ChatGPT verification and child-process app smokes remain pending; do not bypass their
running-instance guard. No owner windows or PinGleam processes were changed, no visible desktop
was driven, and no installer, push, merge or deployment was performed.

## "Restart live" for Chromium apps in Off-record (target 0.1.2) · 2026-12-20

Branch `ManveerAnand/restart-live` (from `main` `efe9651`). One-click **Restart live** for Chromium/Electron apps in Off-record (Windows leaves Off-record windows out of screen shares and recordings) plus opening remembered Chromium Off-record apps directly with `--disable-backgrounding-occluded-windows`. Full technical notes and per-app results in [docs/offrecord-input.md](docs/offrecord-input.md) §8.

**Changed** (`src-tauri/Cargo.toml`, `src-tauri/src/relaunch.rs`, `src-tauri/src/core.rs`, `src-tauri/src/core/tests.rs`, `src-tauri/src/shell.rs`, `src-tauri/src/main.rs`, `src-tauri/src/remember.rs`, `src-tauri/src/store.rs`, `ui/app.js`, `ui/app.css`, `ui/dev-mock.js`, `ui/tests/panels.cjs`, `ui/tests/a11y.cjs`, `docs/offrecord-input.md`, `HANDOFF.md`)
- **Detection & tracking (`relaunch.rs`):** Detects Chromium/Electron sources strictly via `Chrome_WidgetWin_*` (`is_chromium_class`). `LiveTracker` tracks `(pid, GetProcessTimes creation_time)` and short-lived pending launches for processes PinGleam itself launched with `--disable-backgrounding-occluded-windows`, without reading any foreign process memory or command line and without modifying other apps' shortcuts, files, or registry keys.
- **Two-step safe close & relaunch (`relaunch.rs`, `shell.rs`, `main.rs`):** Clicking **Restart live** posts `WM_CLOSE` to top-level windows owned by `pid`. If the process exits within 3 s, PinGleam relaunches immediately; if it stays alive (close-to-tray apps like ChatGPT Desktop and Claude Desktop, or an unsaved-changes prompt), the button switches to a single **"End app?"** confirm (retaining a synthetic card with Cancel `×` if the app hid to tray and `Board::prune()` removed the old pin). PinGleam never terminates a process without that explicit click. Normal desktop apps launch via `CreateProcessW`; MSIX/packaged apps (`\WindowsApps\` / `GetApplicationUserModelId`) resolve their Windows App Execution Alias via `FSCTL_GET_REPARSE_POINT` (`IO_REPARSE_TAG_APPEXECLINK`) so `--disable-backgrounding-occluded-windows` reaches `WinMain` with full package identity, falling back to `IApplicationActivationManager::ActivateApplication` when no alias exists. After a 250 ms settle, PinGleam re-pins the new main window with the same opacity, click-through, and Off-record on.
- **Remembered dimmed rows (`core.rs`, `shell.rs`, `ui/`):** `RememberRule` persists `chromium` and optional `aumid` (defaulted for older `settings.json`). Dimmed remembered rows gain one compact open icon button (`"Open live"` when Off-record + Chromium, `"Open"` otherwise) invoking `open_remembered` and marking the auto-pinned window live.
- **Glass UI (`ui/app.js`, `ui/app.css`, `ui/dev-mock.js`):** Nearly wordless icon button on active Off-record Chromium cards (`"Restart live"` -> `"Restarting…"` -> `"End app?"`), full keyboard/ARIA/high-contrast (`forced-colors`) and `prefers-reduced-motion` support. Avoided touching `mirror.rs`, `win.rs`, and the Unpin/restore path.

**Verified (no visible desktop driven; owner's open Chrome and `pingleam.exe` PID 28392 untouched)**
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (default and `--features store`) — passed (0 warnings).
- `cargo test --locked` — **101 passed, 0 failed, 9 ignored** (96 bin + 4 smoke helpers + 1 updater; 8 new `relaunch` unit tests + `RememberRule` `chromium`/`aumid` persistence test).
- `cargo test --locked --features store` — **95 passed, 0 failed, 9 ignored** (90 bin + 4 smoke helpers + 1 updater).
- All UI JS syntax checks (`node --check`) and all 6 headless Playwright suites (`panels.cjs`, `a11y.cjs`, `shortcuts.cjs`, `flyout-shortcuts.cjs`, `update-card.cjs`, `remember.cjs` on a temp copy) — passed with 0 axe violations across dark, light, forced-colors, and 150% scaling.
- **Real-app hidden-desktop (`CreateDesktopW`) verification on isolated `--user-data-dir` copies:**
  - **Microsoft Edge:** baseline parked frozen (`px_changed=false`) -> `WM_CLOSE` exited cleanly -> relaunched via `msedge.exe --disable-backgrounding-occluded-windows` -> re-pinned with Off-record on -> `repainted_live=true`.
  - **VS Code:** `WM_CLOSE` exited cleanly -> relaunched via `Code.exe --disable-backgrounding-occluded-windows` -> re-pinned with Off-record on -> typed text changed title to `● vscode_probe.txt - Visual Studio Code` and `repainted_live=true`.
  - **ChatGPT Desktop (`OpenAI.Codex_2p2nqsd0c76g0!App`):** dynamically resolved `chatgpt-desktop.exe` alias -> baseline parked frozen (`px_changed=false`) -> `WM_CLOSE` stayed alive past 3 s (`ConfirmEnd`) -> ended on confirm -> relaunched via `chatgpt-desktop.exe --disable-backgrounding-occluded-windows` -> re-pinned with Off-record on -> `repainted_live=true`.
  - **Claude Desktop (`Claude_pzs8sxrjxfjjc!Claude`):** dynamically resolved `claude-desktop.exe` alias and verified `--disable-backgrounding-occluded-windows` reached `Claude.exe` -> `WM_CLOSE` stayed alive past 3 s (`ConfirmEnd`) -> ended on confirm -> without flag parked resize/input froze (`non_bg=0`, `input_chg=false`); with flag parked resize/input repainted live (`non_bg=35,016`, `input_chg=true`).

**Built, not runtime-verified on live visible desktop**
- Release executable: `D:\cargo-target\pingleam-restartlive\release\pingleam.exe` (14,408,192 bytes, SHA-256 `8798B8D132351FBE44FAC9855AB9A1D2EDD46A51AD7859967C764EE294F4B215`).
- Live visible-desktop DWM thumbnail repainting and clicking **Restart live** / **"End app?"** / remembered **Open live** in the real running `pingleam.exe` board/flyout, and the `IApplicationActivationManager::ActivateApplication` no-alias MSIX fallback on a real alias-free packaged Chromium app, remain for visible-desktop verification. No push or merge performed.


## Restart live: one click, recovery, and hidden-window audit - 2026-12-20

Branch `fix/restart-oneclick`, from `main` `f69d1ca`. This section supersedes the two-step flow above.

**Why the owner's click stopped.** In `f69d1ca`, a process alive after 3 seconds deliberately entered
`ConfirmEnd`; the visible **End app?** card identifies that branch. Relaunch was not reached until the
second click. The restart job is stored outside `Board`, and synthetic cards survive hidden-source pruning;
`2f77906` did not delete this job. There were no restart lifecycle log calls at all, so the reported absence
of log lines is expected and cannot diagnose an alias lookup failure. A read-only search of the current
local log found no restart/relaunch entries. There is no evidence that alias resolution was reached in
that stopped run.

**Changed.** Restart live is consent to close and, after the 3 second grace, end the selected app instance.
The original effects are saved and the old pin is restored/released before `WM_CLOSE`; a synthetic busy
card follows the job through closing, relaunching and any recovery. Job cards report Off-record off while
the old pin is released, so a failed or recovering app is never falsely marked capture-excluded. Process termination uses a refreshed,
same-executable parent/child tree plus creation-time guards, ends the main process and renderers, and
requires them to exit before launching. It never kills unrelated processes by executable name. Separate
parented instances and different executable paths (including Claude CLI helpers) are excluded. New main
window discovery has an overall 20 second deadline, including repeated splash/HWND changes, plus a 250 ms
settle. Successful re-pin restores opacity, click-through and Off-record on. No confirmation UI/command
or confirmation tests remain.

Any failure after closing goes through `fail_restart`: cancel live auto-pin attribution, invoke the app's
normal launcher **without** the live flag (prefer a resolved MSIX execution alias; otherwise executable or
`ActivateApplication`), wait for a visible main window, and leave it unpinned with one short dismissible
error card. Recovery never uses external `ShowWindow`. A recovery launch failure/timeout instead shows
**Couldn't reopen app.** and logs the cause. Restart side effects, Unpin/Unpin all cancellation (including
tray/hotkeys), and controlled exit are serialized. Cancelled jobs recover normally without re-pinning;
remembered auto-pin stays suppressed until recovery is observed. Controlled exit drains outstanding jobs
and requests normal app-owned reopening.

**Missing tray icon investigation.** The old `request_close_process` posted `WM_CLOSE` to *every* top-level
HWND for the PID, including hidden tray/notification/helper windows. This differs from closing only the
main window with X, and can destroy a helper that owns the tray icon. Read-only enumeration in this run
found a real hidden ChatGPT `OwlElectron_NotifyIconHostWindow`, along with hidden `Chrome_WidgetWin_0`,
OLE, power and IME helpers. The revised close filter only messages visible/minimized user windows. The
private fixture verifies that direct `WM_CLOSE` and the main window's `WM_SYSCOMMAND/SC_CLOSE` path both
hide the main window while its hidden helper survives. **Not verified:** whether this helper destruction
actually caused Claude/ChatGPT's missing icons in the owner's run; their windows were never closed here,
and the fixture tests helper lifetime rather than a real Explorer tray icon.

### Owner's six requirements: evidence and limits

| Requirement | Verified / built but not verified |
|---|---|
| 1. One click, no End app step | **Verified:** pure state transitions, headless panel/accessibility suites, and the owned tray fixture's grace/end/launch/discovery/re-pin sequence; no second confirmation command remains. **Not verified:** clicking the new button against real Claude/ChatGPT. |
| 2. Failures recover through the app's own launcher | **Verified:** the fixture hides itself, a normal second launch runs its single-instance show handler, the source becomes visible again, and the launcher exits; alias-first/no-flag recovery and activation fallback planning are unit-tested. Failure/timeout cards are headless-tested. **Built, not fully runtime-verified:** every Tauri failure branch, cancellation/exit interleaving and real MSIX recovery. All post-close errors route to the shared recovery helper. |
| 3. Never externally show an app-hidden source during cleanup | **Verified:** grep of every `ShowWindow`, `ShowWindowAsync`, `SetWindowPlacement`, and `SWP_SHOWWINDOW` caller; private native fixtures keep hidden sources hidden during Unpin, Off-record off, Unpin all/quit's shared cleanup, and startup recovery, including rejected geometry, layered windows, and an app hiding during restore. Source parking/resize normalization uses guarded app-owned system commands. Visible restoration moves with `SetWindowPos` without `SWP_SHOWWINDOW` and maximizes through the app system-command path; the sole foreign-source `SetWindowPlacement` call always uses `SW_HIDE`. A reentrant-hide regression that exposed the old showing placement race now passes. Source minimize also uses the app's system-command path. Remaining showing `ShowWindow` calls target PinGleam's own mirror/update windows or test-owned fixtures. `win::open_url` opens the explicitly chosen URL, not a source restoration. Workspace-to-screen conversion for visible maximized restore follows the saved monitor work-area offset; extra mixed-monitor/appbar configurations remain unverified. |
| 4. Hidden-source Unpin works and does not fight restart | **Verified:** expanded `hidden_desktop_off_record_close_to_tray_closes_mirror_and_restores_exact_state` matrix, existing `hidden_unpin_finishes_after_best_effort_restore`, and the restart fixture with an independent job after old-pin release. No change reverses `2f77906`'s best-effort hidden-source release. |
| 5. Every step logged | **Built and source-audited:** requested, pin released, close sent/count, graceful exit or still alive/ended, launch route/PID, new window, re-pin, original error, recovery route/PID/window or recovery error; controlled-exit recovery also logs. Existing bounded-journal tests pass. **Not runtime-verified:** the entire new Tauri event sequence in the owner's diagnostics log; the running owner app was not replaced. |
| 6. Does PinGleam WM_CLOSE remove real app tray icons? | **Verified:** the old all-HWND enumeration included hidden helpers, a real ChatGPT tray-host class exists, and the fixture confirms the revised filter preserves hidden helpers. **Not verified:** destructive comparison on real Claude/ChatGPT versus clicking X, or whether Claude installed a tray icon in that session. Treat the tray-helper explanation as supported, not proven. |

An unconditional guarantee that arbitrary third-party apps can never remain hidden/frozen is **not verified
and cannot be promised** when their normal launcher, Windows permissions or the app itself fails. The
implementation requests normal recovery, waits for visibility, logs failure and stops with an unpinned
error card; it does not falsely claim that visibility proves Electron responsiveness. No foreign content,
process memory/command lines, app files, shortcuts or registry keys were read or modified.

### Checks and build

- `cargo fmt` and `cargo fmt --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`, default and `--features store`: passed.
- `cargo test --locked`: **105 passed, 0 failed, 10 ignored** (100 bin + 4 smoke helpers + 1 updater).
- `cargo test --locked --features store`: **99 passed, 0 failed, 10 ignored** (94 bin + 4 smoke helpers + 1 updater).
- Opt-in `tray_instance_restart_and_recovery_on_private_desktop`: **passed**, using `examples/restart_fixture.rs` on a never-shown `CreateDesktopW` desktop. Actual close-to-tray, normal single-instance recovery, whole captured process-tree termination, independent same-executable instance survival, live-flag delivery, new main window discovery, and re-pin at 73% with click-through and Off-record on were exercised. This is a component pipeline using production helpers, not the full running Tauri command/watcher UI.
- JS syntax checks and all six headless UI suites (`panels`, `a11y`, `shortcuts`, `flyout-shortcuts`, `update-card`, `remember`): passed, with zero axe violations across the existing theme/forced-colors/text-scaling matrix. Playwright/axe were installed under `%TEMP%\pingleam-oneclick-ui`, supplied through `NODE_PATH`; screenshots were generated in its disposable `test-root`, not in this worktree.
- `cargo test --locked --test smoke -- --ignored --nocapture --test-threads=1`: **6 private-desktop app smokes passed** (input, resize/minimize, peek/crash recovery, isolation/hotkeys/recovery, Remember, tray startup); the visible-desktop entry explicitly skipped with `WINDOW_PIN_VISIBLE_SMOKE=0`. The suite reported 7 passing harness entries because the guarded skip returns successfully. Private-desktop teardown printed `Error removing system tray icon`; assertions passed, and no owner tray icon was touched.
- Release executable built, **not launched**: `D:\cargo-target\pingleam-oneclick\release\pingleam.exe`; 14,469,120 bytes; SHA-256 `CBFF109E2249A0F7061AAEC484B20BEEE13087714EAF476A36DE0EF10D8E0A7A`.

No owner Claude/ChatGPT instance, owner window, running PinGleam, installation, browser profile or visible
desktop was controlled. The supplied PID 9012 was absent in a later read-only check; that observation does
not establish its exit time or cause. The ordinary app smoke guard was retained. No push, merge, installer,
Store submission or deployment was performed. Real visible-desktop Claude/ChatGPT one-click and recovery
verification remains for an owner-controlled session.

## Store update 0.1.1 drafted in Partner Center (2026-12-22)

- **Verified:** Submission 2 holds `PinGleam_0.1.1_x64.msixupload` (MSIX 1.1.1.0, SHA-256 `dec45ed06d5d94c1c1ea4f44604b628114e7d50b33787b1f8d859bc7f0a04bc3`), validated by Partner Center and replacing 0.1.0. The file is the one from `D:\PinGleamStore\0.1.1`; CI run 50666339017 built v0.1.1 at `4eac8e8`. Release notes and the 0.1.1 notes for certification were reloaded and are saved.
- **Not verified:** the 0.1.1 package was not installed, and the App Certification Kit was not run on it (only on 0.1.0).
- **Submitted:** Partner Center showed "In certification" on 2026-12-22. It publishes automatically if it passes.
- **Gotchas:** the SHA-256 `bc153813…` in TODO.md belongs to a 0.1.0 build. The listing's search keywords were empty; the seven from `brand/seo/microsoft-store.md` were entered. Partner Center drops keywords unless you click out of the box before Save.

## WinGet 0.1.1 manifests prepared (2026-12-22)

- **Verified:** `packaging/winget/manifests/m/ManveerAnand/PinGleam/0.1.1/` passes `winget validate`. The SHA-256 was computed from the public v0.1.1 installer.
- **Not verified:** installing or upgrading through winget with these manifests.
- **Next:** after microsoft/winget-pkgs#511494 (0.1.0, awaiting a moderator) merges, open a new PR with the 0.1.1 folder. Do not change the open PR.
