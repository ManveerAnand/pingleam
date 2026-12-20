//! Off-record uses a PinGleam-owned DWM destination. Its latest placement
//! crosses a restart. A recovered pin has no live mirror.
use super::{Board, Effect, Hwnd, Journal, Original, Pin, Result, Windows};
use crate::win::{foreground, handle};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    ffi::c_void,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicU8, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::Threading::GetCurrentThreadId,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{BOOL, Error, PCWSTR, w},
};

#[link(name = "user32")]
unsafe extern "system" {
    fn GetThreadDesktop(dw_thread_id: u32) -> *mut c_void;
    fn SetThreadDesktop(h_desktop: *mut c_void) -> i32;
}

const HOST_CLASS: PCWSTR = w!("PinGleamOffRecordHost");
const DRAG_SYNC_TIMER: usize = 1;
const DRAG_SYNC_INTERVAL: Duration = Duration::from_millis(30);
const MINIMIZE_WAIT: Duration = Duration::from_millis(500);
const NCHITTEST_TIMEOUT_MS: u32 = 25;
const HOVER_MOVE_INTERVAL: Duration = Duration::from_millis(16);
const DRAG_MOVE_INTERVAL: Duration = Duration::from_millis(8);
const ANY_MOUSE_BUTTON_MASK: usize = 0x0001 | 0x0002 | 0x0010 | 0x0020 | 0x0040;

#[cfg(test)]
#[path = "mirror/tests.rs"]
mod tests;

fn error(e: Error) -> String {
    format!("Off-record: {e}")
}

// WINDOWPLACEMENT uses workspace coordinates for normal windows. SetWindowPos,
// the thumbnail and wheel messages all use physical screen pixels instead.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    screen: [i32; 4],
    normal: [i32; 4],
    min: [i32; 2],
    max: [i32; 2],
    maximized: bool,
}

impl Placement {
    fn follow(&mut self, screen: RECT, offset: (i32, i32)) {
        if self.screen == edges(screen) {
            return; // Preserve the original maximized state until the host actually moves.
        }
        self.screen = edges(screen);
        let (x, y) = offset;
        self.normal = [
            screen.left - x,
            screen.top - y,
            screen.right - x,
            screen.bottom - y,
        ];
        self.maximized = false;
        self.max = [-1, -1];
    }
}

fn workspace_offset(screen: RECT, tool_window: bool) -> (i32, i32) {
    // WINDOWPLACEMENT uses screen coordinates for tool windows.
    if !tool_window {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            let monitor = MonitorFromRect(&screen, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                return (
                    info.rcWork.left - info.rcMonitor.left,
                    info.rcWork.top - info.rcMonitor.top,
                );
            }
        }
    }
    (0, 0)
}

struct Physical(DPI_AWARENESS_CONTEXT);

impl Physical {
    fn enter() -> Result<Self> {
        let old =
            unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        if old.0.is_null() {
            return Err(error(Error::from_thread()));
        }
        Ok(Self(old))
    }
}

impl Drop for Physical {
    fn drop(&mut self) {
        unsafe {
            SetThreadDpiAwarenessContext(self.0);
        }
    }
}

fn rect([left, top, right, bottom]: [i32; 4]) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

fn edges(r: RECT) -> [i32; 4] {
    [r.left, r.top, r.right, r.bottom]
}

fn bounds(h: HWND) -> Result<RECT> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r) }.map_err(error)?;
    if r.right <= r.left || r.bottom <= r.top {
        return Err("The window has no drawable area.".into());
    }
    Ok(r)
}

fn window_placement(h: HWND) -> Result<WINDOWPLACEMENT> {
    let mut p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(h, &mut p) }.map_err(error)?;
    Ok(p)
}

// For scaling only. Read the show state and normal dimensions together.
// GetWindowRect can return the minimized caption between an IsIconic check
// and a resize. Never use the workspace origin for parking or hit testing.
fn source_frame(h: HWND) -> Result<Option<RECT>> {
    let p = window_placement(h)?;
    if p.showCmd == SW_SHOWMINIMIZED.0 as u32 {
        return Ok(None);
    }
    if p.showCmd == SW_SHOWMAXIMIZED.0 as u32 {
        let current = bounds(h)?;
        return Ok((!unsafe { IsIconic(h) }.as_bool()).then_some(current));
    }
    Ok(Some(p.rcNormalPosition))
}

fn snapshot(h: HWND) -> Result<Placement> {
    let _dpi = Physical::enter()?;
    let screen = edges(bounds(h)?);
    let p = window_placement(h)?;
    if p.showCmd == SW_SHOWMINIMIZED.0 as u32 || !unsafe { IsWindowVisible(h) }.as_bool() {
        return Err("Restore the window before turning on Off-record.".into());
    }
    Ok(Placement {
        screen,
        normal: edges(p.rcNormalPosition),
        min: [p.ptMinPosition.x, p.ptMinPosition.y],
        max: [p.ptMaxPosition.x, p.ptMaxPosition.y],
        maximized: p.showCmd == SW_SHOWMAXIMIZED.0 as u32,
    })
}

fn is_source_hidden(visible: bool, iconic: bool) -> bool {
    !visible && !iconic
}

// The only foreign-source SetWindowPlacement route is explicitly non-showing.
fn hidden_placement(p: &Placement) -> WINDOWPLACEMENT {
    WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: SW_HIDE.0 as u32,
        ptMinPosition: POINT {
            x: p.min[0],
            y: p.min[1],
        },
        ptMaxPosition: POINT {
            x: p.max[0],
            y: p.max[1],
        },
        rcNormalPosition: rect(p.normal),
        ..Default::default()
    }
}

fn normal_screen_bounds(saved: &Original, p: &Placement) -> Result<RECT> {
    let mut normal = rect(p.normal);
    if saved.original_ex_style & WS_EX_TOOLWINDOW.0 == 0 {
        // WINDOWPLACEMENT uses workspace coordinates; SetWindowPos needs screen
        // coordinates. Use the saved maximized monitor to account for top/left appbars.
        let screen = rect(p.screen);
        let monitor = unsafe { MonitorFromRect(&screen, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            return Err("Couldn't find the saved window monitor.".into());
        }
        let dx = info.rcWork.left - info.rcMonitor.left;
        let dy = info.rcWork.top - info.rcMonitor.top;
        normal.left += dx;
        normal.right += dx;
        normal.top += dy;
        normal.bottom += dy;
    }
    Ok(normal)
}

pub(super) fn restore(saved: &Original, p: &Placement) -> Result<()> {
    let _dpi = Physical::enter()?;
    let h = handle(saved.hwnd);
    let [x, y, right, bottom] = p.screen;
    let Some((width, height)) = right
        .checked_sub(x)
        .zip(bottom.checked_sub(y))
        .filter(|&(w, h)| w > 0 && h > 0)
    else {
        return Err("Invalid Off-record restore bounds.".into());
    };
    let was_visible = unsafe { IsWindowVisible(h) }.as_bool();
    if was_visible {
        // SetWindowPlacement with a showing command can re-show an app that hides
        // reentrantly during the call. Move without SWP_SHOWWINDOW instead.
        let target = if p.maximized {
            normal_screen_bounds(saved, p)?
        } else {
            rect(p.screen)
        };
        let (target_width, target_height) = rect_size(target);
        unsafe {
            SetWindowPos(
                h,
                None,
                target.left,
                target.top,
                target_width,
                target_height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
            )
            .map_err(error)?;
            if p.maximized
                && IsWindowVisible(h).as_bool()
                && SendMessageTimeoutW(
                    h,
                    WM_SYSCOMMAND,
                    WPARAM(SC_MAXIMIZE as usize),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG,
                    200,
                    None,
                )
                .0 == 0
            {
                return Err("Couldn't maximize the restored source window.".into());
            }
        }
    } else {
        unsafe {
            SetWindowPlacement(h, &hidden_placement(p)).map_err(error)?;
            if !p.maximized && edges(bounds(h)?) != p.screen {
                SetWindowPos(
                    h,
                    None,
                    x,
                    y,
                    width,
                    height,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                )
                .map_err(error)?;
            }
        }
    }
    if was_visible {
        let actual = snapshot(h)?;
        if actual.screen != p.screen
            || actual.maximized != p.maximized
            || (p.maximized && actual.normal != p.normal)
        {
            return Err(
                "Windows could not restore the window position and size. Retry Unpin.".into(),
            );
        }
    } else {
        // Hidden-to-tray apps (e.g. ChatGPT, Claude) must stay hidden: forcibly re-showing
        // them via SW_SHOWNOACTIVATE bypasses their window lifecycle and breaks controls.
        let actual_bounds = edges(bounds(h)?);
        let actual_wp = window_placement(h)?;
        let geometry_ok = if p.maximized {
            edges(actual_wp.rcNormalPosition) == p.normal
        } else {
            actual_bounds == p.screen
        };
        if unsafe { IsWindowVisible(h) }.as_bool() || !geometry_ok {
            return Err(
                "Windows could not restore the window position and size. Retry Unpin.".into(),
            );
        }
    }
    Ok(())
}

fn desktop() -> RECT {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        rect([
            left,
            top,
            left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
            top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
        ])
    }
}

fn outside(r: RECT, d: RECT) -> bool {
    d.left < d.right
        && d.top < d.bottom
        && (r.left >= d.right || r.top >= d.bottom || r.right <= d.left || r.bottom <= d.top)
}

// Use the entire virtual desktop, including taskbars and negative origins.
// Prefer the nearer of right/bottom. Growing a window at a fixed origin
// there can't bring part of the source back onto a monitor between ticks.
fn parking(r: RECT, d: RECT) -> Result<(i32, i32)> {
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    let gap = 32;
    if d.left >= d.right || d.top >= d.bottom || width <= 0 || height <= 0 {
        return Err("Cannot determine the desktop layout.".into());
    }
    [
        (d.right + gap, r.top),
        (r.left, d.bottom + gap),
        (d.left - width - gap, r.top),
        (r.left, d.top - height - gap),
    ]
    .into_iter()
    .filter(|&(x, y)| {
        [x, y, x + width - 1, y + height - 1]
            .into_iter()
            .all(|v| i16::try_from(v).is_ok())
    })
    .min_by_key(|&(x, y)| {
        (
            x < d.right && y < d.bottom,
            x.abs_diff(r.left) + y.abs_diff(r.top),
        )
    })
    .ok_or_else(|| "There is no room to park this window within Windows wheel coordinates.".into())
}

fn rect_size(r: RECT) -> (i32, i32) {
    (r.right - r.left, r.bottom - r.top)
}

fn parked_resize_rect(current: RECT, target_size: (i32, i32), d: RECT) -> Result<RECT> {
    let (w, h) = target_size;
    if w <= 0 || h <= 0 {
        return Err("Invalid resize dimensions.".into());
    }
    let in_place = rect([
        current.left,
        current.top,
        current.left.saturating_add(w),
        current.top.saturating_add(h),
    ]);
    let fits_wheel = [
        in_place.left,
        in_place.top,
        in_place.right - 1,
        in_place.bottom - 1,
    ]
    .into_iter()
    .all(|v| i16::try_from(v).is_ok());
    if outside(in_place, d) && fits_wheel {
        return Ok(in_place);
    }
    let (x, y) = parking(in_place, d)?;
    Ok(rect([x, y, x + w, y + h]))
}

fn park_with_size(h: HWND, target_size: (i32, i32)) -> Result<RECT> {
    let _dpi = Physical::enter()?;
    let r = bounds(h)?;
    let desired = rect([
        r.left,
        r.top,
        r.left.saturating_add(target_size.0),
        r.top.saturating_add(target_size.1),
    ]);
    let (x, y) = parking(desired, desktop())?;
    normalize_visible_source(h)?;
    unsafe {
        if IsIconic(h).as_bool() {
            return Err("Restore the window before using Off-record.".into());
        }
        SetWindowPos(
            h,
            None,
            x,
            y,
            target_size.0,
            target_size.1,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        )
        .map_err(error)?;
    }
    let actual = bounds(h)?;
    if !outside(actual, desktop()) || unsafe { IsIconic(h) }.as_bool() {
        return Err(
            "This app won't stay outside the shared desktop. Off-record is unavailable.".into(),
        );
    }
    Ok(actual)
}

fn park(h: HWND) -> Result<RECT> {
    let _dpi = Physical::enter()?;
    let r = source_frame(h)?.ok_or("Restore the window before using Off-record.")?;
    park_with_size(h, rect_size(r))
}

fn resize_parked(h: HWND, target_size: (i32, i32), async_pos: bool) -> Result<()> {
    let _dpi = Physical::enter()?;
    if unsafe { IsIconic(h) }.as_bool() {
        return Err("Source is minimized.".into());
    }
    let current = bounds(h)?;
    let d = desktop();
    let target = parked_resize_rect(current, target_size, d)?;
    let (width, height) = rect_size(target);
    let mut flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER;
    if target.left == current.left && target.top == current.top {
        flags |= SWP_NOMOVE;
    }
    if async_pos {
        flags |= SWP_ASYNCWINDOWPOS;
    }
    normalize_visible_source(h)?;
    unsafe {
        SetWindowPos(h, None, target.left, target.top, width, height, flags).map_err(error)?;
    }
    if !async_pos && !unsafe { IsIconic(h) }.as_bool() && !outside(bounds(h)?, d) {
        park_with_size(h, target_size)?;
    }
    Ok(())
}

// Normalize through the app's own system-command path. Never externally show a
// source that has hidden itself, including a maximized window closed to tray.
fn normalize_visible_source(h: HWND) -> Result<()> {
    unsafe {
        if !IsWindowVisible(h).as_bool() {
            return Err("Source is hidden.".into());
        }
        if IsZoomed(h).as_bool()
            && SendMessageTimeoutW(
                h,
                WM_SYSCOMMAND,
                WPARAM(SC_RESTORE as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                200,
                None,
            )
            .0 == 0
        {
            return Err("Couldn't restore the source window.".into());
        }
        if !IsWindowVisible(h).as_bool() {
            return Err("Source is hidden.".into());
        }
    }
    Ok(())
}

fn thumbnail_screen_rect(host_rect: RECT, thumb_dest: [i32; 4]) -> RECT {
    let [l, t, r, b] = thumb_dest;
    if r > l && b > t {
        RECT {
            left: host_rect.left.saturating_add(l),
            top: host_rect.top.saturating_add(t),
            right: host_rect.left.saturating_add(r),
            bottom: host_rect.top.saturating_add(b),
        }
    } else {
        host_rect
    }
}

// DwmRegisterThumbnail crops to DWMWA_EXTENDED_FRAME_BOUNDS (excluding the
// invisible resize border). Use it when valid and contained within GetWindowRect;
// fall back to GetWindowRect if DWM returns stale or uncomposited bounds.
fn source_visible_rect(window_rect: RECT, extended_frame: Option<RECT>) -> RECT {
    if let Some(ext) = extended_frame
        && ext.right > ext.left
        && ext.bottom > ext.top
        && ext.left >= window_rect.left
        && ext.top >= window_rect.top
        && ext.right <= window_rect.right
        && ext.bottom <= window_rect.bottom
    {
        return ext;
    }
    window_rect
}

fn source_visual_bounds(source: HWND) -> Result<RECT> {
    let win_rect = bounds(source)?;
    let mut ext = RECT::default();
    let extended = unsafe {
        DwmGetWindowAttribute(
            source,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut ext).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .ok()
    .map(|()| ext);
    Ok(source_visible_rect(win_rect, extended))
}

fn mapped_point(host: RECT, source: RECT, point: POINT) -> Option<POINT> {
    fn axis(value: i32, start: i32, end: i32, a: i32, b: i32) -> Option<i32> {
        if !(start..end).contains(&value) || a >= b {
            return None;
        }
        let mapped = a as i64 + (value - start) as i64 * (b - a) as i64 / (end - start) as i64;
        i16::try_from(mapped).ok().map(i32::from)
    }
    Some(POINT {
        x: axis(point.x, host.left, host.right, source.left, source.right)?,
        y: axis(point.y, host.top, host.bottom, source.top, source.bottom)?,
    })
}

fn mapped_point_clamped(host: RECT, source: RECT, point: POINT) -> Option<POINT> {
    if host.right <= host.left || host.bottom <= host.top {
        return None;
    }
    let clamped = POINT {
        x: point.x.clamp(host.left, host.right - 1),
        y: point.y.clamp(host.top, host.bottom - 1),
    };
    mapped_point(host, source, clamped)
}

fn scale_client_point(
    local_phys: POINT,
    phys_client_size: (i32, i32),
    target_client_size: (i32, i32),
) -> POINT {
    if phys_client_size == target_client_size
        || phys_client_size.0 <= 0
        || phys_client_size.1 <= 0
        || target_client_size.0 <= 0
        || target_client_size.1 <= 0
    {
        return local_phys;
    }
    let scale = |v: i32, from: i32, to: i32| -> i32 {
        let num = v as i64 * to as i64;
        let half = from as i64 / 2;
        let rounded = if num >= 0 {
            (num + half) / from as i64
        } else {
            (num - half) / from as i64
        };
        rounded.clamp(i16::MIN as i64, i16::MAX as i64) as i32
    };
    POINT {
        x: scale(local_phys.x, phys_client_size.0, target_client_size.0),
        y: scale(local_phys.y, phys_client_size.1, target_client_size.1),
    }
}

fn pack_point(pt: POINT) -> Option<LPARAM> {
    let x = i16::try_from(pt.x).ok()? as u16 as u32;
    let y = i16::try_from(pt.y).ok()? as u16 as u32;
    Some(LPARAM((x | (y << 16)) as isize))
}

fn unpack_point(l: LPARAM) -> POINT {
    POINT {
        x: l.0 as i16 as i32,
        y: (l.0 >> 16) as i16 as i32,
    }
}

fn verify_source_pid(source: HWND, expected_pid: u32) -> bool {
    let mut actual_pid = 0;
    unsafe {
        if !IsWindow(Some(source)).as_bool() {
            return false;
        }
        GetWindowThreadProcessId(source, Some(&mut actual_pid));
    }
    actual_pid != 0 && actual_pid == expected_pid
}

fn descend_child(source: HWND, screen: POINT, flags: CWP_FLAGS) -> HWND {
    let mut target = source;
    unsafe {
        // WindowFromPoint can't find a parked child. Descend in client coordinates.
        for _ in 0..64 {
            let mut local = screen;
            if !ScreenToClient(target, &mut local).as_bool() {
                break;
            }
            let child = ChildWindowFromPointEx(target, local, flags);
            if child.is_invalid() || child == target {
                break;
            }
            target = child;
        }
        if GetAncestor(target, GA_ROOT) == source {
            target
        } else {
            source
        }
    }
}

// Click/move messages skip WS_EX_TRANSPARENT children (so Chromium/Electron
// clicks hit Chrome_WidgetWin_1 while Win11 Notepad hits RichEditD2DPT).
fn resolve_pointer_target(source: HWND, screen: POINT) -> HWND {
    descend_child(
        source,
        screen,
        CWP_SKIPINVISIBLE | CWP_SKIPDISABLED | CWP_SKIPTRANSPARENT,
    )
}

// Wheel messages prefer a non-transparent child, and fall back to a visible,
// enabled transparent child (such as Chromium/Electron's Chrome_RenderWidgetHostHWND)
// when the non-transparent walk stops at the top-level window.
fn resolve_wheel_target(source: HWND, screen: POINT) -> HWND {
    let primary = resolve_pointer_target(source, screen);
    if primary != source {
        return primary;
    }
    descend_child(source, screen, CWP_SKIPINVISIBLE | CWP_SKIPDISABLED)
}

fn resolve_keyboard_target(source: HWND) -> HWND {
    let tid = unsafe { GetWindowThreadProcessId(source, None) };
    if tid == 0 {
        return source;
    }
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        if GetGUIThreadInfo(tid, &mut info).is_ok()
            && !info.hwndFocus.is_invalid()
            && IsWindow(Some(info.hwndFocus)).as_bool()
            && GetAncestor(info.hwndFocus, GA_ROOT) == source
        {
            return info.hwndFocus;
        }
    }
    source
}

fn to_target_client(target: HWND, screen_phys: POINT) -> Option<POINT> {
    let mut origin = POINT::default();
    let mut phys_rect = RECT::default();
    unsafe {
        if !ClientToScreen(target, &mut origin).as_bool() {
            return None;
        }
        let local_phys = POINT {
            x: screen_phys.x.checked_sub(origin.x)?,
            y: screen_phys.y.checked_sub(origin.y)?,
        };
        let target_ctx = GetWindowDpiAwarenessContext(target);
        if target_ctx.0.is_null()
            || AreDpiAwarenessContextsEqual(target_ctx, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)
                .as_bool()
        {
            return Some(local_phys);
        }
        if GetClientRect(target, &mut phys_rect).is_err() {
            return Some(local_phys);
        }
        let prev = SetThreadDpiAwarenessContext(target_ctx);
        let mut target_rect = RECT::default();
        let got_logical = !prev.0.is_null() && GetClientRect(target, &mut target_rect).is_ok();
        if !prev.0.is_null() {
            SetThreadDpiAwarenessContext(prev);
        }
        if !got_logical {
            return Some(local_phys);
        }
        Some(scale_client_point(
            local_phys,
            rect_size(phys_rect),
            rect_size(target_rect),
        ))
    }
}

fn source_nchittest(source: HWND, screen: POINT) -> Option<isize> {
    let packed = pack_point(screen)?;
    let mut result = 0usize;
    let ok = unsafe {
        SendMessageTimeoutW(
            source,
            WM_NCHITTEST,
            WPARAM(0),
            packed,
            SMTO_ABORTIFHUNG,
            NCHITTEST_TIMEOUT_MS,
            Some(&mut result),
        )
    };
    (ok.0 != 0).then_some(result as isize)
}

fn is_window_chrome_button(ht: isize) -> bool {
    ht == HTMINBUTTON as isize || ht == HTMAXBUTTON as isize || ht == HTCLOSE as isize
}

fn mouse_activate_result(source_already_foreground: bool, activated_source: bool) -> isize {
    if source_already_foreground || activated_source {
        MA_NOACTIVATE as isize
    } else {
        MA_ACTIVATE as isize
    }
}

fn button_flag_for_down(msg: u32, w: WPARAM) -> usize {
    match msg {
        WM_LBUTTONDOWN => 0x0001,
        WM_RBUTTONDOWN => 0x0002,
        WM_MBUTTONDOWN => 0x0010,
        WM_XBUTTONDOWN => {
            if ((w.0 >> 16) & 0xFFFF) == 1 {
                0x0020
            } else {
                0x0040
            }
        }
        _ => 0,
    }
}

fn try_activate_source(source: HWND, pid: u32) -> (bool, bool) {
    if !verify_source_pid(source, pid)
        || !unsafe { IsWindowVisible(source) }.as_bool()
        || unsafe { IsIconic(source) }.as_bool()
    {
        return (false, false);
    }
    unsafe {
        if GetForegroundWindow() == source {
            return (true, true);
        }
        let ok = SetForegroundWindow(source).as_bool() || GetForegroundWindow() == source;
        (false, ok)
    }
}

fn should_forward_move(
    last: Option<(Instant, POINT)>,
    now: Instant,
    next: POINT,
    dragging: bool,
) -> bool {
    let Some((prev_time, prev_point)) = last else {
        return true;
    };
    if prev_point == next {
        return false;
    }
    let min_gap = if dragging {
        DRAG_MOVE_INTERVAL
    } else {
        HOVER_MOVE_INTERVAL
    };
    now.duration_since(prev_time) >= min_gap
}

fn wheel(
    host: HWND,
    source: HWND,
    pid: u32,
    thumb_dest: [i32; 4],
    msg: u32,
    keys: WPARAM,
    pos: LPARAM,
) -> Result<()> {
    if !verify_source_pid(source, pid)
        || !unsafe { IsWindowVisible(source) }.as_bool()
        || unsafe { IsIconic(source) }.as_bool()
    {
        return Ok(());
    }
    let cursor = unpack_point(pos);
    let host_thumb = thumbnail_screen_rect(bounds(host)?, thumb_dest);
    let Some(screen) = mapped_point(host_thumb, source_visual_bounds(source)?, cursor) else {
        return Ok(());
    };
    let target = resolve_wheel_target(source, screen);
    let Some(packed) = pack_point(screen) else {
        return Ok(());
    };
    unsafe {
        PostMessageW(Some(target), msg, keys, packed).map_err(error)?;
    }
    Ok(())
}

struct Tracking {
    source: Hwnd,
    pid: u32,
    tool_window: bool,
    placement: Mutex<Placement>,
    thumbnail_rect: Mutex<[i32; 4]>,
    thumbnail_opacity: AtomicU8,
    wake: Option<mpsc::SyncSender<()>>,
}

impl Tracking {
    fn new(
        source: &Original,
        placement: Placement,
        wake: Option<mpsc::SyncSender<()>>,
    ) -> Arc<Self> {
        let [l, t, r, b] = placement.screen;
        Arc::new(Self {
            source: source.hwnd,
            pid: source.pid,
            tool_window: source.original_ex_style & WS_EX_TOOLWINDOW.0 != 0,
            placement: Mutex::new(placement),
            thumbnail_rect: Mutex::new([0, 0, r - l, b - t]),
            thumbnail_opacity: AtomicU8::new(0),
            wake,
        })
    }

    fn latest(&self) -> Placement {
        *self.placement.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn record(&self, screen: RECT, offset: (i32, i32)) {
        self.placement
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .follow(screen, offset);
    }

    fn set_thumbnail_rect(&self, r: RECT) {
        *self
            .thumbnail_rect
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = edges(r);
    }

    fn set_thumbnail_opacity(&self, opacity: u8) {
        self.thumbnail_opacity.store(opacity, Ordering::Relaxed);
    }

    #[cfg(any(test, debug_assertions))]
    fn thumbnail_opacity(&self) -> u8 {
        self.thumbnail_opacity.load(Ordering::Relaxed)
    }

    fn thumbnail_rect(&self) -> [i32; 4] {
        *self
            .thumbnail_rect
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }
}

fn resize_border(dpi: u32) -> i32 {
    let dpi = if dpi == 0 { 96 } else { dpi };
    ((8 * dpi as i64 + 48) / 96).max(4) as i32
}

fn caption_fallback_height(dpi: u32) -> i32 {
    let dpi = if dpi == 0 { 96 } else { dpi };
    ((32 * dpi as i64 + 48) / 96).max(16) as i32
}

fn border_hit(r: RECT, point: POINT, border: i32) -> Option<u32> {
    let width = r.right.saturating_sub(r.left);
    let height = r.bottom.saturating_sub(r.top);
    let bx = border.max(0).min((width - 1).max(0) / 2);
    let by = border.max(0).min((height - 1).max(0) / 2);
    let left = bx > 0 && point.x < r.left.saturating_add(bx);
    let right = bx > 0 && point.x >= r.right.saturating_sub(bx);
    let top = by > 0 && point.y < r.top.saturating_add(by);
    let bottom = by > 0 && point.y >= r.bottom.saturating_sub(by);
    match (left, right, top, bottom) {
        (true, false, true, false) => Some(HTTOPLEFT),
        (false, true, true, false) => Some(HTTOPRIGHT),
        (true, false, false, true) => Some(HTBOTTOMLEFT),
        (false, true, false, true) => Some(HTBOTTOMRIGHT),
        (true, false, false, false) => Some(HTLEFT),
        (false, true, false, false) => Some(HTRIGHT),
        (false, false, true, false) => Some(HTTOP),
        (false, false, false, true) => Some(HTBOTTOM),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn hit_test(
    style: u32,
    r: RECT,
    point: POINT,
    border: i32,
    maximized: bool,
    alt_down: bool,
    source_ht: Option<isize>,
    fallback_caption: i32,
) -> LRESULT {
    if style & WS_EX_TRANSPARENT.0 != 0 {
        return LRESULT(HTTRANSPARENT as isize);
    }
    if !maximized && let Some(edge) = border_hit(r, point, border) {
        return LRESULT(edge as isize);
    }
    if alt_down {
        return LRESULT(HTCAPTION as isize);
    }
    match source_ht {
        Some(ht) if ht == HTCAPTION as isize => LRESULT(HTCAPTION as isize),
        Some(_) => LRESULT(HTCLIENT as isize),
        None => {
            if point.y < r.top.saturating_add(fallback_caption.max(0)) {
                LRESULT(HTCAPTION as isize)
            } else {
                LRESULT(HTCLIENT as isize)
            }
        }
    }
}

fn apply_glass(hwnd: HWND) -> Result<()> {
    unsafe {
        // Let the desktop show through the thumbnail's translucent pixels.
        let region = CreateRectRgn(0, 0, -1, -1);
        if region.is_invalid() {
            return Err(error(Error::from_thread()));
        }
        let glass = DwmEnableBlurBehindWindow(
            hwnd,
            &DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
                fEnable: BOOL(1),
                hRgnBlur: region,
                ..Default::default()
            },
        );
        let _ = DeleteObject(region.into());
        glass.map_err(error)
    }
}

fn register_host_class() -> Result<()> {
    static CLASS: OnceLock<Result<()>> = OnceLock::new();
    CLASS
        .get_or_init(|| unsafe {
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW | CS_DBLCLKS,
                lpfnWndProc: Some(host_proc),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                lpszClassName: HOST_CLASS,
                ..Default::default()
            };
            if RegisterClassExW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return Err(error(Error::from_thread()));
            }
            Ok(())
        })
        .clone()
}

struct HostState {
    tracking: Arc<Tracking>,
    thumbnail: Cell<isize>,
    anchor: Cell<Anchor>,
    in_size_move: Cell<bool>,
    drag_resized: Cell<bool>,
    dpi_changing: Cell<bool>,
    hidden_for_minimize: Cell<bool>,
    minimize_requested: Cell<Option<Instant>>,
    last_drag_sync: Cell<Option<Instant>>,
    pending_host_resize: Cell<bool>,
    capture_target: Cell<Option<Hwnd>>,
    pressed_nc: Cell<Option<isize>>,
    last_move: Cell<Option<(Instant, POINT)>>,
}

impl HostState {
    fn update_thumbnail_dest(&self, size: (i32, i32)) {
        let thumb = self.thumbnail.get();
        if thumb == 0 {
            return;
        }
        let dest = rect([0, 0, size.0.max(1), size.1.max(1)]);
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION,
            rcDestination: dest,
            ..Default::default()
        };
        if unsafe { DwmUpdateThumbnailProperties(thumb, &props) }.is_ok() {
            self.tracking.set_thumbnail_rect(dest);
        }
    }

    fn hide_host(&self, host: HWND) {
        self.clear_input_capture(true);
        let thumb = self.thumbnail.get();
        if thumb != 0 {
            let props = DWM_THUMBNAIL_PROPERTIES {
                dwFlags: DWM_TNP_VISIBLE,
                fVisible: BOOL(0),
                ..Default::default()
            };
            let _ = unsafe { DwmUpdateThumbnailProperties(thumb, &props) };
        }
        unsafe {
            let _ = ShowWindow(host, SW_HIDE);
        }
    }

    fn request_minimize(&self, host: HWND) {
        self.hidden_for_minimize.set(true);
        self.minimize_requested.set(Some(Instant::now()));
        self.hide_host(host);
        unsafe {
            let source = handle(self.tracking.source);
            if IsWindowVisible(source).as_bool() {
                let _ = PostMessageW(
                    Some(source),
                    WM_SYSCOMMAND,
                    WPARAM(SC_MINIMIZE as usize),
                    LPARAM(0),
                );
            }
        }
    }

    fn sync_during_drag(&self, host: HWND) {
        let source = handle(self.tracking.source);
        let (Ok(host_rect), Ok(Some(source_rect))) = (bounds(host), source_frame(source)) else {
            return;
        };
        let anchor = self.anchor.get();
        let desired = anchor.desired_source_size(host_rect);
        let now = Instant::now();
        let due = self
            .last_drag_sync
            .get()
            .is_none_or(|last| now.duration_since(last) >= DRAG_SYNC_INTERVAL);
        if rect_size(source_rect) != desired && due {
            let _ = resize_parked(source, desired, true);
            self.last_drag_sync.set(Some(now));
        }
        if let Ok(Some(actual_source)) = source_frame(source) {
            self.update_thumbnail_dest(anchor.thumbnail_size(actual_source));
        }
    }

    fn clear_input_capture(&self, release_os_capture: bool) {
        let had =
            self.capture_target.replace(None).is_some() || self.pressed_nc.replace(None).is_some();
        self.last_move.set(None);
        if release_os_capture && had {
            unsafe {
                let _ = ReleaseCapture();
            }
        }
    }

    fn map_host_screen_to_source(
        &self,
        host: HWND,
        source: HWND,
        screen: POINT,
        clamp: bool,
    ) -> Option<POINT> {
        let host_rect = bounds(host).ok()?;
        let thumb_rect = thumbnail_screen_rect(host_rect, self.tracking.thumbnail_rect());
        let src_rect = source_visual_bounds(source).ok()?;
        if clamp {
            mapped_point_clamped(thumb_rect, src_rect, screen)
        } else {
            mapped_point(thumb_rect, src_rect, screen)
        }
    }

    fn host_client_to_screen(&self, host: HWND, l: LPARAM) -> Option<POINT> {
        let mut pt = unpack_point(l);
        if unsafe { ClientToScreen(host, &mut pt) }.as_bool() {
            Some(pt)
        } else {
            None
        }
    }

    fn valid_captured_target(&self, source: HWND) -> Option<HWND> {
        let id = self.capture_target.get()?;
        let target = handle(id);
        unsafe {
            if IsWindow(Some(target)).as_bool() && GetAncestor(target, GA_ROOT) == source {
                Some(target)
            } else {
                None
            }
        }
    }

    fn post_client_mouse(&self, target: HWND, msg: u32, w: WPARAM, source_pt: POINT) -> bool {
        let Some(local) = to_target_client(target, source_pt) else {
            return false;
        };
        let Some(packed) = pack_point(local) else {
            return false;
        };
        unsafe { PostMessageW(Some(target), msg, w, packed).is_ok() }
    }

    fn forward_mouse_down(&self, host: HWND, msg: u32, w: WPARAM, l: LPARAM) {
        let source = handle(self.tracking.source);
        if !verify_source_pid(source, self.tracking.pid)
            || !unsafe { IsWindowVisible(source) }.as_bool()
            || unsafe { IsIconic(source) }.as_bool()
        {
            return;
        }
        let Some(host_screen) = self.host_client_to_screen(host, l) else {
            return;
        };
        let Some(source_pt) = self.map_host_screen_to_source(host, source, host_screen, false)
        else {
            return;
        };
        if msg == WM_LBUTTONDOWN
            && let Some(ht) = source_nchittest(source, source_pt)
            && is_window_chrome_button(ht)
        {
            self.capture_target.set(None);
            self.pressed_nc.set(Some(ht));
            unsafe {
                let _ = SetCapture(host);
            }
            return;
        }
        self.pressed_nc.set(None);
        let _ = try_activate_source(source, self.tracking.pid);
        let target = self
            .valid_captured_target(source)
            .unwrap_or_else(|| resolve_pointer_target(source, source_pt));
        self.capture_target.set(Some(target.0 as usize));
        unsafe {
            let _ = SetCapture(host);
        }
        // Strip the newly pressed button bit on the synthetic pre-down move so
        // Chromium/Electron sees a clean hover -> press transition.
        let hover_w = WPARAM(w.0 & !button_flag_for_down(msg, w));
        let _ = self.post_client_mouse(target, WM_MOUSEMOVE, hover_w, source_pt);
        self.last_move.set(Some((Instant::now(), source_pt)));
        let _ = self.post_client_mouse(target, msg, w, source_pt);
    }

    fn forward_mouse_move(&self, host: HWND, w: WPARAM, l: LPARAM) {
        if self.pressed_nc.get().is_some() {
            if w.0 & ANY_MOUSE_BUTTON_MASK == 0 {
                self.clear_input_capture(true);
            }
            return;
        }
        let source = handle(self.tracking.source);
        if !verify_source_pid(source, self.tracking.pid)
            || !unsafe { IsWindowVisible(source) }.as_bool()
            || unsafe { IsIconic(source) }.as_bool()
        {
            return;
        }
        // Background capture only receives events over the host. If the button was
        // released outside the mirror, clear stale drag capture cleanly on re-entry.
        if self.capture_target.get().is_some() && w.0 & ANY_MOUSE_BUTTON_MASK == 0 {
            if let Some(target) = self.valid_captured_target(source)
                && let Some((_, last_pt)) = self.last_move.get()
            {
                let _ = self.post_client_mouse(target, WM_LBUTTONUP, WPARAM(0), last_pt);
            }
            self.clear_input_capture(true);
        }
        let Some(host_screen) = self.host_client_to_screen(host, l) else {
            return;
        };
        let captured = self.valid_captured_target(source);
        let dragging = captured.is_some();
        let Some(source_pt) = self.map_host_screen_to_source(host, source, host_screen, dragging)
        else {
            return;
        };
        let now = Instant::now();
        if !should_forward_move(self.last_move.get(), now, source_pt, dragging) {
            return;
        }
        let target = captured.unwrap_or_else(|| resolve_pointer_target(source, source_pt));
        if self.post_client_mouse(target, WM_MOUSEMOVE, w, source_pt) {
            self.last_move.set(Some((now, source_pt)));
        }
    }

    fn forward_mouse_up(&self, host: HWND, msg: u32, w: WPARAM, l: LPARAM) {
        let source = handle(self.tracking.source);
        let no_buttons_left = w.0 & ANY_MOUSE_BUTTON_MASK == 0;
        if msg == WM_LBUTTONUP
            && let Some(nc) = self.pressed_nc.replace(None)
        {
            if no_buttons_left {
                unsafe {
                    let _ = ReleaseCapture();
                }
            }
            if verify_source_pid(source, self.tracking.pid)
                && unsafe { IsWindowVisible(source) }.as_bool()
                && !unsafe { IsIconic(source) }.as_bool()
                && let Some(host_screen) = self.host_client_to_screen(host, l)
                && let Some(source_pt) =
                    self.map_host_screen_to_source(host, source, host_screen, false)
                && source_nchittest(source, source_pt) == Some(nc)
            {
                if nc == HTMINBUTTON as isize {
                    self.request_minimize(host);
                } else if nc == HTMAXBUTTON as isize {
                    unsafe {
                        let cmd = if IsZoomed(host).as_bool() {
                            SW_RESTORE
                        } else {
                            SW_MAXIMIZE
                        };
                        let _ = ShowWindow(host, cmd);
                    }
                } else if nc == HTCLOSE as isize {
                    unsafe {
                        let _ = PostMessageW(
                            Some(source),
                            WM_SYSCOMMAND,
                            WPARAM(SC_CLOSE as usize),
                            LPARAM(0),
                        );
                    }
                }
            }
            return;
        }
        if verify_source_pid(source, self.tracking.pid)
            && unsafe { IsWindowVisible(source) }.as_bool()
            && !unsafe { IsIconic(source) }.as_bool()
            && let Some(host_screen) = self.host_client_to_screen(host, l)
        {
            let captured = self.valid_captured_target(source);
            let clamp = captured.is_some();
            if let Some(source_pt) =
                self.map_host_screen_to_source(host, source, host_screen, clamp)
            {
                let target = captured.unwrap_or_else(|| resolve_pointer_target(source, source_pt));
                if self.last_move.get().is_none_or(|(_, pt)| pt != source_pt) {
                    let _ = self.post_client_mouse(target, WM_MOUSEMOVE, w, source_pt);
                }
                let _ = self.post_client_mouse(target, msg, w, source_pt);
            }
        }
        if no_buttons_left {
            self.clear_input_capture(true);
        }
    }

    fn forward_mouse_dblclk(&self, host: HWND, msg: u32, w: WPARAM, l: LPARAM) {
        let source = handle(self.tracking.source);
        if !verify_source_pid(source, self.tracking.pid)
            || !unsafe { IsWindowVisible(source) }.as_bool()
            || unsafe { IsIconic(source) }.as_bool()
        {
            return;
        }
        let Some(host_screen) = self.host_client_to_screen(host, l) else {
            return;
        };
        let Some(source_pt) = self.map_host_screen_to_source(host, source, host_screen, false)
        else {
            return;
        };
        if msg == WM_LBUTTONDBLCLK
            && let Some(ht) = source_nchittest(source, source_pt)
            && is_window_chrome_button(ht)
        {
            return;
        }
        let _ = try_activate_source(source, self.tracking.pid);
        let target = resolve_pointer_target(source, source_pt);
        let _ = self.post_client_mouse(target, msg, w, source_pt);
    }

    fn forward_key(&self, msg: u32, w: WPARAM, l: LPARAM) {
        let source = handle(self.tracking.source);
        if !verify_source_pid(source, self.tracking.pid)
            || !unsafe { IsWindowVisible(source) }.as_bool()
            || unsafe { IsIconic(source) }.as_bool()
        {
            return;
        }
        let _ = try_activate_source(source, self.tracking.pid);
        let target = resolve_keyboard_target(source);
        unsafe {
            let _ = PostMessageW(Some(target), msg, w, l);
        }
    }
}

unsafe extern "system" fn host_proc(host: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    crate::diagnostics::callback(
        "mirror-host-proc",
        || LRESULT(0),
        || unsafe { host_body(host, msg, w, l) },
    )
}

unsafe fn host_body(host: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Handle frame, paint, maximize bounds and close even before GWLP_USERDATA is set.
    match msg {
        WM_NCCALCSIZE => {
            // WVR_REDRAW discards stale top-left client bits on resize instead of blitting them.
            return if w.0 != 0 {
                LRESULT(WVR_REDRAW as isize)
            } else {
                LRESULT(0)
            };
        }
        WM_NCPAINT => return LRESULT(0),
        WM_NCACTIVATE => return LRESULT(1),
        WM_ERASEBKGND => {
            let hdc = HDC(w.0 as *mut _);
            let mut rc = RECT::default();
            unsafe {
                if GetClientRect(host, &mut rc).is_ok() {
                    let brush = HBRUSH(GetStockObject(BLACK_BRUSH).0);
                    let _ = FillRect(hdc, &rc, brush);
                }
            }
            return LRESULT(1);
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            unsafe {
                let hdc = BeginPaint(host, &mut ps);
                if !hdc.is_invalid() {
                    let brush = HBRUSH(GetStockObject(BLACK_BRUSH).0);
                    let _ = FillRect(hdc, &ps.rcPaint, brush);
                }
                let _ = EndPaint(host, &ps);
            }
            return LRESULT(0);
        }
        WM_GETMINMAXINFO if l.0 != 0 => {
            // Keep maximized popup mirrors inside the monitor work area instead of covering the taskbar.
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            unsafe {
                let monitor = MonitorFromWindow(host, MONITOR_DEFAULTTONEAREST);
                if GetMonitorInfoW(monitor, &mut info).as_bool() {
                    let mmi = &mut *(l.0 as *mut MINMAXINFO);
                    mmi.ptMaxPosition.x = info.rcWork.left - info.rcMonitor.left;
                    mmi.ptMaxPosition.y = info.rcWork.top - info.rcMonitor.top;
                    mmi.ptMaxSize.x = info.rcWork.right - info.rcWork.left;
                    mmi.ptMaxSize.y = info.rcWork.bottom - info.rcWork.top;
                    return LRESULT(0);
                }
            }
        }
        WM_CLOSE => return LRESULT(0),
        _ => {}
    }

    // Host owns the Box<HostState> until GWLP_USERDATA is cleared before DestroyWindow.
    // Never hold a Tracking lock across a Win32 call: native moves/resizes reenter here.
    let ptr = unsafe { GetWindowLongPtrW(host, GWLP_USERDATA) } as *const HostState;
    if ptr.is_null() {
        return unsafe { DefWindowProcW(host, msg, w, l) };
    }
    let state = unsafe { &*ptr };

    match msg {
        WM_NCHITTEST => {
            let ex = unsafe { GetWindowLongW(host, GWL_EXSTYLE) } as u32;
            if ex & WS_EX_TRANSPARENT.0 != 0 {
                return LRESULT(HTTRANSPARENT as isize);
            }
            let Ok(r) = bounds(host) else {
                return LRESULT(HTCAPTION as isize);
            };
            let pt = unpack_point(l);
            let dpi = unsafe { GetDpiForWindow(host) };
            let zoomed = unsafe { IsZoomed(host) }.as_bool();
            let border = resize_border(dpi);
            if !zoomed && let Some(edge) = border_hit(r, pt, border) {
                return LRESULT(edge as isize);
            }
            let alt_down = (unsafe { GetKeyState(VK_MENU.0 as i32) } as u16 & 0x8000) != 0;
            if alt_down {
                return LRESULT(HTCAPTION as isize);
            }
            let source = handle(state.tracking.source);
            let source_ht = if verify_source_pid(source, state.tracking.pid)
                && unsafe { IsWindowVisible(source) }.as_bool()
                && !unsafe { IsIconic(source) }.as_bool()
            {
                state
                    .map_host_screen_to_source(host, source, pt, false)
                    .and_then(|src_pt| source_nchittest(source, src_pt))
            } else {
                None
            };
            return hit_test(
                ex,
                r,
                pt,
                border,
                zoomed,
                alt_down,
                source_ht,
                caption_fallback_height(dpi),
            );
        }
        WM_MOUSEACTIVATE => {
            let source = handle(state.tracking.source);
            let (already, activated) = try_activate_source(source, state.tracking.pid);
            return LRESULT(mouse_activate_result(already, activated));
        }
        WM_ACTIVATE => {
            let kind = (w.0 & 0xFFFF) as u32;
            if kind != WA_INACTIVE && !state.in_size_move.get() && !state.hidden_for_minimize.get()
            {
                let source = handle(state.tracking.source);
                let _ = try_activate_source(source, state.tracking.pid);
            }
            return LRESULT(0);
        }
        WM_CAPTURECHANGED => {
            state.clear_input_capture(false);
            return LRESULT(0);
        }
        WM_CANCELMODE => {
            state.clear_input_capture(true);
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN => {
            state.forward_mouse_down(host, msg, w, l);
            return LRESULT(if msg == WM_XBUTTONDOWN { 1 } else { 0 });
        }
        WM_MOUSEMOVE => {
            state.forward_mouse_move(host, w, l);
            return LRESULT(0);
        }
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP => {
            state.forward_mouse_up(host, msg, w, l);
            return LRESULT(if msg == WM_XBUTTONUP { 1 } else { 0 });
        }
        WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK | WM_MBUTTONDBLCLK | WM_XBUTTONDBLCLK => {
            state.forward_mouse_dblclk(host, msg, w, l);
            return LRESULT(if msg == WM_XBUTTONDBLCLK { 1 } else { 0 });
        }
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP | WM_CHAR => {
            state.forward_key(msg, w, l);
            return LRESULT(0);
        }
        WM_SYSCOMMAND if (w.0 & 0xFFF0) == SC_MINIMIZE as usize => {
            state.request_minimize(host);
            return LRESULT(0);
        }
        WM_ENTERSIZEMOVE => {
            state.clear_input_capture(false);
            state.in_size_move.set(true);
            state.drag_resized.set(false);
            state.last_drag_sync.set(None);
            unsafe {
                let _ = SetTimer(Some(host), DRAG_SYNC_TIMER, 30, None);
            }
        }
        WM_TIMER if w.0 == DRAG_SYNC_TIMER => {
            state.sync_during_drag(host);
            return LRESULT(0);
        }
        WM_EXITSIZEMOVE => {
            unsafe {
                let _ = KillTimer(Some(host), DRAG_SYNC_TIMER);
            }
            state.in_size_move.set(false);
            if state.drag_resized.replace(false) {
                state.pending_host_resize.set(true);
            }
            if let Some(wake) = &state.tracking.wake {
                let _ = wake.try_send(());
            }
        }
        WM_DPICHANGED => {
            // The suggested rectangle is in physical pixels on the new monitor.
            state.dpi_changing.set(true);
            let r = unsafe { *(l.0 as *const RECT) };
            unsafe {
                let _ = SetWindowPos(
                    host,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
            if let (Ok(host_rect), Ok(Some(source_rect))) =
                (bounds(host), source_frame(handle(state.tracking.source)))
            {
                let mut anchor = state.anchor.get();
                anchor.rebase_dpi(host_rect, source_rect);
                state.anchor.set(anchor);
                state.update_thumbnail_dest(anchor.thumbnail_size(source_rect));
                let _ = apply_glass(host);
                unsafe {
                    let _ = InvalidateRect(Some(host), None, true);
                }
            }
            state.dpi_changing.set(false);
            return LRESULT(0);
        }
        WM_WINDOWPOSCHANGED
            if !state.hidden_for_minimize.get()
                && !unsafe { IsIconic(host) }.as_bool()
                && unsafe { IsWindowVisible(host) }.as_bool() =>
        {
            if let Ok(r) = bounds(host) {
                state
                    .tracking
                    .record(r, workspace_offset(r, state.tracking.tool_window));
            }
        }
        WM_SIZE => {
            if w.0 == SIZE_MINIMIZED as usize {
                if !state.hidden_for_minimize.get() {
                    state.request_minimize(host);
                }
            } else if !state.dpi_changing.get() && !state.hidden_for_minimize.get() {
                state.pending_host_resize.set(true);
                if state.in_size_move.get() {
                    state.drag_resized.set(true);
                    state.sync_during_drag(host);
                } else if let Ok(Some(source_rect)) = source_frame(handle(state.tracking.source)) {
                    let thumb = state.anchor.get().thumbnail_size(source_rect);
                    state.update_thumbnail_dest(thumb);
                }
                let _ = apply_glass(host);
                unsafe {
                    let _ = InvalidateRect(Some(host), None, true);
                }
            }
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            let _ = wheel(
                host,
                handle(state.tracking.source),
                state.tracking.pid,
                state.tracking.thumbnail_rect(),
                msg,
                w,
                l,
            );
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(host, msg, w, l) }
}

// Each host has a message pump independent of Tauri and the board lock.
// Only this thread owns the HWND, thumbnail and HostState.
struct Host {
    hwnd: HWND,
    state: *mut HostState,
}

impl Host {
    fn state(&self) -> &HostState {
        unsafe { &*self.state }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            let thumb = self.state().thumbnail.replace(0);
            if thumb != 0 {
                let _ = DwmUnregisterThumbnail(thumb);
            }
            let _ = KillTimer(Some(self.hwnd), DRAG_SYNC_TIMER);
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
            drop(Box::from_raw(self.state));
        }
    }
}

fn scale_dim(size: i32, from: i32, to: i32) -> i32 {
    if from <= 0 || to <= 0 {
        return size.max(1);
    }
    ((size as i64 * to as i64 + from as i64 / 2) / from as i64).clamp(1, i32::MAX as i64) as i32
}

fn destination(anchor: RECT, initial: RECT, current: RECT) -> RECT {
    // The parked source and the on-screen anchor can have different DPI.
    let w = scale_dim(
        current.right - current.left,
        initial.right - initial.left,
        anchor.right - anchor.left,
    );
    let h = scale_dim(
        current.bottom - current.top,
        initial.bottom - initial.top,
        anchor.bottom - anchor.top,
    );
    rect([
        anchor.left,
        anchor.top,
        anchor.left.saturating_add(w),
        anchor.top.saturating_add(h),
    ])
}

fn source_size_for_host(host_ref: RECT, source_ref: RECT, host_size: (i32, i32)) -> (i32, i32) {
    (
        scale_dim(
            host_size.0,
            host_ref.right - host_ref.left,
            source_ref.right - source_ref.left,
        ),
        scale_dim(
            host_size.1,
            host_ref.bottom - host_ref.top,
            source_ref.bottom - source_ref.top,
        ),
    )
}

fn thumbnail_size(host_ref: RECT, source_ref: RECT, source: RECT) -> (i32, i32) {
    rect_size(destination(host_ref, source_ref, source))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SyncAction {
    None,
    ResizeSource { size: (i32, i32) },
    ResizeHost { target: RECT },
}

// Tracks the DPI ratio between the on-screen host and parked source. Rebase only on
// WM_DPICHANGED so moving or resizing avoids accumulating rounding error.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Anchor {
    host: RECT,
    source: RECT,
    last_host: RECT,
    last_source: RECT,
}

impl Anchor {
    fn new(host: RECT, source: RECT) -> Self {
        Self {
            host,
            source,
            last_host: host,
            last_source: source,
        }
    }

    fn rebase_dpi(&mut self, new_host: RECT, current_source: RECT) {
        self.host = new_host;
        self.source = current_source;
        self.last_host = new_host;
        self.last_source = current_source;
    }

    fn move_origin(&mut self, actual_host: RECT) {
        let (width, height) = rect_size(self.host);
        self.host = rect([
            actual_host.left,
            actual_host.top,
            actual_host.left.saturating_add(width),
            actual_host.top.saturating_add(height),
        ]);
        self.last_host = actual_host;
    }

    fn desired_source_size(&self, host_rect: RECT) -> (i32, i32) {
        source_size_for_host(self.host, self.source, rect_size(host_rect))
    }

    fn thumbnail_size(&self, source_rect: RECT) -> (i32, i32) {
        thumbnail_size(self.host, self.source, source_rect)
    }

    fn finish_host_resize(&mut self, final_host: RECT, settled_source: RECT) {
        self.move_origin(final_host);
        self.last_source = settled_source;
    }

    fn reconcile(
        &mut self,
        actual_host: RECT,
        actual_source: RECT,
        host_resized: bool,
    ) -> SyncAction {
        if host_resized || rect_size(actual_host) != rect_size(self.last_host) {
            self.move_origin(actual_host);
            let desired = self.desired_source_size(actual_host);
            if rect_size(actual_source) != desired {
                return SyncAction::ResizeSource { size: desired };
            }
            self.last_source = actual_source;
            return SyncAction::None;
        }
        if actual_host != self.last_host {
            // Moving a rounded frame must not change the scale ratio.
            self.move_origin(actual_host);
        }
        if rect_size(actual_source) != rect_size(self.last_source) {
            self.last_source = actual_source;
            let target = destination(self.host, self.source, actual_source);
            self.last_host = target;
            if target != actual_host {
                return SyncAction::ResizeHost { target };
            }
        }
        SyncAction::None
    }
}

fn protected(host: HWND) -> Result<()> {
    let mut affinity = 0;
    unsafe { GetWindowDisplayAffinity(host, &mut affinity) }.map_err(error)?;
    if affinity != WDA_EXCLUDEFROMCAPTURE.0 {
        return Err("Windows did not confirm capture exclusion.".into());
    }
    Ok(())
}

impl Host {
    fn new(tracking: Arc<Tracking>, anchor: RECT, initial: RECT) -> Result<Self> {
        register_host_class()?;
        unsafe {
            // Do NOT set WS_EX_NOACTIVATE: it causes Windows to ignore MA_ACTIVATE
            // when PinGleam is not the foreground process, blocking SetForegroundWindow
            // handoff to the parked source. WM_MOUSEACTIVATE returns MA_NOACTIVATE
            // whenever source is already foreground or activates directly.
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                HOST_CLASS,
                w!("PinGleam Off-record"),
                WS_POPUP | WS_THICKFRAME | WS_MAXIMIZEBOX | WS_MINIMIZEBOX | WS_SYSMENU,
                anchor.left,
                anchor.top,
                anchor.right - anchor.left,
                anchor.bottom - anchor.top,
                None,
                None,
                None,
                None,
            )
            .map_err(error)?;
            let state = Box::into_raw(Box::new(HostState {
                tracking,
                thumbnail: Cell::new(0),
                anchor: Cell::new(Anchor::new(anchor, initial)),
                in_size_move: Cell::new(false),
                drag_resized: Cell::new(false),
                dpi_changing: Cell::new(false),
                hidden_for_minimize: Cell::new(false),
                minimize_requested: Cell::new(None),
                last_drag_sync: Cell::new(None),
                pending_host_resize: Cell::new(false),
                capture_target: Cell::new(None),
                pressed_nc: Cell::new(None),
                last_move: Cell::new(None),
            }));
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
            let host = Self { hwnd, state };
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA).map_err(error)?;
            apply_glass(hwnd)?;
            // Best-effort Windows 11 frame cleanup: no extra host border, rounding or ghost animations.
            let no_border = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&raw const no_border).cast(),
                size_of_val(&no_border) as u32,
            );
            let no_round = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const no_round).cast(),
                size_of_val(&no_round) as u32,
            );
            let no_transitions = BOOL(1);
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TRANSITIONS_FORCEDISABLED,
                (&raw const no_transitions).cast(),
                size_of_val(&no_transitions) as u32,
            );
            // As in Alter, protect every new host before showing its first frame.
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).map_err(error)?;
            protected(hwnd)?;
            let thumbnail =
                DwmRegisterThumbnail(hwnd, handle(host.state().tracking.source)).map_err(error)?;
            host.state().thumbnail.set(thumbnail);
            Ok(host)
        }
    }

    fn draw(&self, target: RECT, thumb: (i32, i32), effect: Effect, repaint: bool) -> Result<()> {
        let width = target.right - target.left;
        let height = target.bottom - target.top;
        let dest = rect([0, 0, thumb.0.max(1), thumb.1.max(1)]);
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY,
            fVisible: BOOL(1),
            opacity: ((effect.opacity as u32 * 255 + 50) / 100) as u8,
            rcDestination: dest,
            ..Default::default()
        };
        unsafe {
            let style = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
            let next = if effect.click_through {
                style | WS_EX_TRANSPARENT.0
            } else {
                style & !WS_EX_TRANSPARENT.0
            };
            if style != next && SetWindowLongW(self.hwnd, GWL_EXSTYLE, next as i32) == 0 {
                return Err(error(Error::from_thread()));
            }
            let thumbnail = self.state().thumbnail.get();
            DwmUpdateThumbnailProperties(thumbnail, &props).map_err(error)?;
            self.state().tracking.set_thumbnail_rect(dest);
            self.state().tracking.set_thumbnail_opacity(props.opacity);
            let mut flags = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED;
            if bounds(self.hwnd).ok() == Some(target) {
                flags |= SWP_NOMOVE | SWP_NOSIZE;
            }
            SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                target.left,
                target.top,
                width,
                height,
                flags,
            )
            .map_err(error)?;
            if repaint {
                apply_glass(self.hwnd)?;
                let _ = RedrawWindow(
                    Some(self.hwnd),
                    None,
                    None,
                    RDW_INVALIDATE | RDW_ERASE | RDW_UPDATENOW | RDW_FRAME,
                );
            }
        }
        Ok(())
    }

    fn hide_for_minimize(&self) {
        self.state().hidden_for_minimize.set(true);
        self.state().hide_host(self.hwnd);
    }

    fn restore_from_minimize(&self, source: HWND, effect: Effect) -> Result<()> {
        let saved_host = rect(self.state().tracking.latest().screen);
        let anchor = self.state().anchor.get();
        let desired_source = anchor.desired_source_size(saved_host);
        let mut actual_source = bounds(source)?;
        if !outside(actual_source, desktop())
            || unsafe { IsZoomed(source) }.as_bool()
            || rect_size(actual_source) != desired_source
        {
            actual_source = park_with_size(source, desired_source)?;
        }
        protected(self.hwnd)?;
        self.state().hidden_for_minimize.set(false);
        if unsafe { IsIconic(self.hwnd) }.as_bool() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
        let thumb = anchor.thumbnail_size(actual_source);
        let mut next_anchor = anchor;
        next_anchor.finish_host_resize(saved_host, actual_source);
        self.state().anchor.set(next_anchor);
        self.draw(saved_host, thumb, effect, true)?;
        protected(self.hwnd)?;
        self.state().pending_host_resize.set(false);
        Ok(())
    }

    fn run(&self, source: HWND, mut effect: Effect, rx: mpsc::Receiver<Effect>) -> Result<()> {
        let mut last_effect = effect;
        loop {
            unsafe {
                MsgWaitForMultipleObjectsEx(None, 50, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
                let mut msg = MSG::default();
                // Bound a batch so heavy wheel traffic can't starve shutdown.
                for _ in 0..64 {
                    if !PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        break;
                    }
                    DispatchMessageW(&msg);
                }
            }
            loop {
                match rx.try_recv() {
                    Ok(next) => effect = next,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => return Ok(()),
                }
            }
            let source_exists = unsafe { IsWindow(Some(source)) }.as_bool();
            let source_visible = source_exists && unsafe { IsWindowVisible(source) }.as_bool();
            let source_iconic = source_exists && unsafe { IsIconic(source) }.as_bool();
            if !source_exists || is_source_hidden(source_visible, source_iconic) {
                // Close the mirror immediately when the source is destroyed or hides to tray
                // (e.g. ChatGPT/Claude close button calls SW_HIDE instead of DestroyWindow).
                self.state().hide_host(self.hwnd);
                if let Some(wake) = &self.state().tracking.wake {
                    let _ = wake.try_send(());
                }
                return Ok(());
            }
            protected(self.hwnd)?;

            let Some(actual_source) = source_frame(source)? else {
                self.state().minimize_requested.set(None);
                if !self.state().hidden_for_minimize.get()
                    || unsafe { IsWindowVisible(self.hwnd) }.as_bool()
                {
                    self.hide_for_minimize();
                }
                continue;
            };

            if self.state().hidden_for_minimize.get() {
                if let Some(since) = self.state().minimize_requested.get()
                    && since.elapsed() < MINIMIZE_WAIT
                {
                    if unsafe { IsWindowVisible(self.hwnd) }.as_bool() {
                        self.hide_for_minimize();
                    }
                    continue;
                }
                self.state().minimize_requested.set(None);
                self.restore_from_minimize(source, effect)?;
                last_effect = effect;
                continue;
            }

            let actual_host = bounds(self.hwnd)?;
            let mut anchor = self.state().anchor.get();
            let had_pending = self.state().pending_host_resize.replace(false);

            match anchor.reconcile(actual_host, actual_source, had_pending) {
                SyncAction::ResizeSource { size } => {
                    // SetWindowPos calls into the source thread, which may
                    // clamp the size, refuse it or minimize before returning.
                    // Keep the tracked host placement intact while iconic.
                    let _ = resize_parked(source, size, false);
                    let Some(actual_source) = source_frame(source)? else {
                        self.hide_for_minimize();
                        continue;
                    };
                    let thumb = anchor.thumbnail_size(actual_source);
                    let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
                    let final_host = if !zoomed && thumb != rect_size(actual_host) {
                        rect([
                            actual_host.left,
                            actual_host.top,
                            actual_host.left.saturating_add(thumb.0),
                            actual_host.top.saturating_add(thumb.1),
                        ])
                    } else {
                        actual_host
                    };
                    anchor.finish_host_resize(final_host, actual_source);
                    self.state().anchor.set(anchor);
                    self.draw(final_host, thumb, effect, true)?;
                    last_effect = effect;
                    self.state().pending_host_resize.set(false);
                    if let Some(wake) = &self.state().tracking.wake {
                        let _ = wake.try_send(());
                    }
                }
                SyncAction::ResizeHost { target } => {
                    self.state().anchor.set(anchor);
                    let thumb = anchor.thumbnail_size(actual_source);
                    self.draw(target, thumb, effect, true)?;
                    last_effect = effect;
                    self.state().pending_host_resize.set(false);
                    if let Some(wake) = &self.state().tracking.wake {
                        let _ = wake.try_send(());
                    }
                }
                SyncAction::None => {
                    self.state().anchor.set(anchor);
                    if had_pending || last_effect != effect {
                        let thumb = anchor.thumbnail_size(actual_source);
                        self.draw(actual_host, thumb, effect, had_pending)?;
                        last_effect = effect;
                        self.state().pending_host_resize.set(false);
                    }
                }
            }
        }
    }
}

pub(super) struct Mirror {
    tx: Option<mpsc::Sender<Effect>>,
    worker: Option<thread::JoinHandle<Result<()>>>,
    hwnd: Hwnd,
    tracking: Arc<Tracking>,
}

impl Mirror {
    fn start(
        source: Original,
        placement: Placement,
        initial: RECT,
        effect: Effect,
        wake: Option<mpsc::SyncSender<()>>,
    ) -> Result<Self> {
        let (ready, started) = mpsc::sync_channel(1);
        let (tx, rx) = mpsc::channel();
        let tracking = Tracking::new(&source, placement, wake);
        let host_tracking = tracking.clone();
        // Inherit the caller's Win32 desktop so hidden-desktop tests stay isolated.
        let caller_desktop = unsafe { GetThreadDesktop(GetCurrentThreadId()) } as usize;
        let worker = thread::Builder::new()
            .name("Off-record".into())
            .spawn(move || {
                if caller_desktop != 0 {
                    unsafe {
                        let current = GetThreadDesktop(GetCurrentThreadId()) as usize;
                        if current != caller_desktop {
                            let _ = SetThreadDesktop(caller_desktop as *mut c_void);
                        }
                    }
                }
                let _dpi = Physical::enter()?;
                let anchor = rect(placement.screen);
                let host = Host::new(host_tracking, anchor, initial)?;
                let thumb = host.state().anchor.get().thumbnail_size(initial);
                host.draw(anchor, thumb, effect, true)?;
                protected(host.hwnd)?;
                let _ = ready.send(host.hwnd.0 as usize);
                host.run(handle(source.hwnd), effect, rx)
            })
            .map_err(|e| e.to_string())?;
        let Ok(hwnd) = started.recv() else {
            return Err(worker
                .join()
                .ok()
                .and_then(Result::err)
                .unwrap_or_else(|| "Off-record failed to start.".into()));
        };
        Ok(Self {
            tx: Some(tx),
            worker: Some(worker),
            hwnd,
            tracking,
        })
    }

    pub(super) fn update(&self, effect: Effect) -> Result<()> {
        self.tx
            .as_ref()
            .unwrap()
            .send(effect)
            .map_err(|_| "The Off-record window closed.".to_string())?;
        if self.hwnd != 0 {
            let host = handle(self.hwnd);
            let mut pid = 0;
            unsafe {
                GetWindowThreadProcessId(host, Some(&mut pid));
                if pid == std::process::id() {
                    let _ = PostMessageW(Some(host), WM_NULL, WPARAM(0), LPARAM(0));
                }
            }
        }
        Ok(())
    }

    fn active(&self) -> bool {
        self.worker.as_ref().is_some_and(|w| !w.is_finished())
    }
}

impl Drop for Mirror {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            // A caption drag runs a modal loop inside DispatchMessage. Let
            // unpin/quit interrupt it before waiting for the worker to exit.
            if self.hwnd != 0 && !worker.is_finished() {
                let host = handle(self.hwnd);
                let mut pid = 0;
                unsafe {
                    GetWindowThreadProcessId(host, Some(&mut pid));
                    if pid == std::process::id() {
                        let _ = PostMessageW(Some(host), WM_CANCELMODE, WPARAM(0), LPARAM(0));
                    }
                }
            }
            let _ = worker.join();
        }
    }
}

impl Pin {
    pub(super) fn close_mirror(&mut self) {
        if let Some(mirror) = self.mirror.take() {
            let tracking = mirror.tracking.clone();
            drop(mirror);
            self.placement = Some(tracking.latest());
        }
    }

    pub(super) fn current_placement(&self) -> Option<Placement> {
        self.mirror
            .as_ref()
            .map(|m| m.tracking.latest())
            .or(self.placement)
    }

    pub(super) fn mirror_hwnd(&self) -> Option<Hwnd> {
        self.mirror
            .as_ref()
            .filter(|m| m.active() && m.hwnd != 0)
            .map(|m| m.hwnd)
    }

    #[cfg(debug_assertions)]
    pub fn mirror_debug_info(&self) -> Option<(Hwnd, [i32; 4], u8)> {
        self.mirror
            .as_ref()
            .filter(|m| m.active() && m.hwnd != 0)
            .map(|m| {
                (
                    m.hwnd,
                    m.tracking.thumbnail_rect(),
                    m.tracking.thumbnail_opacity(),
                )
            })
    }

    pub fn off_record(&self) -> bool {
        self.mirror.as_ref().is_some_and(Mirror::active)
    }
}

impl<W: Windows, J: Journal> Board<W, J> {
    fn stop_mirror(&mut self, i: usize) -> Result<()> {
        let pin = &mut self.pins[i];
        if std::mem::take(&mut pin.editing) {
            let (hwnd, effect) = (pin.saved.hwnd, pin.effect);
            return self.apply(hwnd, effect);
        }
        pin.close_mirror();
        let Some(placement) = pin.placement else {
            return Ok(());
        };
        if !self.windows.matches(&pin.saved) {
            self.prune()?;
            return Err("Window closed.".into());
        }
        if self.windows.is_hidden(&pin.saved) {
            self.prune()?;
            return Ok(());
        }
        if let Err(e) = self.windows.restore_placement(&pin.saved, &placement) {
            self.persist().map_err(|save| format!("{e} {save}"))?;
            return Err(e);
        }
        pin.placement = None;
        let effect = pin.effect;
        let hwnd = pin.saved.hwnd;
        let applied = self.apply(hwnd, effect);
        applied.and(self.persist())
    }

    pub fn set_off_record(&mut self, hwnd: Hwnd, on: bool) -> Result<()> {
        let i = self.find(hwnd)?;
        if !on {
            self.stop_mirror(i)?;
            return self.sync_remembered(hwnd);
        }
        let pin = &self.pins[i];
        if !self.windows.matches(&pin.saved) || self.windows.is_hidden(&pin.saved) {
            return Err("Window closed.".into());
        }
        if pin.off_record() {
            return Ok(());
        }
        if pin.placement.is_some() {
            return Err("Restore the Off-record source before trying again.".into());
        }
        let placement = snapshot(handle(hwnd))?;
        let wake = self.move_wake.clone();
        let initial_effect = self.mirror_effect(pin.effect);
        self.begin_mirror(i, placement, |windows, pin| {
            let initial = park(handle(hwnd))?;
            // The thumbnail alone owns opacity and pointer transparency.
            windows.apply(
                &pin.saved,
                Effect {
                    opacity: 100,
                    click_through: false,
                },
            )?;
            let _dpi = Physical::enter()?;
            if !windows.matches(&pin.saved) || !outside(bounds(handle(hwnd))?, desktop()) {
                return Err("The window did not stay outside the shared desktop.".into());
            }
            Mirror::start(pin.saved.clone(), placement, initial, initial_effect, wake)
        })?;
        self.sync_remembered(hwnd)
    }

    fn begin_mirror(
        &mut self,
        i: usize,
        placement: Placement,
        start: impl FnOnce(&W, &Pin) -> Result<Mirror>,
    ) -> Result<()> {
        self.pins[i].placement = Some(placement);
        if let Err(e) = self.persist() {
            self.pins[i].placement = None;
            return Err(e);
        }
        self.pins[i].editing = false;
        let pin = &self.pins[i];
        let result = if self.windows.matches(&pin.saved) {
            start(&self.windows, pin)
        } else {
            Err("Window closed.".into())
        };
        match result {
            Ok(host) => {
                self.pins[i].mirror = Some(host);
                Ok(())
            }
            Err(e) => match self.stop_mirror(i) {
                Ok(()) => Err(e),
                Err(repair) => Err(format!("{e} Restore failed: {repair}")),
            },
        }
    }

    // Editing restores the real window. It IS visible to the share until focus leaves.
    pub fn touch_source(&mut self, hwnd: Hwnd) -> Result<()> {
        let _ = self.end_peek();
        let i = self.find(hwnd)?;
        if !self.pins[i].off_record() {
            return Err("Off-record is not active.".into());
        }
        self.stop_mirror(i)?;
        let mut effect = self.pins[i].effect;
        effect.click_through = false;
        if self.windows.apply(&self.pins[i].saved, effect).is_err()
            || !unsafe { SetForegroundWindow(handle(hwnd)) }.as_bool()
        {
            self.set_off_record(hwnd, true)
                .map_err(|e| format!("The source may be visible to the share. {e}"))?;
            return Err("Windows did not allow editing. Off-record is back on.".into());
        }
        self.pins[i].editing = true;
        Ok(())
    }

    pub(super) fn refresh_mirrors(&mut self) -> Result<bool> {
        let mut changed = false;
        let mut resume = Vec::new();
        let mut errors = Vec::new();
        for pin in &mut self.pins {
            let id = pin.saved.hwnd;
            if pin.editing && foreground() != id {
                pin.editing = false;
                resume.push(id);
            } else if pin.mirror.is_some() {
                let result = if pin.off_record() {
                    check_parked(handle(id))
                } else {
                    Err("The Off-record host stopped.".into())
                };
                if let Err(e) = result {
                    pin.close_mirror();
                    errors.push(format!("{e} Off-record stopped. The source may be visible to the share. Unpin to restore it."));
                }
            }
        }
        for id in resume {
            changed = true;
            if let Err(e) = self.set_off_record(id, true) {
                errors.push(format!(
                    "Off-record did not resume. The source may be visible to the share. {e}"
                ));
            }
        }
        if errors.is_empty() {
            Ok(changed)
        } else {
            if let Err(e) = self.persist() {
                errors.push(e);
            }
            Err(errors.join("\n"))
        }
    }
}

fn check_parked(h: HWND) -> Result<()> {
    let _dpi = Physical::enter()?;
    if unsafe { IsIconic(h) }.as_bool() || !unsafe { IsWindowVisible(h) }.as_bool() {
        return Ok(());
    }
    if !outside(bounds(h)?, desktop()) {
        park(h)?;
    }
    Ok(())
}
