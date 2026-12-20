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
