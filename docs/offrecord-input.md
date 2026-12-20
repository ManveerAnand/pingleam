# Off-record Input Design & Spike Findings

Date: 2026-12-20
Scope: Making Off-record mirror windows usable for typing, clicking, selecting, and scrolling without bringing the real source window into the captured desktop area.

## 1. Confirmed Root Cause (Why Off-record Was Unusable)

Verified in [`src-tauri/src/mirror.rs`](../src-tauri/src/mirror.rs):

1. Windows rejects `SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE)` on foreign processes (`ERROR_ACCESS_DENIED`, code 5). PinGleam therefore parks the real source window outside the virtual desktop (`SM_XVIRTUALSCREEN..+SM_CXVIRTUALSCREEN` + 32 px gap) and renders a live `DwmRegisterThumbnail` of it inside PinGleam's own excluded host window (`PinGleamOffRecordHost`).
2. Putting the real window back on-screen underneath the excluded host does **not** work: OS capture skips the excluded host and records whatever sits behind it — exposing the private source window. The source window must remain strictly outside the virtual desktop while Off-record is active.
3. In the previous `mirror.rs` implementation:
   - `Host::new` created `PinGleamOffRecordHost` **without** `WS_EX_NOACTIVATE` and without `CS_DBLCLKS`.
   - `hit_test()` returned `HTTOPLEFT..HTBOTTOM` on the 8 px (DPI-scaled) outer border and **`HTCAPTION` across the entire interior** (and across the entire window when maximized).
   - Clicking anywhere inside the mirror therefore activated `PinGleamOffRecordHost` (stealing keyboard focus from the source app) and initiated a Windows caption drag (`SC_MOVE`). Double-clicking maximized/restored the host.
   - No mouse click, drag, move, double-click, or keyboard input reached the source.
   - Only vertical `WM_MOUSEWHEEL` was forwarded, using `GetWindowRect` (which includes Windows' invisible resize border) and `CWP_SKIPTRANSPARENT` (which skipped Chromium/Electron's `Chrome_RenderWidgetHostHWND` because it carries `WS_EX_TRANSPARENT = 0x20`).

## 2. Design Space Evaluated

### Keyboard Routing
- **Chosen approach: Real OS foreground focus on the parked source window + activatable focus-handoff mirror host (`WS_EX_TOOLWINDOW` + `SWP_NOACTIVATE` on redraws, without `WS_EX_NOACTIVATE`).**
  - Originally `Host::new` set `WS_EX_NOACTIVATE`, expecting `WM_MOUSEACTIVATE` to fall back to `MA_ACTIVATE` -> `WM_ACTIVATE` when Windows' foreground lock refused `SetForegroundWindow(source)`. Owner testing on real desktops revealed that Win32 ignores `MA_ACTIVATE` on a `WS_EX_NOACTIVATE` window, so clicking the mirror from another app never activated `host` and never handed foreground focus to `source`.
  - Removing `WS_EX_NOACTIVATE` from `PinGleamOffRecordHost` (while keeping `WS_EX_TOOLWINDOW` and `SWP_NOACTIVATE` on `Host::draw`) makes the handoff reliable: if `source` is already foreground or `SetForegroundWindow(source)` succeeds immediately in `WM_MOUSEACTIVATE`, `host` returns `MA_NOACTIVATE` (zero activation flicker). Otherwise `host` returns `MA_ACTIVATE`, Windows grants PinGleam foreground rights on the click, and `WM_ACTIVATE` immediately hands foreground focus to `source` via `SetForegroundWindow(source)`.
  - Once `source` is the OS foreground window, hardware keyboard input, IME composition, dead keys, modifiers (`Ctrl+C/V/Z/A/F/S`), and app shortcuts go directly from `win32k` to `source` — regardless of whether `source` uses classic Win32, WinUI 3 / XAML Islands, Electron, or Chromium.
  - Because `host` has `WS_EX_TOOLWINDOW`, `host` stays out of Alt-Tab while `source` remains in Alt-Tab and on the taskbar. Alt-Tabbing to `source` focuses it for typing while the mirror remains visible on top.
  - **Stray-key safety net**: `host` does not run `TranslateMessage`. If a `WM_KEYDOWN` / `WM_KEYUP` / `WM_SYSKEYDOWN` / `WM_SYSKEYUP` / `WM_CHAR` message ever lands on `host` (e.g., during a brief focus-handoff window or on a non-active private test desktop), `host` re-attempts `SetForegroundWindow(source)` and forwards the message via `PostMessageW` to `GetGUIThreadInfo(source_tid).hwndFocus` (falling back to `source`). When `source` is foreground, Windows never sends keys to `host`, so double characters cannot occur.

### Mouse Routing Options Evaluated

1. **Option (a): Coordinate-mapped `PostMessageW` to the source / child HWND — CHOSEN (best reliable mechanism without capture leaks).**
   - **Geometry discovery (critical):** In the spike, `DwmQueryThumbnailSourceSize` returned `502×371` for a `520×380` `WS_OVERLAPPEDWINDOW` at 150% DPI — matching `DWMWA_EXTENDED_FRAME_BOUNDS` (`[109, 100, 611, 471]`), **not** `GetWindowRect` (`[100, 100, 620, 480]`). Mapping host thumbnail destination rect -> `DWMWA_EXTENDED_FRAME_BOUNDS` (falling back to `GetWindowRect` if DWM returns stale/invalid bounds) eliminates the 7–9 px invisible frame offset.
   - **Target resolution differs between clicks and wheel:**
     - Clicks/moves/double-clicks (`WM_MOUSEMOVE`, `WM_L/R/MBUTTONDOWN/UP/DBLCLK`, `WM_XBUTTONDOWN/UP`): walk `ChildWindowFromPointEx(..., CWP_SKIPINVISIBLE | CWP_SKIPDISABLED | CWP_SKIPTRANSPARENT)`. This lands on classic Win32 controls (`Edit`, `Button`), Win11 Notepad's `RichEditD2DPT`, and skips Chromium/Electron's `WS_EX_TRANSPARENT` `Chrome_RenderWidgetHostHWND` so clicks hit `Chrome_WidgetWin_1` (where Chromium/Electron actually processes mouse input).
     - Wheel (`WM_MOUSEWHEEL`, `WM_MOUSEHWHEEL`): prefer the non-transparent child first, and when that stops at a top-level window with a visible, enabled child under the point when `CWP_SKIPTRANSPARENT` is omitted (such as `Chrome_RenderWidgetHostHWND`, while still skipping disabled `Intermediate D3D Window`), target that child.
   - **Title bar dragging vs client interaction (`WM_NCHITTEST`):**
     - Outer 8 px (DPI-scaled) border (when unmaximized) stays `HTTOPLEFT..HTBOTTOM` for native resizing.
     - Holding `Alt` returns `HTCAPTION` anywhere as a guaranteed drag escape hatch.
     - Otherwise, `SendMessageTimeoutW(source, WM_NCHITTEST, ..., SMTO_ABORTIFHUNG | SMTO_BLOCK, 25ms)` asks the source what lives under the mapped point:
       - `HTCAPTION` -> mirror returns `HTCAPTION` (native drag, Aero Snap, double-click maximize/restore).
       - `HTMINBUTTON` / `HTMAXBUTTON` / `HTCLOSE` -> handled cleanly on left-button release (minimize hides host + minimizes source; maximize toggles host + source 1:1; close posts `WM_SYSCOMMAND(SC_CLOSE)`).
       - `HTCLIENT` (and everything else) -> mirror returns `HTCLIENT` and forwards mouse events.
       - Timeout on a hung app falls back to a 32 px (DPI-scaled) top drag strip so the mirror never becomes unmovable.
   - **Drag selection & capture:** `WM_L/R/MBUTTONDOWN` records the pressed child target and calls `SetCapture(host)`, forwarding `WM_MOUSEMOVE` (throttled to avoid 1000 Hz queue floods) and `WM_*BUTTONUP` to that same target, then releasing capture.
   - **DPI awareness:** Converts physical screen coords to the target HWND's client space, scaling when a legacy DPI-unaware target's logical client size differs from its physical client size.

2. **Option (b): Temporarily move the source under the cursor and inject `SendInput` — REJECTED (not viable).**
   - **Capture leak:** `SendInput` pointer coordinates are bounded to the virtual desktop. Moving `source` under the on-screen cursor places `source` directly inside the captured monitor rectangle for 16–50+ ms (1–3+ frames at 60 fps) per click, exposing private notes to WGC / DXGI Desktop Duplication / BitBlt screen shares.
   - **Cannot hide `source` during the move:** `SetWindowDisplayAffinity` fails on foreign processes. Setting `LWA_ALPHA = 0` makes the window click-through (defeating `SendInput`), and `LWA_ALPHA = 1` fails or misdraws on GPU/layered apps, flickers the DWM thumbnail, and still leaves the window geometry inside the shared desktop.
   - **Multi-monitor & crash hazards:** Moving across monitors fires `WM_DPICHANGED` layout thrashing in the target app, causes visible flashing, and risks stranding the source on-screen if PinGleam crashes mid-click.

3. **Option (c): `WM_MOUSEWHEEL` / `WM_MOUSEHWHEEL` forwarding — KEPT AND IMPROVED.**
   - Added horizontal `WM_MOUSEHWHEEL`, extended-frame coordinate mapping, and `Chrome_RenderWidgetHostHWND` resolution when `CWP_SKIPTRANSPARENT` skips it.

### Fallback UX
- Keep the existing **Touch** button (pencil icon on each active Off-record card in board and flyout) with its honest warning tooltip: *"Bring the real window back to edit. It shows in shares while it is out."*
- No new settings or speculative UI added.

## 3. Empirical Spike Results (Hidden Desktop, Windows 11 Build 26300, 150% DPI)

All spikes ran strictly inside a private `CreateDesktopW` desktop (without `DESKTOP_SWITCHDESKTOP`, no `SendInput`, no `SetCursorPos`, without disturbing the visible desktop or running `pingleam.exe`). External apps used isolated temp profiles (`--user-data-dir`) and disposable temp files.

| Target App (Parked Off-Screen) | Child HWND / Architecture | `WM_NCHITTEST` (Title bar vs Interior) | Mouse Click (`PostMessageW`) | Drag Select / Caret Move | Keyboard (Foreground / `PostMessageW`) | Mouse Wheel (`WM_MOUSEWHEEL`) | Notes & Honest Limits |
|---|---|---|---|---|---|---|---|
| **Classic Win32 Fixture** (`EDIT` + `BUTTON`) | `Button`, `Edit` | `HTCAPTION` (2) / `HTCLIENT` (1) | **Works** (`Button` click count 0 -> 1) | **Works** (`EM_GETSEL` moved `2..2` -> `32..32`) | **Works** (`"abc"` inserted, len 261 -> 264) | **Works** (first visible line `0 -> 9`) | `DwmQueryThumbnailSourceSize` = `502×371` == `DWMWA_EXTENDED_FRAME_BOUNDS` (vs `520×380` `GetWindowRect`). |
| **Windows 11 Notepad** (`11.2609.11.0`) | `NotepadTextBox` -> `RichEditD2DPT` (editor); `Microsoft.UI.Content.DesktopChildSiteBridge` (tabs/menu bar) | Empty title bar `HTCAPTION` (2), min `8`, close `20`, tabs/editor `HTCLIENT` (1) | **Editor works** (`rcCaret` `[24,24]` -> `[66,24]` -> `[192,105]`); **XAML menu/tab bar ignored** | **Works** in `RichEditD2DPT` (`rcCaret` updated on drag) | **Works** (`'Z'`/`'Q'` advanced `rcCaret` `192 -> 206 -> 220`) | **Works** (`GetScrollInfo` pos `0 -> 148`) | Text editing, caret clicks, selection, scrolling, and keyboard shortcuts (`Alt+F`, `Ctrl+T/Tab/F/S`) all work. Clicking WinUI 3 XAML menu bar / tabs via `PostMessageW` does not work (use keyboard shortcuts or Touch). |
| **Microsoft Edge** (Chromium, `--app` local telemetry page) | `Chrome_WidgetWin_1` (top-level); `Chrome_RenderWidgetHostHWND` (`WS_EX_TRANSPARENT`, destroyed when occluded off-screen on hidden desktop) | Top bar `HTCAPTION` (2) / page `HTCLIENT` (1) | **Works** on `Chrome_WidgetWin_1` (`mousemove:132,80`, `btn_click:132,80`, `mousedown:ta@152,203`) | **Works** (focuses `<textarea>` and receives pointer coords) | **Works** (`ta_keydown` + `ta_input: "initialhi!"`) | **Did not fire** when `Chrome_RenderWidgetHostHWND` was absent; Phase 0 spike confirmed `Chrome_RenderWidgetHostHWND` scrolls when present | Posting clicks to `Chrome_WidgetWin_1` (skipping `WS_EX_TRANSPARENT` RWH) delivers exact DOM clicks and focuses inputs. Keyboard scrolling (`Arrow`/`PgDn`/`Space`) works when focused. |
| **VS Code** (Electron) | `Chrome_WidgetWin_1` + `Chrome_RenderWidgetHostHWND` (`vis=true, en=true, ex=0x20`) + `Intermediate D3D Window` (`en=false`) | Empty title bar `HTCAPTION` (2) / controls & editor `HTCLIENT` (1) | **Works** on `Chrome_WidgetWin_1` (posting to `Chrome_RenderWidgetHostHWND` was ignored) | Focuses editor on `Chrome_WidgetWin_1` | **Works** (title changed `"spike_note.txt"` -> `"● spike_note.txt"`) | Routed to `Chrome_RenderWidgetHostHWND` (confirmed scrolling on Electron/Obsidian in Phase 0 spike) | Crucial finding: clicks must go to `Chrome_WidgetWin_1` (`CWP_SKIPTRANSPARENT`), whereas wheel messages must target `Chrome_RenderWidgetHostHWND` (omitting `CWP_SKIPTRANSPARENT`). |

## 4. What Still Cannot Work (and Why)

Being explicit about OS limits prevents misleading UX:

1. **WinUI 3 / XAML Islands chrome and pure UWP (`CoreWindow`) controls** (e.g., Windows 11 Notepad's File/Edit/View menu bar and tab strip, Calculator): these process compositor `WM_POINTER*` / CoreInput messages that require kernel-allocated pointer IDs and cannot be synthesized with `PostMessageW`. **Workaround:** keyboard accelerators (`Alt+F`, `Ctrl+T`, `Ctrl+Tab`, `Ctrl+F`, `Ctrl+S`) work while focused; **Touch** brings the real window back temporarily for mouse clicks on XAML chrome.
2. **Popup menus, context menus, and separate dropdown HWNDs**: a context menu spawned by a parked window is a separate top-level popup HWND (`#32768` or XAML popup) and is not part of the main window's DWM thumbnail. Right-click forwarding is still provided for in-window custom menus (web/Electron), while native OS popups may appear off-screen or require Touch.
3. **Apps polling `GetCursorPos()` / Raw Input / DirectInput**: apps that ignore `lParam` and read the physical desktop cursor position (e.g., games, some custom drag/drop or tooltip trackers) will see the on-screen cursor rather than the parked coordinate.
4. **Chromium mouse wheel when `Chrome_RenderWidgetHostHWND` is destroyed by occlusion**: Chromium tears down its legacy wheel child if it believes the window is occluded off-screen. Keyboard navigation (`PgUp`/`PgDn`/arrows) and scrollbar click/drag remain available.
5. **Elevated (admin) target windows**: UIPI blocks both pinning and `PostMessageW` from a standard-user PinGleam process.
6. **Live visible-desktop verification pending**: because `GetForegroundWindow()` returns `NULL` and `SendInput` targets only the active desktop, real hardware typing/IME and live `SetForegroundWindow` lock behavior across foreground transitions need manual verification on an interactive desktop with the built executable.

## 5. Rules & Privacy Boundary (`CLAUDE.md`)

- **No DLL injection** and **no cross-process hooks** (`SetWindowsHookEx` is not used).
- **Read-only toward app content:** PinGleam never reads other apps' text, UI Automation trees, memory, files, or pixels beyond the DWM thumbnail already displayed to the user.
- **User-initiated only:** Input is relayed strictly in response to the user's own mouse/wheel/keyboard events directed at the Off-record mirror of a window they explicitly pinned and placed Off-record.
- **All Win32 stays in `src-tauri/`** (`src-tauri/src/mirror.rs`).

## 6. Follow-up: ChatGPT Desktop & Claude Desktop Owner-Test Bugs (2026-12-20)

Owner real-desktop testing of `c056d5e` confirmed Windows 11 Notepad works (typing, clicking, scrolling), and surfaced three bugs on ChatGPT Desktop and Claude Desktop. Both apps were inspected and reproduced in a private `CreateDesktopW` test harness without touching the owner's open windows.

### App Architectures Confirmed
- **Claude Desktop** (`Claude_19.39161.4.0_x64__pzs8sxrjxfjjc\app\claude.exe`): Electron `45.7.0`, top-level `Chrome_WidgetWin_1`, `GWL_STYLE=0x14c70000` (no `WS_SYSMENU`), `GWL_EXSTYLE=0x00280100` (`WS_EX_NOREDIRECTIONBITMAP | WS_EX_LAYERED | WS_EX_WINDOWEDGE`, `LWA_ALPHA=255`), Electron `titleBarOverlay` (`WM_NCHITTEST` returns `HTMINBUTTON=8`, `HTMAXBUTTON=9`, `HTCLOSE=20`), PMv1 DPI (`pmv2=false`).
- **ChatGPT Desktop** (`OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe`): OpenAI Owl Shell / Chromium `159.0.8154.108`, top-level `Chrome_WidgetWin_1`, `GWL_STYLE=0x14c70000`, `GWL_EXSTYLE=0x00240100` (`WS_EX_NOREDIRECTIONBITMAP | WS_EX_APPWINDOW | WS_EX_WINDOWEDGE`, not initially layered), DOM buttons for Min/Close (`HTCLIENT=1`) + `HTMAXBUTTON=9` for Max/Snap, PMv2 DPI (`pmv2=true`).

### Bug 1: Cannot type in ChatGPT Desktop or Claude Desktop while Off-record is on
Two separate causes were identified:
1. **PinGleam focus-handoff bug (FIXED):** `PinGleamOffRecordHost` had `WS_EX_NOACTIVATE`. On Windows, `WS_EX_NOACTIVATE` causes the OS to ignore `MA_ACTIVATE` returned by `WM_MOUSEACTIVATE`. Whenever PinGleam was not already the foreground process (e.g., after clicking Off-record in the tray flyout which dismisses on blur, or after using another app), `SetForegroundWindow(source)` was rejected by Windows' foreground lock AND `MA_ACTIVATE` was ignored, so `WM_ACTIVATE` never fired and `source` never gained foreground focus. **Fix:** removed `WS_EX_NOACTIVATE` from `Host::new` (keeping `WS_EX_TOOLWINDOW` and `SWP_NOACTIVATE` on redraws), and stripped the newly pressed button bit on the synthetic pre-down `WM_MOUSEMOVE` so Chromium/Electron receives a clean pointer hover before `WM_*BUTTONDOWN`.
2. **Chromium / Electron `NativeWindowOcclusionTrackerWin` limit (CANNOT BE BYPASSED WITHOUT BREAKING RULES):** Empirically reproduced in a Chromium (Edge) telemetry probe on a private desktop:
   - On-screen: `document.visibilityState === "visible"`, `requestAnimationFrame` ticked continuously (`33 -> 100 -> 146`).
   - Once parked outside all monitors (`x = 2592`): Chromium's `NativeWindowOcclusionTrackerWin` immediately fired `OCCLUDED` -> `WebContents::WasHidden()` -> `document.visibilityState === "hidden"`, and **`requestAnimationFrame` froze permanently at `146`** even while posted clicks and keys did mutate the DOM (`text="hello"` -> `"helloxx"`).
   - Because Chromium's `cc::Scheduler` pauses compositing while `OCCLUDED`, DWM thumbnail frames of parked Chromium/Electron apps (ChatGPT, Claude, browsers) can visually freeze (so typed text does not repaint in the mirror), and web editors that throttle focus/input while `visibilityState === "hidden"` may defer or ignore edits.
   - Moving the source window onto a captured monitor would expose it to screen shares (violating Off-record's core invariant), and injecting DLLs or altering app launch flags violates `CLAUDE.md`. **Honest fallback:** use **Touch** for interactive visual editing in occluded Chromium/Electron apps (remembering the window appears in shares while Touch is active).

### Bug 2: Closing with the app's own X button while Off-record leaves a stuck translucent glass rectangle
- **Root cause (reproduced):** Clicking X in ChatGPT (`HTCLIENT` DOM button) or Claude (`SC_CLOSE`) calls `ShowWindow(hwnd, SW_HIDE)` (close-to-tray) rather than `DestroyWindow`. The HWND stays alive (`IsWindow == true`, `IsWindowVisible == false`, `IsIconic == false`). Previously `Host::run` only checked `IsWindow(source)` and `Board::prune()` only checked `matches()`, leaving `PinGleamOffRecordHost` stranded on screen with no live thumbnail surface behind it.
- **Fix:**
  - `Host::run` now checks `!source_exists || is_source_hidden(source_visible, source_iconic)` (`!visible && !iconic`), immediately hides and destroys the mirror host, and wakes `Board::prune()`.
  - `Windows::is_hidden` (`src-tauri/src/win.rs`) detects live, non-visible, non-minimized source windows. `Board::prune()`, `Board::apply()`, `Board::apply_all_visual()`, `stop_mirror()`, and `set_off_record()` now treat close-to-tray sources cleanly: tearing down the mirror, restoring saved placement and styles, and removing the pin from the board and recovery journal.

### Bug 3: After Off-record is turned off (and even after unpinning), Min / Max / Close buttons stop working
- **Root cause (reproduced 100% on real ChatGPT Desktop):**
  - A normal visible cycle (`Pin -> Off-record ON -> Off-record OFF -> Unpin`) preserved exact `GWL_STYLE`, `GWL_EXSTYLE`, bounds, and working DOM Min/Max/Close buttons (`IsIconic=true`, `IsZoomed=true`, `IsWindowVisible=false`).
  - The breakage reproduced specifically after close-to-tray (`SW_HIDE`, Bug 2): when PinGleam's `mirror::restore()` subsequently ran (on Off-record OFF, Unpin, or Quit), it called `SetWindowPlacement(h, &placement)` with `showCmd: SW_SHOWNOACTIVATE`. That **forcibly re-showed** a tray-dismissed Chromium/Electron window behind the app's back without updating its internal tray/window state — after which ChatGPT's Min (`IsIconic=false`), Max (`IsZoomed=false`), and Close (`IsWindowVisible=true`) buttons all became completely unresponsive!
- **Fix:**
  - `mirror::restore()` now checks `IsWindowVisible(h)` before calling `SetWindowPlacement`. When the source is not visible (`!was_visible`), it restores placement with `SW_HIDE` (never forcibly re-showing a close-to-tray window), restores non-maximized bounds without `SWP_SHOWWINDOW`, and verifies readback directly via `bounds()` / `window_placement()` + `!IsWindowVisible()`.
  - Visible restores and `topmost_raw` now include `SWP_FRAMECHANGED` so DWM and Chromium recalculate non-client frame metrics (`WM_NCCALCSIZE`) cleanly after style/position changes.
  - Regression tests added in `src-tauri/src/mirror/tests.rs`: `hidden_source_detection_and_restore_show_cmd_rules`, `prune_restores_hidden_to_tray_pin_and_clears_journal`, `hidden_desktop_off_record_close_to_tray_closes_mirror_and_restores_exact_state`, and `hidden_desktop_off_record_restore_preserves_exact_styles_and_caption_buttons` (covering both non-layered ChatGPT-like and pre-layered `LWA_ALPHA=255` Claude-like windows).

## 7. Chromium / Electron Off-Screen Occlusion Investigation (2026-12-20)

Owner real-desktop testing of `1e53cba` confirmed:
- **Windows 11 Notepad** works end-to-end (typing, clicking, scrolling, live mirror updates).
- **ChatGPT Desktop** and **Claude Desktop** accept keyboard input while Off-record is on, **but the mirror shows no visual change** (typing, Enter) until Off-record is turned off — making Off-record interactive input unusable for stock Chromium/Electron apps.

We investigated all options allowed under `CLAUDE.md` (no DLL injection, no editing other apps' files or memory, source window must never appear in a screen share) across our own freshly launched, isolated copies of **Microsoft Edge** (`159.0.4402.72`), **Google Chrome** (`159.0.8154.112`), **VS Code** (`1.132.0`), **Claude Desktop** (`19.39161.4`, Electron `45.7.0`), and **ChatGPT Desktop** (`159.0.8154.108`, OpenAI Owl Shell / Chromium `159`), all on a private `CreateDesktopW` desktop (`2560×1600`, 150% DPI) without touching the owner's open windows or running PinGleam.

### Calibration
On Edge and Chrome running a local telemetry page (animated `<canvas>` + `<textarea>` reporting `document.visibilityState` and `requestAnimationFrame`), `PrintWindow(hwnd, dc, PW_RENDERFULLCONTENT)` was verified **not** to wake an occluded compositor: when parked at `x = 2592` (`desktop.right + 32`) with no flags, `visibilityState` became `"hidden"`, `rAF` froze at `delta = 0`, and `PrintWindow` pixel hashes stayed completely frozen (`px_chg = false`). When unoccluded, `rAF` ran at ~164 fps and `PrintWindow` pixel hashes updated continuously (`px_chg = true`).

### Option 1: User-Chosen Chromium Launch Switches (Documented Tip Only)
Tested each switch on isolated instances parked at `x = 2592` (`desktop.right + 32`). PinGleam would **never** modify shortcuts or inject flags; this would only be an optional tip the user chooses to pass when launching an app.

| App (version / engine) | Baseline (`none`, parked +32 px) | `--disable-features=CalculateNativeWinOcclusion` | `--disable-backgrounding-occluded-windows` | `--disable-renderer-backgrounding` (alone) | All 3 combined |
|---|---|---|---|---|---|
| **Microsoft Edge** (`159.0.4402.72`, Chromium 159) | **Frozen** (`vis=hidden`, `rAF=0`, `px_chg=false`) | **Live** (`vis=visible`, `rAF=+164/s`, `px_chg=true`) | **Live** (`vis=visible`, `rAF=+165/s`, `px_chg=true`) | **Frozen** (`vis=hidden`, `rAF=0`, `px_chg=false`) | **Live** (`vis=visible`, `rAF=+164/s`, `px_chg=true`) |
| **Google Chrome** (`159.0.8154.112`, Chromium 159) | **Frozen** (`vis=hidden`, `rAF=0`, `px_chg=false`) | **Live** (`vis=visible`, `rAF=+165/s`, `px_chg=true`) | **Live** (`vis=visible`, `rAF=+164/s`, `px_chg=true`) | **Frozen** (`vis=hidden`, `rAF=0`) | **Live** (`vis=visible`, `rAF=+165/s`, `px_chg=true`) |
| **VS Code** (`1.132.0`, Electron) | **Live in pixel probe** (`idle_stable=true`, `parked_px_chg=true`, `unpark_jump=false`) | **Live** (`flag_in_cmdline=true`; `Code.exe` passes it to Electron with a benign warning; also supported via user `argv.json`) | **Live** (`Code.exe` passes it to Electron with a benign warning) | **Live** (same as baseline) | **Live** |
| **Claude Desktop** (`19.39161.4`, Electron `45.7.0`, MSIX) | **Frozen** (`parked_px_chg=false`, `unpark_jump=true` — reproduced owner bug) | **Live** (`parked_px_chg=true`, `unpark_jump=false`) | **Live** (`parked_px_chg=true`, `unpark_jump=false`) | **Frozen** (`parked_px_chg=false`, `unpark_jump=true`) | **Live** (`parked_px_chg=true`, `unpark_jump=false`) |
| **ChatGPT Desktop** (`159.0.8154.108`, Owl Shell / Chromium 159, MSIX) | **Frozen** (`parked_px_chg=false`, `unpark_jump=true` — reproduced owner bug) | **Live** (`p_stable=true`, `parked_px_chg=true` in settled Round 2; Round 1 was inconclusive before settle) | **Live** (`parked_px_chg=true` in both rounds) | **Frozen** (`parked_px_chg=false`, `unpark_jump=true`) | **Live** (`p_stable=true`, `parked_px_chg=true`) |

**Key takeaways for Option 1:**
- **`--disable-backgrounding-occluded-windows`** is the most consistent single switch across all tested apps (Chrome, Edge, Claude Desktop, ChatGPT Desktop) and is Chromium's standard automation switch (`kDisableBackgroundingOccludedWindowsForTesting`). **`--disable-features=CalculateNativeWinOcclusion`** also works today across all tested builds, though Chromium has previously discussed retiring that feature flag. **`--disable-renderer-backgrounding`** alone does **not** prevent occlusion freezing.
- **Usability friction (why this is only a power-user tip, not a general fix):**
  1. Single-instance apps (Chrome, Edge, Claude, ChatGPT) ignore flags if an instance is already running — the user must completely quit the app (including system tray) and relaunch with the switch.
  2. **Claude Desktop** and **ChatGPT Desktop** are MSIX-packaged apps without normal editable Start Menu `.lnk` targets. Both expose Windows App Execution Aliases in `%LOCALAPPDATA%\Microsoft\WindowsApps\` (`claude-desktop.exe`, `chatgpt-desktop.exe`). Direct `app\claude.exe` and `app\ChatGPT.exe` honored the flags in our isolated tests; MSIX alias flag passthrough (`claude-desktop.exe --disable-backgrounding-occluded-windows` / `chatgpt-desktop.exe --disable-backgrounding-occluded-windows`) and live DWM mirror repainting with those flags still require a quick visible-desktop check when the owner's copies are closed.

### Option 2: Parking Position & Geometry Tricks (No CLI Flags)
Tested on Edge, Chrome, VS Code, Claude Desktop, and ChatGPT Desktop (with zero CLI flags):

1. **Zero-overlap edges outside all monitors — ALL FAIL:**
   - `far_right_+32` (`left = 2592`), `flush_right_win_0px` (`left = 2560`), `flush_left_win_0px` (`right = 0`), `flush_bottom_0px` (`top = 1600`), `flush_top_0px` (`bottom = 0`), `corner_br_0px` (`2560, 1600`), and `far_negative_-20000`: **all marked `OCCLUDED`** (`vis=hidden`, `rAF=0`, `parked_px_chg=false`) on Edge, Chrome, Claude Desktop, and ChatGPT Desktop.
2. **1 px non-painted Win32 resize-border overlap (`win.left = desktop.right - 1`, `DWMWA_EXTENDED_FRAME_BOUNDS.left = desktop.right + 8`) — WORKS ON SOME APPS, FAILS ON CHATGPT, RISKY:**
   - Edge, Chrome, VS Code, and Claude Desktop all have a **9 px non-painted Win32 resize border** at 150% DPI (`insets=(L:9, R:9, B:9)` between `GetWindowRect` and `DWMWA_EXTENDED_FRAME_BOUNDS`).
   - Because Chromium's `WindowOcclusionCalculator` intersects its own **`GetWindowRect`** (not `DWMWA_EXTENDED_FRAME_BOUNDS`) with the monitor region, placing `win.left = 2559` (so `ext.left = 2568`, 8 px outside the 2560-wide monitor) kept **Edge**, **Chrome**, and **Claude Desktop** unoccluded (`vis=visible`, `rAF=+131..132`, `parked_px_chg=true`, `unpark_jump=false`), even with `WS_EX_TRANSPARENT` set so the mouse cannot hit the 1 px resize edge.
   - **HOWEVER, this completely fails on ChatGPT Desktop:** ChatGPT Desktop (`OpenAI.Codex`, Owl Shell) has **`insets=(L:0, R:0, B:0)`** (`GetWindowRect == DWMWA_EXTENDED_FRAME_BOUNDS`). At `x = 2560` (0 px inside) ChatGPT is frozen; at `x = 2559`, **`ext.left = 2559`**, placing **1 visible pixel of ChatGPT inside the captured monitor area** (violating the capture-exclusion invariant).
   - **Recommendation: Do NOT ship the 1 px border overlap.** Even for apps with 9 px insets, it fails on ChatGPT (and any 0-inset borderless Chromium/Electron app), removes PinGleam's 32 px safety margin against DWM drop-shadow pixels or Windows monitor/DPI clamping onto the shared edge, and breaks immediately if Chromium changes its own-window occlusion check to `DWMWA_EXTENDED_FRAME_BOUNDS`.
3. **Win32 paint / activation messages while parked (`RedrawWindow`, `WM_NCACTIVATE`, `WM_ACTIVATE`):**
   - **Fails** (`vis=hidden`, `rAF=0`, `px_chg=false` on Edge and Chrome).

### Option 3: Other Allowed Mechanisms Evaluated
- **On-screen `WS_EX_LAYERED` + `LWA_ALPHA = 0` (0% opacity on monitor):** Chromium stays `vis=visible` (`rAF=+132..165`), **but NOT viable**: (a) `DwmRegisterThumbnail` multiplies by the source window's layered alpha, making the mirror thumbnail blank (which is why `mirror.rs` forces source opacity to 100% while mirroring); (b) placing the real window on-screen at `alpha = 0` risks flashing private content onto a live screen share if the app resets `WS_EX_LAYERED`/`LWA_ALPHA` or on crash.
- **On-screen empty `SetWindowRgn(0, 0, 0, 0)`:** Chromium stays `vis=visible` (`rAF=+129..132`), **but `px_chg = false`** — clipping the window to an empty region prevents updated pixels from compositing.
- **`DwmSetWindowAttribute(source, DWMWA_CLOAK, &TRUE)`:** Blocked by Windows on foreign processes (**`HRESULT(0x80070005)` `E_ACCESSDENIED`**), and Chromium treats cloaked windows as `HIDDEN` anyway.
- **Windows Virtual Desktops (`IVirtualDesktopManager`):** Windows cloaks windows on inactive virtual desktops (`DWM_CLOAKED_SHELL`), which Chromium treats as `HIDDEN`/`OCCLUDED`, and requires a pre-existing second virtual desktop.
- **User-chosen Windows Registry policy (`WindowOcclusionEnabled = 0` under `HKCU\Software\Policies\Google\Chrome` or `Microsoft\Edge`):** Valid user-chosen setting for **Chrome and Edge only** (never touched by PinGleam), but does **not** apply to Electron apps (Claude Desktop, VS Code) or Owl Shell (ChatGPT Desktop).
- **External `Windows.Graphics.Capture`:** Chromium's `NativeWindowOcclusionTrackerWin` only exempts windows when Chromium's own internal `WebContents::IncrementCapturerCount()` is active, not when an external app captures the HWND — so WGC receives the same frozen frames from an occluded compositor.
- **Indirect Display Driver (virtual monitor):** Requires an admin-installed signed kernel/UMDF display driver and adds a phantom monitor; outside PinGleam's zero-driver Store/portable scope.

### Proposed Smallest Honest Product Behaviour (Not Built Yet)
Because **no zero-config, zero-leak Win32 trick keeps all parked Chromium/Electron windows repainting** (especially ChatGPT Desktop), the smallest honest behaviour is:
1. **Detect Chromium/Electron windows using data PinGleam already snapshots:** `Original.class_name.starts_with("Chrome_WidgetWin_")` (zero new Win32 calls, zero process or content inspection).
2. **Show a short, honest inline hint only while Off-record is active on a `Chrome_WidgetWin_*` pin** (keeping the glass UI nearly wordless), e.g., next to the existing **Touch** button: *"Preview may pause — use Touch to edit."* Keep keyboard/click/scroll forwarding enabled (it works out of the box for Notepad/Win32/RichEdit, and works for Chromium/Electron apps when the user chooses to launch them with `--disable-backgrounding-occluded-windows`).
3. **Optionally document the user-chosen launch flag tip** (`--disable-backgrounding-occluded-windows`, after fully quitting the app from the tray) in `README.md` / docs once verified live with the MSIX aliases (`claude-desktop.exe` and `chatgpt-desktop.exe`) on a visible desktop.
4. **Do not implement** the 1 px resize-border overlap or any on-screen `LWA_ALPHA = 0` workaround.

## 8. "Restart live" for Chromium / Electron Apps in Off-record (2026-12-20)

Following owner live confirmation that ChatGPT Desktop started via `chatgpt-desktop.exe --disable-backgrounding-occluded-windows` updates live in Off-record, PinGleam now implements one-click **Restart live** (target 0.1.2) so users never have to type launch flags.

### Implementation Summary (`src-tauri/src/relaunch.rs`, `core.rs`, `shell.rs`, `ui/`)
1. **Detection (`is_chromium_class`):** Strictly matches `Chrome_WidgetWin_*` on the snapshotted window class (`Original.class_name`). Non-Chromium apps never show the button.
2. **Process tracking without memory/command-line inspection (`LiveTracker`):** Tracks `(pid, GetProcessTimes creation_time)` for processes PinGleam itself launched with `--disable-backgrounding-occluded-windows` plus short-lived pending-launch matching for newly spawned main windows. Never reads other processes' memory or command lines, and never edits shortcuts, files, or registry keys.
3. **One-click close/end (`RestartJob`, revised after `f69d1ca`):**
   - Restart live is consent to close and, after the 3 second grace, end the selected app instance. There is no second confirmation.
   - Save the effects and release the old pin before posting `WM_CLOSE`. The synthetic busy card belongs to the restart job, so hidden-source pruning cannot discard the restart.
   - Close only visible/minimized user windows. Hidden helper HWNDs can own tray icons and must not receive `WM_CLOSE`.
   - Track the selected same-executable process tree by PID, parent PID and creation time; refresh it during grace and before ending it. End the root and captured renderers, then require them to have exited before launching. Separately parented instances and different executable paths are excluded.
   - Any failure after closing invokes the app's normal launcher without the live flag, preferring an MSIX execution alias when present. Wait for a visible main window, then leave an unpinned card with one short error and Dismiss. Never recover Electron with external `ShowWindow`. A failed normal launcher or recovery timeout is logged and shows "Couldn't reopen app."; arbitrary OS/app failure cannot be guaranteed recoverable.
   - Unpin/Unpin all cancellation and controlled exit use the same normal recovery path, serialized against process termination/relaunch. Remembered auto-pin is suppressed during recovery.
4. **Relaunch & MSIX argument delivery (`plan_launch`, `find_app_execution_alias`, `execute_launch`):**
   - **Normal Win32 executables** (Edge, Chrome, VS Code): `CreateProcessW` with `--disable-backgrounding-occluded-windows`.
   - **MSIX / packaged apps** (`\WindowsApps\` or `GetApplicationUserModelId`): `Windows.FullTrustApplication` MSIX apps (ChatGPT Desktop, Claude Desktop) can ignore raw CLI args under `IApplicationActivationManager::ActivateApplication`, whereas Windows App Execution Aliases (`%LOCALAPPDATA%\Microsoft\WindowsApps\<PFN>\*.exe`, resolved via `FSCTL_GET_REPARSE_POINT` / `IO_REPARSE_TAG_APPEXECLINK` matching AUMID or `(PackageFamilyName, exe_name)`) deliver `--disable-backgrounding-occluded-windows` directly to `WinMain` with full MSIX package identity. `plan_launch` therefore prefers the resolved App Execution Alias when arguments are needed, and falls back to `IApplicationActivationManager::ActivateApplication(aumid, args)` when no alias exists.
   - After launch, PinGleam discovers the new `Chrome_WidgetWin_*` main window, waits 250 ms (`RELAUNCH_SETTLE`) for initial style setup, records its `(pid, creation_time)` as live, and re-pins it with the same opacity, click-through, and Off-record on.
5. **Remembered dimmed rows (`open_remembered`):** `RememberRule` now persists `chromium` (and optional `aumid`). Dimmed rows expose one compact open icon button (**"Open live"** when Off-record + Chromium, **"Open"** otherwise) that launches remembered Chromium Off-record apps directly with `--disable-backgrounding-occluded-windows` and marks the resulting window live on auto-pin.

### Historical Two-Step Real-App Verification (Private `CreateDesktopW` Desktop, Isolated `--user-data-dir`, Owner Windows Untouched)

| App | Launch Route Verified | `WM_CLOSE` Behaviour | Baseline Parked (no flag) | After "Restart live" (parked + Off-record on) |
|---|---|---|---|---|
| **Microsoft Edge** | `CreateProcessW` (`msedge.exe --disable-backgrounding-occluded-windows`) | Exited cleanly (no "End app?" needed) | Frozen (`px_changed=false`) | **Live** (`repainted_live=true`, re-pinned with Off-record on) |
| **VS Code** | `CreateProcessW` (`Code.exe --disable-backgrounding-occluded-windows`) | Exited cleanly (no "End app?" needed) | Live in pixel probe | **Live** (`repainted_live=true`, typed text changed title to `● vscode_probe.txt - Visual Studio Code`) |
| **ChatGPT Desktop** (`OpenAI.Codex_2p2nqsd0c76g0!App`) | App Execution Alias (`chatgpt-desktop.exe --disable-backgrounding-occluded-windows`, resolved dynamically from `IO_REPARSE_TAG_APPEXECLINK`) | Close-to-tray -> stayed alive past 3 s -> `ConfirmEnd` -> ended cleanly on confirm | Frozen (`px_changed=false`) | **Live** (`repainted_live=true`, re-pinned with Off-record on) |
| **Claude Desktop** (`Claude_pzs8sxrjxfjjc!Claude`) | App Execution Alias (`claude-desktop.exe --disable-backgrounding-occluded-windows`, resolved dynamically; verified flag delivered to `Claude.exe`) | Close-to-tray -> stayed alive past 3 s -> `ConfirmEnd` -> ended cleanly on confirm | Frozen (`s_after_resize non_bg=0`, `input_chg=false`) | **Live** (`s_after_resize non_bg=35,016`, `input_chg=true` on parked click/typing) |

### One-click Revision Verification
The new close-to-tray fixture runs on a private never-shown desktop, uses the actual process-tree/launch/discovery/pinning helpers, confirms normal app-owned recovery, and preserves a separate same-executable instance. Native mirror fixtures cover hidden-source Unpin, Off-record off, Unpin all/quit cleanup and startup recovery, including a source that hides reentrantly during restoration. Foreign-source showing placement calls were removed: visible sources move without `SWP_SHOWWINDOW` and restore maximization through their own system-command path; hidden placement always specifies `SW_HIDE`. See [Windows placement coordinate semantics](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-windowplacement) for why maximized normal bounds need workspace-to-screen conversion before `SetWindowPos`. The six headless UI suites cover busy and failed cards. See the newest Restart live section in `HANDOFF.md` for exact checks and build hash.

The table above belongs to the earlier two-step implementation; it does not verify this revised flow on Claude or ChatGPT.

### Not Verified on Visible Desktop Yet
- Live visible-desktop DWM thumbnail repainting and interactive clicking of the real board/flyout **Restart live** / remembered **Open live** buttons against a running `pingleam.exe` (skipped while the owner's desktop session and `pingleam.exe` PID 28392 are active).
- `IApplicationActivationManager::ActivateApplication` fallback path against an MSIX Chromium app that has no App Execution Alias (unit-tested in `plan_launch`, not triggered by ChatGPT or Claude because both expose App Execution Aliases).
