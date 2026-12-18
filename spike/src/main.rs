mod mirror;
use std::{
    env, thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{BOOL, Error, Result, w},
};

fn settle(ms: u64) {
    let start = Instant::now();
    unsafe {
        let mut msg = MSG::default();
        while start.elapsed() < Duration::from_millis(ms) {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

fn identity(h: HWND) -> (u32, String) {
    let mut pid = 0;
    let mut buf = [0; 256];
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        let n = GetClassNameW(h, &mut buf);
        (pid, String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn style(h: HWND) -> u32 {
    unsafe { GetWindowLongW(h, GWL_EXSTYLE) as u32 }
}

unsafe extern "system" fn list(h: HWND, _: LPARAM) -> BOOL {
    if unsafe { IsWindowVisible(h) }.as_bool() {
        let (pid, class) = identity(h);
        if matches!(
            class.as_str(),
            "Notepad"
                | "Chrome_WidgetWin_1"
                | "ApplicationFrameWindow"
                | "Windows.UI.Core.CoreWindow"
                | "WinUIDesktopWin32WindowClass"
                | "CalcFrame"
                | "SUMATRA_PDF_FRAME"
                | "AcrobatSDIWindow"
        ) {
            println!(
                "hwnd={} pid={pid} class={class} style={:#010x}",
                h.0 as usize,
                style(h)
            );
        }
    }
    BOOL(1)
}

fn set_style(h: HWND, bits: u32) -> Result<()> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        if SetWindowLongW(h, GWL_EXSTYLE, bits as i32) == 0 && GetLastError() != ERROR_SUCCESS {
            return Err(Error::from_thread());
        }
    }
    Ok(())
}

fn place(h: HWND, after: HWND) -> Result<()> {
    unsafe {
        SetWindowPos(
            h,
            Some(after),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
    }
}

fn point(h: HWND) -> Result<POINT> {
    let mut rect = RECT::default();
    unsafe {
        GetWindowRect(h, &mut rect)?;
    }
    Ok(POINT {
        x: (rect.left + rect.right) / 2,
        y: (rect.top + rect.bottom) / 2,
    })
}

fn hit(h: HWND) -> Result<bool> {
    let p = point(h)?;
    unsafe { Ok(GetAncestor(WindowFromPoint(p), GA_ROOT) == h) }
}

fn wheel_child(h: HWND) -> Result<Option<HWND>> {
    let center = point(h)?;
    unsafe {
        let child = WindowFromPoint(center);
        if child != h && GetAncestor(child, GA_ROOT) == h {
            return Ok(Some(child));
        }
        // Chromium can hit-test to the frame even with a visible renderer at this point.
        let mut previous = None;
        while let Ok(render) =
            FindWindowExW(Some(h), previous, w!("Chrome_RenderWidgetHostHWND"), None)
        {
            let mut r = RECT::default();
            GetWindowRect(render, &mut r)?;
            if IsWindowVisible(render).as_bool()
                && (r.left..r.right).contains(&center.x)
                && (r.top..r.bottom).contains(&center.y)
            {
                return Ok(Some(render));
            }
            previous = Some(render);
        }
        Ok(None)
    }
}

struct Restore {
    hwnd: HWND,
    id: (u32, String),
    original: u32,
    previous: Option<HWND>,
    layer: Option<(COLORREF, u8, LAYERED_WINDOW_ATTRIBUTES_FLAGS)>,
    affinity: Option<WINDOW_DISPLAY_AFFINITY>,
    done: bool,
}

impl Restore {
    fn snapshot(h: HWND) -> Result<Self> {
        let original = style(h);
        let mut layer = None;
        if original & WS_EX_LAYERED.0 != 0 {
            let (mut key, mut alpha, mut flags) = Default::default();
            // Do not touch per-pixel layered windows whose attributes cannot be saved.
            unsafe {
                GetLayeredWindowAttributes(h, Some(&mut key), Some(&mut alpha), Some(&mut flags))?;
            }
            layer = Some((key, alpha, flags));
        }
        let previous = unsafe { GetWindow(h, GW_HWNDPREV).ok() };
        Ok(Self {
            hwnd: h,
            id: identity(h),
            original,
            previous,
            layer,
            affinity: None,
            done: false,
        })
    }

    fn restore(&mut self) -> Result<()> {
        let h = self.hwnd;
        if identity(h) != self.id {
            return Err(Error::new(E_FAIL, "target disappeared or replaced"));
        }
        // Attempt all independent repairs even if one fails.
        let affinity = self
            .affinity
            .map_or(Ok(()), |a| unsafe { SetWindowDisplayAffinity(h, a) });
        let ex = set_style(h, self.original);
        let layer = self.layer.map_or(Ok(()), |(k, a, f)| unsafe {
            SetLayeredWindowAttributes(h, k, a, f)
        });
        let top = self.original & WS_EX_TOPMOST.0;
        let z = place(
            h,
            if top == 0 {
                HWND_NOTOPMOST
            } else {
                HWND_TOPMOST
            },
        );
        if let Some(prev) = self.previous
            && unsafe { IsWindow(Some(prev)) }.as_bool()
            && style(prev) & WS_EX_TOPMOST.0 == top
        {
            place(h, prev)?;
        }
        settle(180);
        let actual = style(h);
        println!(
            "restored={actual:#010x} topmost={} exact={}",
            actual & WS_EX_TOPMOST.0 != 0,
            actual == self.original
        );
        affinity.and(ex).and(layer).and(z)?;
        if actual != self.original {
            return Err(Error::new(E_FAIL, "style mismatch on restore"));
        }
        self.done = true;
        Ok(())
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        if !self.done
            && let Err(e) = self.restore()
        {
            eprintln!("RESTORE FAILED {e}");
        }
    }
}

fn pin(h: HWND) -> Result<Option<HWND>> {
    let mut saved = Restore::snapshot(h)?;
    println!(
        "target={:?} original={:#010x} topmost={}",
        saved.id,
        saved.original,
        saved.original & WS_EX_TOPMOST.0 != 0
    );
    place(h, HWND_TOPMOST)?;
    set_style(h, style(h) | WS_EX_LAYERED.0)?;
    let mut alpha = 0;
    unsafe {
        SetLayeredWindowAttributes(h, COLORREF(0), 128, LWA_ALPHA)?;
        settle(300);
        GetLayeredWindowAttributes(h, None, Some(&mut alpha), None)?;
    }
    let pinned = style(h);
    let child = wheel_child(h)?;
    println!(
        "pinned={pinned:#010x} topmost={} alpha={alpha} hit={}",
        pinned & WS_EX_TOPMOST.0 != 0,
        hit(h)?
    );
    for on in [true, false] {
        set_style(
            h,
            if on {
                pinned | WS_EX_TRANSPARENT.0
            } else {
                pinned & !WS_EX_TRANSPARENT.0
            },
        )?;
        settle(220);
        println!("clickThrough={on} style={:#010x} hit={}", style(h), hit(h)?);
    }
    // Read affinity while layered. Save it in case the foreign call unexpectedly succeeds.
    unsafe {
        let mut original = 0;
        GetWindowDisplayAffinity(h, &mut original)?;
        SetLastError(ERROR_SUCCESS);
        let result = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
        let err = GetLastError().0;
        if result.is_ok() {
            saved.affinity = Some(WINDOW_DISPLAY_AFFINITY(original));
        }
        println!(
            "foreign WDA={} GetLastError={err} original affinity={original}",
            result.is_ok()
        );
    }
    saved.restore()?;
    Ok(child)
}

fn main() -> Result<()> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)?;
    }
    let args: Vec<_> = env::args().collect();
    if args.len() == 1 {
        return unsafe { EnumWindows(Some(list), LPARAM(0)) };
    }
    assert_eq!(
        args.len(),
        3,
        "supply a disposable, restored HWND and its PID"
    );
    let h = HWND(args[1].parse::<usize>().unwrap() as *mut _);
    let id = identity(h);
    assert_ne!(id.0, 0);
    assert_eq!(id.0, args[2].parse::<u32>().unwrap());
    assert!(unsafe {
        IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() && GetAncestor(h, GA_ROOT) == h
    });
    let child = pin(h)?;
    let mut failure = None;
    for layered in [false, true] {
        assert_eq!(identity(h), id);
        if let Err(e) = mirror::measure(h, layered, child) {
            eprintln!("mirror layered={layered}: {e}");
            failure = Some(e);
        }
    }
    assert_eq!(identity(h), id);
    println!("final style={:#010x}", style(h));
    failure.map_or(Ok(()), Err)
}
