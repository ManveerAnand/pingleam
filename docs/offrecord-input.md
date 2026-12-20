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
- **Chosen approach: Real OS foreground focus on the parked source window + non-activating mirror host (`WS_EX_NOACTIVATE` + `WM_MOUSEACTIVATE` -> `MA_NOACTIVATE`).**
  - Because `PinGleamOffRecordHost` is `WS_EX_TOPMOST` and `WS_EX_NOACTIVATE`, clicking inside the mirror transfers Windows foreground focus directly to the parked `source` via `SetForegroundWindow(source)` (with an automatic fallback to `MA_ACTIVATE` -> `WM_ACTIVATE` -> `SetForegroundWindow(source)` if Windows' foreground lock refuses activation from a non-foreground process).
  - Once `source` is the OS foreground window, hardware keyboard input, IME composition, dead keys, modifiers (`Ctrl+C/V/Z/A/F/S`), and app shortcuts go directly from `win32k` to `source` — regardless of whether `source` uses classic Win32, WinUI 3 / XAML Islands, Electron, or Chromium.
  - Because `host` has `WS_EX_TOOLWINDOW`, `host` stays out of Alt-Tab while `source` remains in Alt-Tab and on the taskbar. Alt-Tabbing to `source` focuses it for typing while the mirror remains visible on top.
  - **Stray-key safety net**: `host` does not run `TranslateMessage`. If a `WM_KEYDOWN` / `WM_KEYUP` / `WM_SYSKEYDOWN` / `WM_SYSKEYUP` / `WM_CHAR` message ever lands on `host` (e.g., during a brief focus-handoff window or on a non-active hidden desktop in tests), `host` re-attempts `SetForegroundWindow(source)` and forwards the message via `PostMessageW` to `GetGUIThreadInfo(source_tid).hwndFocus` (falling back to `source`). When `source` is foreground, Windows never sends keys to `host`, so double characters cannot occur.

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
