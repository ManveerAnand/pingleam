# How Off-record works

I wanted to use a familiar notes app as a teleprompter. OBS or a camera app could handle the recording; the script could stay in Notepad, Obsidian or the editor it was written in. I built PinGleam to keep that window above the recording app or slides.

Using the existing window also keeps a formatted outline or checklist in its original app. PinGleam doesn't need to import the script or reproduce the editor. Ordinary pinning changes the notes window's z-order and styles. Off-record needs another window entirely.

Off-record relies on OS capture exclusion. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. Capture methods outside that mechanism can still include the window.

This post follows the Rust implementation at source revision `c4a5707`. The published v0.1.0 installer has an Off-record minimize issue and a rare self-close under investigation. Source changes described here don't establish that either issue is fixed in the release.

## Start with window ownership

For ordinary pinning, `src-tauri/src/win.rs` uses `SetWindowPos` with `HWND_TOPMOST`. Opacity uses `WS_EX_LAYERED` and `SetLayeredWindowAttributes`; click-through adds `WS_EX_TRANSPARENT`. Those changes operate on the existing window, within Windows' permission limits.

Capture exclusion has a different ownership rule. Microsoft's [SetWindowDisplayAffinity documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowdisplayaffinity) requires a top-level window belonging to the calling process. PinGleam doesn't own Notepad's window, so it can't apply `WDA_EXCLUDEFROMCAPTURE` directly to it.

Off-record therefore creates a native host that PinGleam owns. DWM draws the source into that host. The capture-exclusion setting applies to the host; the original window is moved outside the virtual desktop.

## A DWM thumbnail as the display surface

`src-tauri/src/mirror.rs` contains the host and its lifetime management. `Host::new` creates a top-level window with `CreateWindowExW`. The board and tray controls use Tauri 2 and WebView2; this display surface uses Win32 directly.

These lines come from `Host::new`, after host setup:

```rust
SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).map_err(error)?;
protected(hwnd)?;
let thumbnail =
    DwmRegisterThumbnail(hwnd, handle(host.state().tracking.source)).map_err(error)?;
host.state().thumbnail.set(thumbnail);
```

The order matters. The host receives capture exclusion before its first displayed frame. `protected` reads the affinity back with `GetWindowDisplayAffinity` and returns an error if Windows doesn't confirm the requested value. That checks the setting, not every recorder's output.

[DwmRegisterThumbnail](https://learn.microsoft.com/en-us/windows/win32/api/dwmapi/nf-dwmapi-dwmregisterthumbnail) establishes a source-to-destination relationship. DWM draws the live view; the app doesn't repeatedly take screenshots or extract the source's text. The destination belongs to PinGleam, which satisfies that API's ownership requirement too.

`Host::draw` passes a destination rectangle and opacity through `DwmUpdateThumbnailProperties`. Its flags are `DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY`. The host's layered-window alpha starts at 255; the thumbnail's opacity carries the user's fade setting. The source is reset to full opacity and ordinary pointer handling while parked, so its old settings don't also fade the copy.

## Keep the source drawing

Minimizing the source isn't a dependable way to keep a live DWM view updating. PinGleam keeps it restored and moves it beyond the virtual desktop instead.

In `mirror.rs`, `parking` considers the entire virtual desktop, including negative monitor origins. It tries positions beyond its edges with a 32-pixel gap. Candidate coordinates must fit signed 16-bit values because forwarded mouse-wheel messages pack coordinates that way.

`park_with_size` uses `SetWindowPos`, then checks the actual rectangle. Some apps can refuse or undo a move. If the source doesn't stay outside the desktop, startup fails and restoration is attempted. A requested position alone isn't enough evidence to continue.

The visible host has its own drag and resize behavior. `WM_NCHITTEST` uses `GetDpiForWindow` to choose resize borders. The `Anchor` bookkeeping tracks the ratio between the host and source sizes because the parked source can have a different DPI from the on-screen host. Resizing the source lets its app reflow content to the new dimensions. Moving, resizing and restoring have to keep those coordinate systems in agreement.

## Save placement before moving anything

A crash after moving the source could leave the user's notes beyond the monitors. Recovery therefore starts before the move.

`Board::set_off_record` snapshots placement and calls `begin_mirror`. This excerpt is from the start of `begin_mirror` in `mirror.rs`:

```rust
self.pins[i].placement = Some(placement);
if let Err(e) = self.persist() {
    self.pins[i].placement = None;
    return Err(e);
}
```

Only after that succeeds does the startup closure park the source and start the mirror. If startup fails, `stop_mirror` attempts to restore the placement. A restore failure retains recovery data.

The journal lives in `restore.json`. `src-tauri/src/store.rs` writes a temporary file, calls `sync_all`, closes it, then renames it over the destination. It retries selected Windows access and sharing errors. `src-tauri/src/core.rs` stores original styles and optional mirror placement through the `Journal` trait; the `Windows` trait provides the operations needed to exercise failure paths in tests.

On recovery, `win.rs` checks that the HWND still exists and matches the saved PID and window class. Windows can reuse handles, so a saved HWND by itself is insufficient. Recovery retries restoration for matching surviving windows; it cannot bring back an app that has closed.

The host has cleanup too. `Drop for Host` unregisters the thumbnail with `DwmUnregisterThumbnail`, stops its timer, and destroys the host window. Source restoration remains a separate responsibility from releasing the display surface.

## Editing and scrolling

The copy is a picture. Clicking a text cursor into it would require a broader input-forwarding system, with app-specific behavior and focus problems.

PinGleam uses Touch for editing. `Board::touch_source` stops the mirror, restores the real window, disables click-through for editing, and requests foreground focus. The source is now included in captures. Turn Off-record on again after editing. A recording workflow has to account for that transition.

Wheel scrolling has a narrower implementation. `wheel` maps a point from host coordinates into the parked source, checks the PID, walks child windows, and posts `WM_MOUSEWHEEL` to the matching target. Some apps accept that; others don't. Touch is the fallback when scrolling doesn't reach the intended control.

## Why I kept injection out

DLL injection would put code inside another process to call window APIs there. It would also make this utility depend on another app's internals and complicate updates and debugging.

PinGleam keeps its code in its own process. DWM supplies the display, and Win32 calls manage styles and placement. Editing goes back to the source app through Touch. The mirror itself can't take text input.

## Test the capture you will use

Microsoft documents display affinity as a restriction for supported OS capture features, without a guarantee against every capture route. A camera or phone pointed at the display still records what it sees. A capture path outside the Windows exclusion mechanism may include the host.

The project's footage uses Windows desktop capture and a local Chrome screen-share receiver. The presenter's half of the comparison is a matched control take with Off-record off, as documented in [media/README.md](https://github.com/ManveerAnand/pingleam/blob/main/media/README.md). It isn't evidence of a verified remote meeting call.

Before presenting, make a short recording or check with an actual viewer. Include the Touch transition. For code review, I'd start with [mirror.rs](https://github.com/ManveerAnand/pingleam/blob/c4a57079262570d522af4dea3de8fc25eb1f86ae/src-tauri/src/mirror.rs), then [core.rs](https://github.com/ManveerAnand/pingleam/blob/c4a57079262570d522af4dea3de8fc25eb1f86ae/src-tauri/src/core.rs), [store.rs](https://github.com/ManveerAnand/pingleam/blob/c4a57079262570d522af4dea3de8fc25eb1f86ae/src-tauri/src/store.rs) and [win.rs](https://github.com/ManveerAnand/pingleam/blob/c4a57079262570d522af4dea3de8fc25eb1f86ae/src-tauri/src/win.rs). The [diagnostic notes](https://github.com/ManveerAnand/pingleam/blob/main/docs/QUIT-DIAGNOSTICS.md) separate the self-close evidence from the unproven explanations.

PinGleam is MIT licensed and Windows 11 x64 only. The [Microsoft Store package](https://apps.microsoft.com/detail/9PF1BBPR810R) is signed by Microsoft; the alternate [GitHub installer](https://github.com/ManveerAnand/pingleam/releases/tag/v0.1.0) is unsigned and may trigger SmartScreen.
