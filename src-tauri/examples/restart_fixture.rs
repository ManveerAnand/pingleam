//! Disposable close-to-tray process tree for the private-desktop restart smoke.
use std::{path::PathBuf, sync::OnceLock};
use windows::{
    Win32::{Foundation::*, System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*},
    core::w,
};

static STATE: OnceLock<PathBuf> = OnceLock::new();

unsafe extern "system" fn tray_procedure(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLOSE {
        let _ = std::fs::write(STATE.get().unwrap().join("tray-host-closed"), b"closed");
    }
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

unsafe extern "system" fn procedure(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_APP + 1 {
        unsafe {
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
        }
        let _ = std::fs::write(STATE.get().unwrap().join("recovered"), b"app-owned show");
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        unsafe {
            let _ = ShowWindow(h, SW_HIDE);
        }
        let _ = std::fs::write(STATE.get().unwrap().join("hidden"), b"closed to tray");
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(h, msg, wp, lp) }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.iter().any(|s| s == "--child") {
        std::thread::sleep(std::time::Duration::from_secs(120));
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let state = args
        .iter()
        .position(|s| s == "--state")
        .map(|i| PathBuf::from(&args[i + 1]))
        .unwrap_or_else(|| exe.parent().unwrap().join("state"));
    std::fs::create_dir_all(&state).unwrap();
    STATE.set(state.clone()).unwrap();
    // A second launch asks the original process to show itself. No external show.
    if let (Ok(window), Ok(pid)) = (
        std::fs::read_to_string(state.join("window")),
        std::fs::read_to_string(state.join("pid")),
    ) && let (Ok(window), Ok(pid)) = (window.parse::<usize>(), pid.parse::<u32>())
    {
        unsafe {
            let window = HWND(window as *mut std::ffi::c_void);
            let mut current_pid = 0;
            GetWindowThreadProcessId(window, Some(&mut current_pid));
            if current_pid == pid && IsWindow(Some(window)).as_bool() {
                PostMessageW(Some(window), WM_APP + 1, WPARAM(0), LPARAM(0)).unwrap();
                return;
            }
        }
    }
    if args
        .iter()
        .any(|s| s == "--disable-backgrounding-occluded-windows")
    {
        std::fs::write(state.join("live-flag"), b"received").unwrap();
    }
    // Keep the child alive after WM_CLOSE, just like Electron renderer processes.
    let mut child = std::process::Command::new(&exe)
        .arg("--child")
        .spawn()
        .unwrap();
    std::fs::write(state.join("child"), child.id().to_string()).unwrap();
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None).unwrap().0);
        let class = w!("Chrome_WidgetWin_1");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: class,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&wc), 0);
        let tray_class = w!("RestartFixtureTrayHost");
        let tray_wc = WNDCLASSW {
            lpfnWndProc: Some(tray_procedure),
            hInstance: instance,
            lpszClassName: tray_class,
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&tray_wc), 0);
        let _tray_host = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            tray_class,
            w!("Tray helper"),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )
        .unwrap();
        let window = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!("Restart fixture"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            60,
            60,
            400,
            240,
            None,
            None,
            Some(instance),
            None,
        )
        .unwrap();
        std::fs::write(state.join("window"), (window.0 as usize).to_string()).unwrap();
        std::fs::write(state.join("pid"), std::process::id().to_string()).unwrap();
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}
