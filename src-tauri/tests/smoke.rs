//! Close the normal tray instance. Only the hotkey test needs an unlocked desktop.
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};

fn pump() {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
    std::thread::sleep(Duration::from_millis(10));
}

fn wait(label: &str, mut check: impl FnMut() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(
            start.elapsed() < Duration::from_secs(15),
            "timed out waiting for {label}"
        );
        pump();
    }
}

struct App {
    child: Child,
    dir: PathBuf,
}
impl App {
    fn start(dir: &Path) -> Self {
        let _ = fs::remove_file(dir.join("ready"));
        let child = Command::new(env!("CARGO_BIN_EXE_pingleam"))
            .env("WINDOW_PIN_TEST_DIR", dir)
            .spawn()
            .unwrap();
        let mut app = Self {
            child,
            dir: dir.into(),
        };
        wait("app and shortcuts", || {
            assert!(
                app.child.try_wait().unwrap().is_none(),
                "app exited, close any existing tray instance"
            );
            dir.join("ready").exists()
        });
        app
    }

    fn stop(&mut self) {
        fs::write(self.dir.join("quit"), b"").unwrap();
        wait("clean exit", || self.child.try_wait().unwrap().is_some());
        assert!(self.child.wait().unwrap().success());
    }
}
impl Drop for App {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = fs::write(self.dir.join("quit"), b"");
            for _ in 0..150 {
                if let Ok(Some(_)) = self.child.try_wait() {
                    return;
                }
                pump();
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn focus(h: HWND) {
    unsafe {
        if GetForegroundWindow() == h {
            return;
        }
        // Windows blocks SetForegroundWindow from background test runners unless input is active.
        let alt = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_MENU,
                        dwFlags: KEYBD_EVENT_FLAGS::default(),
                        ..Default::default()
                    },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_MENU,
                        dwFlags: KEYEVENTF_KEYUP,
                        ..Default::default()
                    },
                },
            },
        ];
        let _ = SendInput(&alt, size_of::<INPUT>() as i32);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = BringWindowToTop(h);
        let _ = SetForegroundWindow(h);
        wait("fixture focus", || {
            if GetForegroundWindow() == h {
                return true;
            }
            let _ = SetForegroundWindow(h);
            false
        });
    }
}

fn chord(h: HWND, key: VIRTUAL_KEY) {
    focus(h);
    send_keys(h, &[VK_CONTROL, VK_MENU, VK_SHIFT, key]);
}
fn send_keys(h: HWND, keys: &[VIRTUAL_KEY]) {
    unsafe {
        let mut events = Vec::new();
        for (i, k) in keys.iter().chain(keys.iter().rev()).enumerate() {
            let mut flags = if i < keys.len() {
                KEYBD_EVENT_FLAGS::default()
            } else {
                KEYEVENTF_KEYUP
            };
            if matches!(*k, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT) {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            let scan = MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_VSC) as u16;
            events.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: *k,
                        wScan: scan,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            });
        }
        assert_eq!(GetForegroundWindow(), h);
        assert_eq!(
            SendInput(&events, size_of::<INPUT>() as i32),
            events.len() as u32
        );
    }
}

fn style(h: HWND) -> u32 {
    unsafe { GetWindowLongW(h, GWL_EXSTYLE) as u32 }
}
fn alpha(h: HWND) -> Option<u8> {
    let mut value = 0;
    unsafe {
        GetLayeredWindowAttributes(h, None, Some(&mut value), None)
            .ok()
            .map(|_| value)
    }
}
fn journal(dir: &Path) -> Vec<serde_json::Value> {
    fs::read(dir.join("restore.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn owned_by(hwnd: HWND, expected: u32) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid == expected
}

struct Cursor {
    original: POINT,
    target: POINT,
}
impl Drop for Cursor {
    fn drop(&mut self) {
        let mut p = POINT::default();
        unsafe {
            if GetCursorPos(&mut p).is_ok() && p == self.target {
                let _ = SetCursorPos(self.original.x, self.original.y);
            }
        }
    }
}

fn picker_click(app: &App, h: HWND, right: bool) {
    let mut area = RECT::default();
    unsafe {
        GetWindowRect(h, &mut area).unwrap();
    }
    let point = POINT {
        x: (area.left + area.right) / 2,
        y: (area.top + area.bottom) / 2,
    };
    focus(h);
    assert_eq!(unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) }, h);
    fs::write(app.dir.join("fixture"), (h.0 as usize).to_string()).unwrap();
    chord(h, VK_W);
    let overlay = || unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    wait("picker covering fixture", || {
        owned_by(overlay(), app.child.id())
    });
    let mut cursor = Cursor {
        original: POINT::default(),
        target: point,
    };
    unsafe {
        GetCursorPos(&mut cursor.original).unwrap();
        SetCursorPos(point.x, point.y).unwrap();
    }
    wait("outline on fixture", || app.dir.join("outlined").exists());
    let picker = overlay();
    fs::remove_file(app.dir.join("outlined")).unwrap();
    let flags = if right {
        [MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP]
    } else {
        [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]
    };
    let events = flags.map(|dw_flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: dw_flags,
                ..Default::default()
            },
        },
    });
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p).unwrap();
        assert_eq!(p, point, "pointer moved, refusing click");
        assert!(owned_by(overlay(), app.child.id()));
        assert_eq!(SendInput(&events, size_of::<INPUT>() as i32), 2);
    }
    if right {
        wait("picker right-click cancellation", || {
            !unsafe { IsWindow(Some(picker)) }.as_bool()
        });
        assert!(journal(&app.dir).is_empty());
    } else {
        wait("picker pin", || {
            alpha(h) == Some(204) && style(h) & WS_EX_TOPMOST.0 != 0
        });
    }
}

fn check_flyout(app: &App, h: HWND) {
    focus(h);
    unsafe {
        AllowSetForegroundWindow(app.child.id()).unwrap();
    }
    fs::write(app.dir.join("show-flyout"), b"").unwrap();
    let flyout = fs::read_to_string(app.dir.join("ready"))
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let w = HWND(flyout as *mut _);
    let visible = || {
        !app.dir.join("show-flyout").exists()
            && unsafe { GetForegroundWindow() == w && IsWindowVisible(w).as_bool() }
    };
    wait("flyout focus", visible);
    for _ in 0..12 {
        pump();
    }
    if std::env::var_os("WINDOW_PIN_SHOTS").is_some() {
        fs::write(app.dir.join("capture-flyout"), b"").unwrap();
        wait("capture", || app.dir.join("flyout-done").exists());
        fs::remove_file(app.dir.join("flyout-done")).unwrap();
        let shots = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/picker/shots");
        fs::create_dir_all(&shots).unwrap();
        for name in ["picker.png", "flyout.png"] {
            fs::copy(app.dir.join(name), shots.join(name)).unwrap();
            fs::remove_file(app.dir.join(name)).unwrap();
        }
    }
    assert!(owned_by(w, app.child.id()));
    for attr in [DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_WINDOW_CORNER_PREFERENCE] {
        let mut value = 0i32;
        if unsafe {
            DwmGetWindowAttribute(w, attr, (&raw mut value).cast(), size_of::<i32>() as u32)
        }
        .is_ok()
        {
            println!("flyout DWM attribute {} = {value}", attr.0);
        }
    }
    focus(h);
    wait("flyout hide on blur", || {
        !unsafe { IsWindowVisible(w) }.as_bool()
    });
    unsafe {
        AllowSetForegroundWindow(app.child.id()).unwrap();
    }
    fs::write(app.dir.join("show-flyout"), b"").unwrap();
    wait("flyout refocus", visible);
    for _ in 0..12 {
        pump();
    }
    send_keys(w, &[VK_ESCAPE]);
    wait("flyout hide on Esc", || {
        !unsafe { IsWindowVisible(w) }.as_bool()
    });
    println!("flyout hid on blur and Esc");
}

struct Fixture(HWND);
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

// Both tests start the real single-instance app.
static TRAY: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn test_directory() -> PathBuf {
    const {
        assert!(cfg!(debug_assertions), "smoke runs against the debug build");
    }
    let dir = std::env::temp_dir().join(format!(
        "window-pin-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

#[test]
#[ignore = "requires no running PinGleam instance"]
fn tray_startup_and_restore() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    let dir = test_directory();
    // A hidden fixture simulates a crash with a pinned window. No focus, input,
    // or access to the user's startup settings is required for recovery.
    let fixture = Fixture(unsafe {
        CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            w!("STATIC"),
            w!("PinGleam recovery fixture"),
            WS_POPUP,
            0,
            0,
            32,
            32,
            None,
            None,
            None,
            None,
        )
        .unwrap()
    });
    let h = fixture.0;
    let mut class = [0; 64];
    let n = unsafe { GetClassNameW(h, &mut class) };
    let pinned = style(h);
    let restored = pinned & !(WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT).0;
    assert_ne!(pinned, restored);
    let saved = serde_json::json!([{
        "hwnd": h.0 as usize, "pid": std::process::id(), "exe": std::env::current_exe().unwrap(),
        "className": String::from_utf16_lossy(&class[..n as usize]),
        "originalExStyle": restored, "wasTopmost": false, "originalAlpha": null
    }]);
    fs::write(dir.join("restore.json"), saved.to_string()).unwrap();
    let mut app = App::start(&dir);
    assert_eq!(style(h), restored);
    assert_eq!(fs::read(dir.join("restore.json")).unwrap(), b"[]");
    app.stop();
    println!("tray startup, recovery {pinned:#010x} -> {restored:#010x}, clean exit");
    clean_directory(dir);
}

#[test]
#[ignore = "interactive Windows desktop"]
fn hotkeys_and_recovery() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    let dir = test_directory();
    let fixture;
    let external = std::env::var("TEST_NOTEPAD_HWND").ok();
    let h = if let Some(ref hwnd) = external {
        let h = HWND(hwnd.parse::<usize>().unwrap() as *mut _);
        let mut class = [0; 64];
        let n = unsafe { GetClassNameW(h, &mut class) };
        assert_eq!(String::from_utf16_lossy(&class[..n as usize]), "Notepad");
        h
    } else {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        fixture = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam smoke fixture"),
                // STATIC returns HTTRANSPARENT without SS_NOTIFY.
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                160,
                180,
                560,
                320,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        fixture.0
    };
    let original = style(h);
    let pinned = original | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0;
    let through = pinned | WS_EX_TRANSPARENT.0;
    let mut app = App::start(&dir);
    chord(h, VK_P);
    wait("pin at 80%", || style(h) == pinned && alpha(h) == Some(204));
    assert_eq!(journal(&dir)[0]["originalExStyle"], original);
    println!("hotkey pin {original:#010x} -> {pinned:#010x}, alpha 204");
    chord(h, VK_U);
    wait("unpin", || style(h) == original && journal(&dir).is_empty());
    println!("hotkey unpin restored {original:#010x}");
    if external.is_none() {
        chord(h, VK_W);
        wait("picker focus", || {
            owned_by(unsafe { GetForegroundWindow() }, app.child.id())
        });
        let overlay = unsafe { GetForegroundWindow() };
        assert!(owned_by(overlay, app.child.id()));
        send_keys(overlay, &[VK_ESCAPE]);
        wait("picker Esc cancellation", || {
            !unsafe { IsWindow(Some(overlay)) }.as_bool()
        });
        picker_click(&app, h, true);
        assert_eq!(style(h), original);
        println!("picker Esc and right-click cancelled");
        picker_click(&app, h, false);
        assert_eq!(style(h), pinned);
        assert_eq!(journal(&dir)[0]["hwnd"], h.0 as usize);
        check_flyout(&app, h);
        chord(h, VK_U);
        wait("picker unpin", || {
            style(h) == original && journal(&dir).is_empty()
        });
        println!(
            "picker click pinned fixture, flyout hid on blur, unpin restored {original:#010x}"
        );
        chord(h, VK_P);
        wait("repin", || style(h) == pinned);
        chord(h, VK_DOWN);
        wait("75%", || alpha(h) == Some(191));
        chord(h, VK_UP);
        wait("80%", || alpha(h) == Some(204));
        chord(h, VK_T);
        wait("click-through", || {
            style(h) == through && alpha(h) == Some(204)
        });
        println!("opacity down/up 191/204, click-through {through:#010x}");
        app.child.kill().unwrap();
        app.child.wait().unwrap();
        assert_eq!(style(h), through);
        assert_eq!(journal(&dir).len(), 1);
        app = App::start(&dir);
        assert_eq!(style(h), original);
        assert!(journal(&dir).is_empty());
        println!("killed tray process, relaunch restored {original:#010x}");
        chord(h, VK_P);
        wait("legacy pin", || style(h) == pinned);
        app.child.kill().unwrap();
        app.child.wait().unwrap();
        let legacy = dir.join("legacy");
        fs::create_dir(&legacy).unwrap();
        fs::rename(dir.join("restore.json"), legacy.join("restore.json")).unwrap();
        app = App::start(&dir);
        assert_eq!(style(h), original);
        assert_eq!(fs::read(legacy.join("restore.json")).unwrap(), b"[]");
        fs::remove_file(legacy.join("restore.json")).unwrap();
        fs::remove_dir(legacy).unwrap();
        println!("old identifier journal restored {original:#010x} and drained");
        for key in [Some(VK_BACK), None] {
            chord(h, VK_P);
            wait("pin", || style(h) == pinned);
            chord(h, VK_T);
            wait("click-through", || style(h) == through);
            if let Some(k) = key {
                chord(h, k)
            } else {
                app.stop()
            }
            wait("restore", || {
                style(h) == original && journal(&dir).is_empty()
            });
        }
        println!("unpin-all and normal exit both restored {original:#010x}");
    } else {
        app.stop();
    }
    clean_directory(dir);
}

fn clean_directory(dir: PathBuf) {
    for name in ["ready", "quit", "settings.json", "restore.json"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
