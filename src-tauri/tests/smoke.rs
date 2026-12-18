//! Run on an unlocked desktop, with the normal tray instance closed.
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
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
        let child = Command::new(env!("CARGO_BIN_EXE_window-pinner"))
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
    unsafe {
        focus(h);
        let keys = [VK_CONTROL, VK_MENU, VK_SHIFT, key];
        let mut events = Vec::new();
        for (i, k) in keys.iter().chain(keys.iter().rev()).enumerate() {
            let mut flags = if i < 4 {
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
        assert_eq!(SendInput(&events, size_of::<INPUT>() as i32), 8);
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

struct Fixture(HWND);
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

#[test]
#[ignore = "interactive Windows desktop"]
fn hotkeys_and_recovery() {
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
    let fixture;
    let external = std::env::var("TEST_NOTEPAD_HWND").ok();
    let h = if let Some(ref hwnd) = external {
        let h = HWND(hwnd.parse::<usize>().unwrap() as *mut _);
        let mut class = [0; 64];
        let n = unsafe { GetClassNameW(h, &mut class) };
        assert_eq!(String::from_utf16_lossy(&class[..n as usize]), "Notepad");
        h
    } else {
        fixture = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("Window pin smoke"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                100,
                100,
                400,
                220,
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
    for name in ["ready", "quit", "settings.json", "restore.json"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}
