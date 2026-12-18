//! Off-record uses a PinGleam-owned DWM destination. Its latest placement
//! crosses a restart. A recovered pin has no live mirror.
use super::{Board, Effect, Hwnd, Journal, Original, Pin, Result, Windows};
use crate::win::{foreground, handle};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        UI::{
            HiDpi::*,
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
    core::{BOOL, Error, w},
};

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

fn snapshot(h: HWND) -> Result<Placement> {
    let _dpi = Physical::enter()?;
    if unsafe { IsIconic(h).as_bool() || !IsWindowVisible(h).as_bool() } {
        return Err("Restore the window before turning on Off-record.".into());
    }
    let mut p = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe { GetWindowPlacement(h, &mut p) }.map_err(error)?;
    Ok(Placement {
        screen: edges(bounds(h)?),
        normal: edges(p.rcNormalPosition),
        min: [p.ptMinPosition.x, p.ptMinPosition.y],
        max: [p.ptMaxPosition.x, p.ptMaxPosition.y],
        maximized: p.showCmd == SW_SHOWMAXIMIZED.0 as u32,
    })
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
    let mut placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: SW_SHOWNOACTIVATE.0 as u32,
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
    };
    unsafe {
        SetWindowPlacement(h, &placement).map_err(error)?;
        if p.maximized {
            placement.showCmd = SW_SHOWMAXIMIZED.0 as u32;
            SetWindowPlacement(h, &placement).map_err(error)?;
        } else if edges(bounds(h)?) != p.screen {
            SetWindowPos(
                h,
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
            .map_err(error)?;
        }
    }
    let actual = snapshot(h)?;
    if actual.screen != p.screen
        || actual.maximized != p.maximized
        || (p.maximized && actual.normal != p.normal)
    {
        return Err("Windows could not restore the window position and size. Retry Unpin.".into());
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

fn park(h: HWND) -> Result<RECT> {
    let _dpi = Physical::enter()?;
    let r = bounds(h)?;
    let (x, y) = parking(r, desktop())?;
    unsafe {
        if IsIconic(h).as_bool() {
            return Err("Restore the window before using Off-record.".into());
        }
        if IsZoomed(h).as_bool() {
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        SetWindowPos(
            h,
            None,
            x,
            y,
            r.right - r.left,
            r.bottom - r.top,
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

fn wheel(host: HWND, source: HWND, pid: u32, keys: WPARAM, pos: LPARAM) -> Result<()> {
    let cursor = POINT {
        x: pos.0 as i16 as i32,
        y: (pos.0 >> 16) as i16 as i32,
    };
    let mut actual_pid = 0;
    unsafe {
        GetWindowThreadProcessId(source, Some(&mut actual_pid));
        if actual_pid != pid {
            return Ok(());
        }
        let Some(screen) = mapped_point(bounds(host)?, bounds(source)?, cursor) else {
            return Ok(());
        };
        let mut target = source;
        // WindowFromPoint can't find a parked child. Descend in client coordinates.
        for _ in 0..64 {
            let mut local = screen;
            if !ScreenToClient(target, &mut local).as_bool() {
                break;
            }
            let child = ChildWindowFromPointEx(
                target,
                local,
                CWP_SKIPINVISIBLE | CWP_SKIPDISABLED | CWP_SKIPTRANSPARENT,
            );
            if child.is_invalid() || child == target {
                break;
            }
            target = child;
        }
        if GetAncestor(target, GA_ROOT) == source {
            let packed = screen.x as u16 as u32 | ((screen.y as u16 as u32) << 16);
            PostMessageW(Some(target), WM_MOUSEWHEEL, keys, LPARAM(packed as isize))
                .map_err(error)?;
        }
    }
    Ok(())
}

struct Tracking {
    source: Hwnd,
    pid: u32,
    tool_window: bool,
    placement: Mutex<Placement>,
    wake: Option<mpsc::SyncSender<()>>,
}

impl Tracking {
    fn new(
        source: &Original,
        placement: Placement,
        wake: Option<mpsc::SyncSender<()>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            source: source.hwnd,
            pid: source.pid,
            tool_window: source.original_ex_style & WS_EX_TOOLWINDOW.0 != 0,
            placement: Mutex::new(placement),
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
}

fn hit_test(style: u32) -> LRESULT {
    if style & WS_EX_TRANSPARENT.0 != 0 {
        LRESULT(HTTRANSPARENT as isize)
    } else {
        LRESULT(HTCAPTION as isize)
    }
}

unsafe extern "system" fn host_proc(
    host: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    thumbnail: usize,
    data: usize,
) -> LRESULT {
    // Host owns the Arc until after DestroyWindow. Never hold the placement
    // lock across a Win32 call: a native move can reenter this procedure.
    let tracking = unsafe { &*(data as *const Tracking) };
    match msg {
        WM_NCCALCSIZE => return LRESULT(0), // Keep the entire snap-capable frame drawable.
        WM_NCHITTEST => return hit_test(unsafe { GetWindowLongW(host, GWL_EXSTYLE) } as u32),
        WM_NCLBUTTONDOWN if w.0 == HTCAPTION as usize => {
            return unsafe { DefWindowProcW(host, msg, w, l) };
        }
        WM_DPICHANGED => {
            // The suggested rectangle is in physical pixels on the new monitor.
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
            return LRESULT(0);
        }
        WM_WINDOWPOSCHANGED if !unsafe { IsIconic(host) }.as_bool() => {
            if let Ok(r) = bounds(host) {
                tracking.record(r, workspace_offset(r, tracking.tool_window));
            }
        }
        WM_SIZE if w.0 != SIZE_MINIMIZED as usize => {
            // The native modal loop can resize the destination before run() resumes.
            if let Ok(r) = bounds(host) {
                let props = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_RECTDESTINATION,
                    rcDestination: rect([0, 0, r.right - r.left, r.bottom - r.top]),
                    ..Default::default()
                };
                let _ = unsafe { DwmUpdateThumbnailProperties(thumbnail as isize, &props) };
            }
        }
        WM_EXITSIZEMOVE => {
            if let Some(wake) = &tracking.wake {
                let _ = wake.try_send(());
            }
        }
        WM_MOUSEWHEEL => {
            let _ = wheel(host, handle(tracking.source), tracking.pid, w, l);
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefSubclassProc(host, msg, w, l) }
}

// Each host has a message pump independent of Tauri and the board lock.
// Only this thread owns the HWND and thumbnail, and it never moves the source.
struct Host {
    hwnd: HWND,
    thumbnail: isize,
    tracking: Arc<Tracking>,
}

impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            if self.thumbnail != 0 {
                let _ = RemoveWindowSubclass(self.hwnd, Some(host_proc), self.thumbnail as usize);
                let _ = DwmUnregisterThumbnail(self.thumbnail);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn destination(anchor: RECT, initial: RECT, current: RECT) -> RECT {
    // The parked source and the on-screen anchor can have different DPI.
    let scale = |size: i32, from: i32, to: i32| {
        ((size as i64 * to as i64 + from as i64 / 2) / from as i64).clamp(1, i32::MAX as i64) as i32
    };
    let w = scale(
        current.right - current.left,
        initial.right - initial.left,
        anchor.right - anchor.left,
    );
    let h = scale(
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

// Rebase only when Windows moved or resized the host independently. Keeping
// the same baseline across source resizes avoids accumulating rounding error.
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

    fn target(&mut self, actual: RECT, source: RECT) -> RECT {
        if actual != self.last_host {
            let size = |r: RECT| (r.right - r.left, r.bottom - r.top);
            if size(actual) == size(self.last_host) {
                // Moving a rounded frame must not change the scale ratio.
                let (width, height) = size(self.host);
                self.host = rect([
                    actual.left,
                    actual.top,
                    actual.left + width,
                    actual.top + height,
                ]);
            } else {
                self.host = actual;
                self.source = self.last_source;
            }
        }
        self.last_source = source;
        self.last_host = destination(self.host, self.source, source);
        self.last_host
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
    fn new(tracking: Arc<Tracking>, anchor: RECT) -> Result<Self> {
        unsafe {
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                w!("STATIC"),
                w!("PinGleam Off-record"),
                WS_POPUP | WS_THICKFRAME | WS_MAXIMIZEBOX | WINDOW_STYLE(4), // SS_BLACKRECT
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
            let mut host = Self {
                hwnd,
                thumbnail: 0,
                tracking,
            };
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA).map_err(error)?;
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
            glass.map_err(error)?;
            // As in Alter, protect every new host before showing its first frame.
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).map_err(error)?;
            protected(hwnd)?;
            host.thumbnail =
                DwmRegisterThumbnail(hwnd, handle(host.tracking.source)).map_err(error)?;
            if !SetWindowSubclass(
                hwnd,
                Some(host_proc),
                host.thumbnail as usize,
                Arc::as_ptr(&host.tracking) as usize,
            )
            .as_bool()
            {
                return Err("Cannot initialize the Off-record window.".into());
            }
            Ok(host)
        }
    }

    fn draw(&self, target: RECT, effect: Effect) -> Result<()> {
        let width = target.right - target.left;
        let height = target.bottom - target.top;
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY,
            fVisible: BOOL(1),
            opacity: ((effect.opacity as u32 * 255 + 50) / 100) as u8,
            rcDestination: rect([0, 0, width, height]),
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
            DwmUpdateThumbnailProperties(self.thumbnail, &props).map_err(error)?;
            let mut flags = SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED;
            if bounds(self.hwnd)? == target {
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
        }
        Ok(())
    }

    fn run(
        &self,
        source: HWND,
        anchor: RECT,
        initial: RECT,
        mut effect: Effect,
        rx: mpsc::Receiver<Effect>,
    ) -> Result<()> {
        let mut anchor = Anchor::new(anchor, initial);
        let mut last_effect = effect;
        loop {
            unsafe {
                MsgWaitForMultipleObjectsEx(None, 80, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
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
            if unsafe { !IsWindow(Some(source)).as_bool() || IsIconic(source).as_bool() } {
                return Err("Off-record source closed or minimized.".into());
            }
            protected(self.hwnd)?;
            let actual = rect(self.tracking.latest().screen);
            let target = anchor.target(actual, bounds(source)?);
            if actual != target || last_effect != effect {
                self.draw(target, effect)?;
                last_effect = effect;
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
        let worker = thread::Builder::new()
            .name("Off-record".into())
            .spawn(move || {
                let _dpi = Physical::enter()?;
                let anchor = rect(placement.screen);
                let host = Host::new(host_tracking, anchor)?;
                host.draw(anchor, effect)?;
                protected(host.hwnd)?;
                let _ = ready.send(host.hwnd.0 as usize);
                host.run(handle(source.hwnd), anchor, initial, effect, rx)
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
            .map_err(|_| "The Off-record window closed.".into())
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
            return self.stop_mirror(i);
        }
        let pin = &self.pins[i];
        if !self.windows.matches(&pin.saved) {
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
            Mirror::start(pin.saved.clone(), placement, initial, pin.effect, wake)
        })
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
    if !outside(bounds(h)?, desktop()) {
        park(h)?;
    }
    Ok(())
}
