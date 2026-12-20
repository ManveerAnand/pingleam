//! Out-of-context WinEvent watcher, main-window filter, and debounce tracker
//! for remembering and auto-pinning apps when their windows open.
//!
//! Strictly read-only toward other apps: uses only `QueryFullProcessImageNameW`
//! and window styles, class name, title, and bounds. Uses
//! `WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS` so no DLL is ever loaded
//! into other processes.

use crate::{core::Hwnd, win};
use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::c_void,
    sync::mpsc,
    thread::JoinHandle,
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::*,
    Graphics::Dwm::*,
    System::Threading::GetCurrentThreadId,
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

pub const DEFAULT_DEBOUNCE: Duration = Duration::from_millis(180);

type Hdesk = *mut c_void;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetThreadDesktop(dw_thread_id: u32) -> Hdesk;
    fn SetThreadDesktop(h_desktop: Hdesk) -> i32;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowCandidate {
    pub hwnd: Hwnd,
    pub pid: u32,
    pub own_pid: u32,
    pub class_name: String,
    pub title: String,
    pub style: u32,
    pub ex_style: u32,
    pub is_root: bool,
    pub is_shell_or_desktop: bool,
    pub has_owner: bool,
    pub is_visible: bool,
    pub is_minimized: bool,
    pub is_cloaked: bool,
    pub width: i32,
    pub height: i32,
}

fn is_transient_class(class: &str, ex_style: u32) -> bool {
    if class == "#32770" {
        return ex_style & WS_EX_APPWINDOW.0 == 0;
    }
    matches!(
        class,
        "IME"
            | "MSCTFIME UI"
            | "ComboLBox"
            | "Shadow"
            | "SysShadow"
            | "TaskListThumbnailWnd"
            | "ForegroundStaging"
            | "ApplicationManager_DesktopShellWindow"
            | "Xaml_WindowedPopupClass"
            | "PopupHost"
    )
}

/// Pure filter deciding whether a window is a real main top-level application
/// window suitable for auto-pinning.
pub fn is_main_window(c: &WindowCandidate) -> bool {
    if c.hwnd == 0
        || !win::eligible(c.pid, &c.class_name, c.own_pid)
        || is_transient_class(&c.class_name, c.ex_style)
        || c.is_shell_or_desktop
        || !c.is_root
        || !c.is_visible
        || c.is_minimized
        || c.is_cloaked
        || c.has_owner
        || c.title.trim().is_empty()
        || c.width <= 0
        || c.height <= 0
    {
        return false;
    }
    if c.style & WS_CHILD.0 != 0 {
        return false;
    }
    if c.ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) != 0 {
        return false;
    }
    if c.ex_style & WS_EX_DLGMODALFRAME.0 != 0 && c.ex_style & WS_EX_APPWINDOW.0 == 0 {
        return false;
    }
    // Reject borderless popups and splash screens unless marked as an app window or captioned.
    if c.style & WS_POPUP.0 != 0
        && c.ex_style & WS_EX_APPWINDOW.0 == 0
        && c.style & WS_CAPTION.0 == 0
    {
        return false;
    }
    true
}

pub fn probe_window(id: Hwnd) -> Option<WindowCandidate> {
    if id == 0 {
        return None;
    }
    let h = win::handle(id);
    if !unsafe { IsWindow(Some(h)) }.as_bool() {
        return None;
    }
    let (pid, class_name) = win::window_identity(id);
    let title = win::title(id);
    let mut cloaked = 0u32;
    let mut rect = RECT::default();
    let (style, ex_style, is_root, is_shell_or_desktop, has_owner, is_visible, is_minimized) = unsafe {
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        let is_root = GetAncestor(h, GA_ROOT) == h;
        let is_shell_or_desktop = h == GetDesktopWindow() || h == GetShellWindow();
        let has_owner = GetWindow(h, GW_OWNER).is_ok_and(|owner| !owner.0.is_null());
        let is_visible = IsWindowVisible(h).as_bool();
        let is_minimized = IsIconic(h).as_bool();
        let _ = DwmGetWindowAttribute(
            h,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
        let _ = GetWindowRect(h, &mut rect);
        (
            style,
            ex_style,
            is_root,
            is_shell_or_desktop,
            has_owner,
            is_visible,
            is_minimized,
        )
    };
    Some(WindowCandidate {
        hwnd: id,
        pid,
        own_pid: std::process::id(),
        class_name,
        title,
        style,
        ex_style,
        is_root,
        is_shell_or_desktop,
        has_owner,
        is_visible,
        is_minimized,
        is_cloaked: cloaked != 0,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
    })
}

pub fn enumerate_top_level() -> Vec<Hwnd> {
    unsafe extern "system" fn collect(h: HWND, param: LPARAM) -> windows::core::BOOL {
        crate::diagnostics::callback(
            "remember-enumerate",
            || FALSE,
            || {
                let out = unsafe { &mut *(param.0 as *mut Vec<Hwnd>) };
                if unsafe { IsWindowVisible(h).as_bool() } {
                    out.push(h.0 as usize);
                }
                TRUE
            },
        )
    }
    let mut handles = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM((&raw mut handles) as isize));
    }
    handles
}

pub struct Tracker {
    debounce: Duration,
    pending: HashMap<Hwnd, Instant>,
    seen: HashMap<Hwnd, (u32, String)>,
}

impl Tracker {
    pub fn new(debounce: Duration) -> Self {
        Self {
            debounce,
            pending: HashMap::new(),
            seen: HashMap::new(),
        }
    }

    pub fn note_show(&mut self, hwnd: Hwnd, now: Instant) {
        if hwnd != 0 {
            self.pending.entry(hwnd).or_insert(now + self.debounce);
        }
    }

    pub fn next_timeout(&self, now: Instant, max: Duration) -> Duration {
        self.pending
            .values()
            .min()
            .map(|&due| due.saturating_duration_since(now).min(max))
            .unwrap_or(max)
    }

    pub fn take_ready(&mut self, now: Instant) -> Vec<Hwnd> {
        let mut ready: Vec<(Instant, Hwnd)> = self
            .pending
            .iter()
            .filter_map(|(&hwnd, &due)| (due <= now).then_some((due, hwnd)))
            .collect();
        ready.sort_by_key(|&(due, hwnd)| (due, hwnd));
        for &(_, hwnd) in &ready {
            self.pending.remove(&hwnd);
        }
        ready.into_iter().map(|(_, hwnd)| hwnd).collect()
    }

    pub fn is_seen(&self, hwnd: Hwnd, pid: u32, class: &str) -> bool {
        self.seen
            .get(&hwnd)
            .is_some_and(|(p, c)| *p == pid && c == class)
    }

    pub fn mark_seen(&mut self, hwnd: Hwnd, pid: u32, class: String) {
        if hwnd != 0 && pid != 0 {
            self.seen.insert(hwnd, (pid, class));
        }
    }

    pub fn retain_seen(&mut self, mut alive: impl FnMut(Hwnd, u32, &str) -> bool) {
        self.seen
            .retain(|&hwnd, (pid, class)| alive(hwnd, *pid, class));
    }
}

struct HookChannel {
    tx: mpsc::Sender<Hwnd>,
    wake: Option<mpsc::SyncSender<()>>,
}

thread_local! {
    static HOOK_CHANNEL: RefCell<Option<HookChannel>> = const { RefCell::new(None) };
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    crate::diagnostics::callback(
        "remember-win-event",
        || (),
        || {
            if event != EVENT_OBJECT_SHOW
                || id_object != OBJID_WINDOW.0
                || id_child != CHILDID_SELF as i32
                || hwnd.0.is_null()
            {
                return;
            }
            let id = hwnd.0 as usize;
            HOOK_CHANNEL.with(|slot| {
                if let Ok(channel) = slot.try_borrow()
                    && let Some(ch) = channel.as_ref()
                {
                    let _ = ch.tx.send(id);
                    if let Some(wake) = &ch.wake {
                        let _ = wake.try_send(());
                    }
                }
            });
        },
    );
}

pub struct Watcher {
    thread_id: u32,
    handle: Option<JoinHandle<()>>,
}

impl Watcher {
    pub fn start(
        wake: Option<mpsc::SyncSender<()>>,
    ) -> crate::core::Result<(Self, mpsc::Receiver<Hwnd>)> {
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<crate::core::Result<u32>>(1);
        let desktop = unsafe { GetThreadDesktop(GetCurrentThreadId()) } as usize;

        let handle = std::thread::Builder::new()
            .name("pingleam-remember".into())
            .spawn(move || {
                if desktop != 0 {
                    let current = unsafe { GetThreadDesktop(GetCurrentThreadId()) } as usize;
                    if current != desktop {
                        let _ = unsafe { SetThreadDesktop(desktop as Hdesk) };
                    }
                }
                // Force creation of this thread's Win32 message queue before reporting tid.
                let mut msg = MSG::default();
                unsafe {
                    let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
                }
                HOOK_CHANNEL.with(|slot| {
                    *slot.borrow_mut() = Some(HookChannel { tx, wake });
                });
                let hook = unsafe {
                    SetWinEventHook(
                        EVENT_OBJECT_SHOW,
                        EVENT_OBJECT_SHOW,
                        None,
                        Some(win_event_proc),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                    )
                };
                if hook.is_invalid() {
                    HOOK_CHANNEL.with(|slot| {
                        *slot.borrow_mut() = None;
                    });
                    let _ = ready_tx.send(Err("Cannot install window open hook.".into()));
                    return;
                }
                let tid = unsafe { GetCurrentThreadId() };
                let _ = ready_tx.send(Ok(tid));
                unsafe {
                    loop {
                        let status = GetMessageW(&mut msg, None, 0, 0).0;
                        if status <= 0 {
                            crate::diagnostics::record(
                                "remember-message-loop-ended",
                                &format!("status={status}"),
                            );
                            break;
                        }
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                    let _ = UnhookWinEvent(hook);
                }
                HOOK_CHANNEL.with(|slot| {
                    *slot.borrow_mut() = None;
                });
            })
            .map_err(|e| format!("Cannot start remember watcher: {e}"))?;

        let thread_id = ready_rx
            .recv()
            .map_err(|_| "Remember watcher exited early.".to_string())??;
        Ok((
            Self {
                thread_id,
                handle: Some(handle),
            },
            rx,
        ))
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        if self.thread_id != 0 {
            unsafe {
                let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_window() -> WindowCandidate {
        WindowCandidate {
            hwnd: 1001,
            pid: 500,
            own_pid: 100,
            class_name: "Notepad".into(),
            title: "Notes — Notepad".into(),
            style: (WS_OVERLAPPEDWINDOW | WS_VISIBLE).0,
            ex_style: WS_EX_APPWINDOW.0,
            is_root: true,
            is_shell_or_desktop: false,
            has_owner: false,
            is_visible: true,
            is_minimized: false,
            is_cloaked: false,
            width: 800,
            height: 600,
        }
    }

    #[test]
    fn filter_accepts_main_windows_and_rejects_popups_tools_owned_cloaked_and_untitled() {
        assert!(is_main_window(&main_window()));

        // Regular app without explicit WS_EX_APPWINDOW is accepted.
        assert!(is_main_window(&WindowCandidate {
            ex_style: 0,
            ..main_window()
        }));

        // UWP ApplicationFrameWindow is accepted.
        assert!(is_main_window(&WindowCandidate {
            class_name: "ApplicationFrameWindow".into(),
            title: "Calculator".into(),
            ..main_window()
        }));

        // Owned window (dialog / floating palette) rejected.
        assert!(!is_main_window(&WindowCandidate {
            has_owner: true,
            ..main_window()
        }));

        // Tool window rejected.
        assert!(!is_main_window(&WindowCandidate {
            ex_style: WS_EX_TOOLWINDOW.0,
            ..main_window()
        }));

        // Non-activating overlay / splash rejected.
        assert!(!is_main_window(&WindowCandidate {
            ex_style: WS_EX_NOACTIVATE.0,
            ..main_window()
        }));

        // Click-through / transparent overlay rejected.
        assert!(!is_main_window(&WindowCandidate {
            ex_style: WS_EX_TRANSPARENT.0,
            ..main_window()
        }));

        // Borderless popup / splash without WS_CAPTION or WS_EX_APPWINDOW rejected.
        assert!(!is_main_window(&WindowCandidate {
            style: (WS_POPUP | WS_VISIBLE).0,
            ex_style: 0,
            ..main_window()
        }));

        // Standard Win32 dialog class without WS_EX_APPWINDOW rejected.
        assert!(!is_main_window(&WindowCandidate {
            class_name: "#32770".into(),
            ex_style: WS_EX_DLGMODALFRAME.0,
            ..main_window()
        }));

        // Cloaked (e.g. UWP suspended / other virtual desktop) rejected.
        assert!(!is_main_window(&WindowCandidate {
            is_cloaked: true,
            ..main_window()
        }));

        // Empty or whitespace-only title rejected.
        for title in ["", "   ", "\t\n"] {
            assert!(
                !is_main_window(&WindowCandidate {
                    title: title.into(),
                    ..main_window()
                }),
                "title={title:?}"
            );
        }

        // Hidden, minimized, non-root, child, shell, own process, tooltip/menu, zero-size rejected.
        for rejected in [
            WindowCandidate {
                is_visible: false,
                ..main_window()
            },
            WindowCandidate {
                is_minimized: true,
                ..main_window()
            },
            WindowCandidate {
                is_root: false,
                ..main_window()
            },
            WindowCandidate {
                style: (WS_CHILD | WS_VISIBLE).0,
                ..main_window()
            },
            WindowCandidate {
                is_shell_or_desktop: true,
                ..main_window()
            },
            WindowCandidate {
                pid: 100,
                ..main_window()
            },
            WindowCandidate {
                class_name: "tooltips_class32".into(),
                ..main_window()
            },
            WindowCandidate {
                class_name: "#32768".into(),
                ..main_window()
            },
            WindowCandidate {
                width: 0,
                ..main_window()
            },
            WindowCandidate {
                height: 0,
                ..main_window()
            },
        ] {
            assert!(!is_main_window(&rejected), "{rejected:?}");
        }
    }

    #[test]
    fn tracker_debounces_and_deduplicates_by_hwnd_pid_and_class() {
        let mut tracker = Tracker::new(Duration::from_millis(180));
        let t0 = Instant::now();
        tracker.note_show(42, t0);
        // Duplicate show event before debounce expires keeps original deadline.
        tracker.note_show(42, t0 + Duration::from_millis(50));
        assert!(
            tracker
                .take_ready(t0 + Duration::from_millis(179))
                .is_empty()
        );
        assert_eq!(
            tracker.take_ready(t0 + Duration::from_millis(180)),
            vec![42]
        );
        // Consumed once.
        assert!(
            tracker
                .take_ready(t0 + Duration::from_millis(200))
                .is_empty()
        );

        // Deduplication tracks exact (hwnd, pid, class).
        assert!(!tracker.is_seen(42, 500, "Notepad"));
        tracker.mark_seen(42, 500, "Notepad".into());
        assert!(tracker.is_seen(42, 500, "Notepad"));
        // Reused HWND by a new PID or class is treated as a fresh window.
        assert!(!tracker.is_seen(42, 501, "Notepad"));
        assert!(!tracker.is_seen(42, 500, "OtherClass"));

        // Pruning drops closed windows.
        tracker.retain_seen(|hwnd, pid, _| hwnd == 42 && pid == 999);
        assert!(!tracker.is_seen(42, 500, "Notepad"));
    }

    #[test]
    fn hidden_desktop_watcher_pins_remembered_main_window_and_skips_popups() {
        use crate::{
            core::{Board, RememberRule, Settings},
            store::Store,
            win::Desktop,
        };
        use std::{
            ffi::OsStr,
            fs,
            os::windows::ffi::OsStrExt,
            path::PathBuf,
            ptr::{null, null_mut},
        };
        use windows::{
            Win32::System::Threading::{
                CREATE_UNICODE_ENVIRONMENT, CreateProcessW, PROCESS_INFORMATION, STARTUPINFOW,
                TerminateProcess, WaitForSingleObject,
            },
            core::{PWSTR, w},
        };

        const FIXTURE_ENV: &str = "PINGLEAM_REMEMBER_FIXTURE_DIR";
        // Desktop rights without DESKTOP_SWITCHDESKTOP (0x0100).
        const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;

        #[link(name = "user32")]
        unsafe extern "system" {
            fn CreateDesktopW(
                lpsz_desktop: *const u16,
                lpsz_device: *const u16,
                p_devmode: *const c_void,
                dw_flags: u32,
                dw_desired_access: u32,
                lpsa: *const c_void,
            ) -> Hdesk;
            fn CloseDesktop(h_desktop: Hdesk) -> i32;
            fn GetProcessWindowStation() -> *mut c_void;
            fn GetUserObjectInformationW(
                h_obj: *mut c_void,
                n_index: i32,
                pv_info: *mut c_void,
                n_length: u32,
                lpn_length_needed: *mut u32,
            ) -> i32;
        }

        // Subprocess mode: create a real main window + popup/tool/owned/untitled windows
        // on the inherited hidden desktop and wait for stop signal.
        if let Some(dir) = std::env::var_os(FIXTURE_ENV) {
            let dir = PathBuf::from(dir);
            let main_h = unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW,
                    w!("STATIC"),
                    w!("PinGleam Remembered Main"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                    80,
                    80,
                    420,
                    280,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let owned_popup = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    w!("STATIC"),
                    w!("Remembered Owned Popup"),
                    WS_POPUP | WS_VISIBLE,
                    120,
                    120,
                    200,
                    120,
                    Some(main_h),
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let splash_popup = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE::default(),
                    w!("STATIC"),
                    w!("Remembered Splash Popup"),
                    WS_POPUP | WS_VISIBLE,
                    140,
                    140,
                    200,
                    120,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let tool_win = unsafe {
                CreateWindowExW(
                    WS_EX_TOOLWINDOW,
                    w!("STATIC"),
                    w!("Remembered Tool"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    160,
                    160,
                    220,
                    120,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let untitled = unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW,
                    w!("STATIC"),
                    w!(""),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    180,
                    180,
                    220,
                    120,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let payload = serde_json::json!({
                "main": main_h.0 as usize,
                "ownedPopup": owned_popup.0 as usize,
                "splashPopup": splash_popup.0 as usize,
                "toolWin": tool_win.0 as usize,
                "untitled": untitled.0 as usize,
            });
            fs::write(dir.join("hwnds.json"), payload.to_string()).unwrap();
            let start = Instant::now();
            let mut msg = MSG::default();
            while !dir.join("stop").exists() && start.elapsed() < Duration::from_secs(10) {
                unsafe {
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                if fs::remove_file(dir.join("reshow")).is_ok() {
                    unsafe {
                        let _ = ShowWindow(main_h, SW_HIDE);
                        let _ = ShowWindow(main_h, SW_SHOW);
                    }
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            unsafe {
                for h in [untitled, tool_win, splash_popup, owned_popup, main_h] {
                    let _ = DestroyWindow(h);
                }
            }
            return;
        }

        fn wide_nul(s: impl AsRef<OsStr>) -> Vec<u16> {
            s.as_ref().encode_wide().chain(Some(0)).collect()
        }

        fn winsta_name() -> String {
            unsafe {
                let ws = GetProcessWindowStation();
                if ws.is_null() {
                    return "WinSta0".into();
                }
                let mut needed = 0u32;
                let _ = GetUserObjectInformationW(ws, 2, null_mut(), 0, &mut needed);
                if needed == 0 {
                    return "WinSta0".into();
                }
                let mut buf = vec![0u16; (needed as usize).div_ceil(2)];
                if GetUserObjectInformationW(
                    ws,
                    2,
                    buf.as_mut_ptr().cast(),
                    (buf.len() * 2) as u32,
                    &mut needed,
                ) != 0
                {
                    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                    let name = String::from_utf16_lossy(&buf[..end]);
                    if !name.is_empty() {
                        return name;
                    }
                }
                "WinSta0".into()
            }
        }

        let dir = std::env::temp_dir().join(format!(
            "pingleam-remember-hd-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let desk_name = format!("PinGleamRemember-{}", std::process::id());
        let desk_wide = wide_nul(&desk_name);
        let hdesk = unsafe {
            CreateDesktopW(
                desk_wide.as_ptr(),
                null(),
                null(),
                0,
                HIDDEN_DESKTOP_ACCESS,
                null(),
            )
        };
        assert!(!hdesk.is_null(), "CreateDesktopW failed");
        let desktop_path = format!("{}\\{desk_name}", winsta_name());
        let hdesk_usize = hdesk as usize;
        let dir_worker = dir.clone();

        let result = std::thread::spawn(move || {
            assert_ne!(
                unsafe { SetThreadDesktop(hdesk_usize as Hdesk) },
                0,
                "SetThreadDesktop failed"
            );
            let exe = std::env::current_exe().unwrap();
            let rule = RememberRule {
                exe: exe.to_string_lossy().into_owned(),
                opacity: 65,
                click_through: true,
                off_record: false,
                chromium: false,
                aumid: None,
            };
            let mut settings = Settings::default();
            assert!(settings.upsert_rule(rule));

            let store = Store(dir_worker.clone());
            let mut board = Board::new(Desktop, store, settings, Vec::<crate::core::Original>::new());

            // Start the real out-of-context SetWinEventHook watcher on the hidden desktop.
            let (wake_tx, wake_rx) = mpsc::sync_channel(1);
            let (_watcher, watch_rx) = Watcher::start(Some(wake_tx)).unwrap();
            let mut tracker = Tracker::new(Duration::from_millis(100));

            // Spawn fixture child process on the same hidden desktop AFTER watcher + rule exist.
            let mut cmd = wide_nul(format!(
                "\"{}\" --exact remember::tests::hidden_desktop_watcher_pins_remembered_main_window_and_skips_popups --nocapture",
                exe.display()
            ));
            let mut env_block: Vec<u16> = Vec::new();
            for (k, v) in std::env::vars_os() {
                if k.to_string_lossy().eq_ignore_ascii_case(FIXTURE_ENV) {
                    continue;
                }
                env_block.extend(k.encode_wide());
                env_block.push(b'=' as u16);
                env_block.extend(v.encode_wide());
                env_block.push(0);
            }
            env_block.extend(FIXTURE_ENV.encode_utf16());
            env_block.push(b'=' as u16);
            env_block.extend(dir_worker.as_os_str().encode_wide());
            env_block.push(0);
            env_block.push(0);

            let mut desktop_wide = wide_nul(&desktop_path);
            let si = STARTUPINFOW {
                cb: size_of::<STARTUPINFOW>() as u32,
                lpDesktop: PWSTR(desktop_wide.as_mut_ptr()),
                ..Default::default()
            };
            let mut pi = PROCESS_INFORMATION::default();
            unsafe {
                CreateProcessW(
                    None,
                    Some(PWSTR(cmd.as_mut_ptr())),
                    None,
                    None,
                    false,
                    CREATE_UNICODE_ENVIRONMENT,
                    Some(env_block.as_ptr().cast()),
                    None,
                    &si,
                    &mut pi,
                )
                .unwrap();
            }

            let hwnds_path = dir_worker.join("hwnds.json");
            let deadline = Instant::now() + Duration::from_secs(8);
            while !hwnds_path.exists() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(15));
            }
            let hwnds: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&hwnds_path).unwrap()).unwrap();
            let main_id = hwnds["main"].as_u64().unwrap() as Hwnd;
            let non_main = [
                ("ownedPopup", hwnds["ownedPopup"].as_u64().unwrap() as Hwnd),
                ("splashPopup", hwnds["splashPopup"].as_u64().unwrap() as Hwnd),
                ("toolWin", hwnds["toolWin"].as_u64().unwrap() as Hwnd),
                ("untitled", hwnds["untitled"].as_u64().unwrap() as Hwnd),
            ];

            let mut process_events = |duration: Duration, b: &mut Board<Desktop, Store>| {
                let until = Instant::now() + duration;
                while Instant::now() < until {
                    let wait = tracker.next_timeout(Instant::now(), Duration::from_millis(40));
                    let _ = wake_rx.recv_timeout(wait);
                    let now = Instant::now();
                    for h in watch_rx.try_iter() {
                        tracker.note_show(h, now);
                    }
                    for h in tracker.take_ready(now) {
                        if b.pins().iter().any(|p| p.saved.hwnd == h) {
                            continue;
                        }
                        let Some(cand) = probe_window(h) else {
                            continue;
                        };
                        if !is_main_window(&cand)
                            || tracker.is_seen(cand.hwnd, cand.pid, &cand.class_name)
                        {
                            continue;
                        }
                        let Some(path) = win::executable_path(cand.pid) else {
                            continue;
                        };
                        if let Some(matched) = b.settings.rule_for(&path).cloned() {
                            tracker.mark_seen(cand.hwnd, cand.pid, cand.class_name);
                            b.pin_remembered(cand.hwnd, &matched).unwrap();
                        }
                    }
                }
            };

            // Wait for WinEventHook + debounce to auto-pin the main window.
            let wait_pin = Instant::now() + Duration::from_secs(4);
            while board.pins().is_empty() && Instant::now() < wait_pin {
                process_events(Duration::from_millis(120), &mut board);
            }
            // Allow any additional show events from popups to settle.
            process_events(Duration::from_millis(250), &mut board);

            assert_eq!(board.pins().len(), 1, "only the main window should be pinned");
            assert_eq!(board.pins()[0].saved.hwnd, main_id);
            let main_ex = unsafe { GetWindowLongW(win::handle(main_id), GWL_EXSTYLE) as u32 };
            assert_ne!(main_ex & WS_EX_TOPMOST.0, 0);
            assert_ne!(main_ex & WS_EX_LAYERED.0, 0);
            assert_ne!(main_ex & WS_EX_TRANSPARENT.0, 0);
            let mut alpha = 0u8;
            unsafe {
                GetLayeredWindowAttributes(win::handle(main_id), None, Some(&mut alpha), None)
                    .unwrap();
            }
            assert_eq!(alpha, 166, "65% opacity maps to alpha 166");

            for (label, id) in non_main {
                let ex = unsafe { GetWindowLongW(win::handle(id), GWL_EXSTYLE) as u32 };
                assert_eq!(ex & WS_EX_TOPMOST.0, 0, "{label} must not be topmost");
                assert_eq!(ex & WS_EX_LAYERED.0, 0, "{label} must not be layered");
            }

            // Unpin and re-show the same window: dedupe must NOT pin it twice.
            board.unpin(main_id).unwrap();
            assert!(board.pins().is_empty());
            fs::write(dir_worker.join("reshow"), b"").unwrap();
            process_events(Duration::from_millis(300), &mut board);
            assert!(
                board.pins().is_empty(),
                "unpinned window must not be auto-pinned a second time"
            );

            fs::write(dir_worker.join("stop"), b"").unwrap();
            unsafe {
                if WaitForSingleObject(pi.hProcess, 4000) != WAIT_OBJECT_0 {
                    let _ = TerminateProcess(pi.hProcess, 1);
                }
                let _ = CloseHandle(pi.hThread);
                let _ = CloseHandle(pi.hProcess);
            }
        })
        .join();

        unsafe {
            let _ = CloseDesktop(hdesk);
        }
        let _ = fs::remove_dir_all(&dir);
        result.unwrap();
    }
}
