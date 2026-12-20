//! Hidden-desktop smoke tests and opt-in visible-desktop interactive smoke test.
//!
//! Safety guarantees for `cargo test --locked --test smoke -- --ignored`:
//! 1. Refuses to run (prints a clear SKIPPED message) if any existing PinGleam process
//!    (`pingleam.exe` or the debug binary), its single-instance mutex, or any of its 8
//!    default global hotkeys is already active. Never kills or messages an existing instance.
//! 2. Runs the app under test and its fixture windows on a private, never-shown Win32
//!    desktop (`CreateDesktopW` + `STARTUPINFOW.lpDesktop` + `SetThreadDesktop`). Never
//!    calls `SwitchDesktop`, `SendInput`, or `SetCursorPos` during hidden-desktop tests.
//! 3. Keeps assertions that strictly require an active input desktop (because Win32
//!    `GetForegroundWindow()` returns `NULL` and `GetCursorPos()` returns
//!    `ERROR_ACCESS_DENIED` on a non-active desktop) behind an explicit opt-in
//!    (`WINDOW_PIN_VISIBLE_SMOKE=1`) in `visible_desktop_interactive`.

use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString, c_void},
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri_plugin_global_shortcut::Shortcut;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        System::Threading::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{HSTRING, PWSTR, w},
};

type Hdesk = *mut c_void;
type Hwinsta = *mut c_void;

const UOI_NAME: i32 = 2;
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const MAX_PATH_LEN: usize = 260;

// Desktop rights without DESKTOP_SWITCHDESKTOP (0x0100): the hidden desktop handle
// cannot be passed to SwitchDesktop even accidentally.
const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;

const DEFAULT_HOTKEYS: [(&str, VIRTUAL_KEY); 8] = [
    ("Ctrl+Alt+Shift+Backspace", VK_BACK),
    ("Ctrl+Alt+Shift+P", VK_P),
    ("Ctrl+Alt+Shift+U", VK_U),
    ("Ctrl+Alt+Shift+ArrowUp", VK_UP),
    ("Ctrl+Alt+Shift+ArrowDown", VK_DOWN),
    ("Ctrl+Alt+Shift+T", VK_T),
    ("Ctrl+Alt+Shift+W", VK_W),
    ("Ctrl+Alt+Shift+Space", VK_SPACE),
];

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; MAX_PATH_LEN],
}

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
    fn SetThreadDesktop(h_desktop: Hdesk) -> i32;
    fn GetProcessWindowStation() -> Hwinsta;
    fn GetUserObjectInformationW(
        h_obj: *mut c_void,
        n_index: i32,
        pv_info: *mut c_void,
        n_length: u32,
        lpn_length_needed: *mut u32,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> HANDLE;
    fn Process32FirstW(h_snapshot: HANDLE, lppe: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(h_snapshot: HANDLE, lppe: *mut ProcessEntry32W) -> i32;
}

// Serialize all tests that launch the real single-instance app.
static TRAY: Mutex<()> = Mutex::new(());

fn wide_nul(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

fn utf16_nul_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn single_instance_mutex_name() -> String {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    let id = config["identifier"].as_str().unwrap();
    format!("{id}-sim")
}

fn is_pingleam_process(exe_name: &str, full_path: Option<&str>, debug_bin: &Path) -> bool {
    let debug_name = debug_bin
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("pingleam.exe");
    if exe_name.eq_ignore_ascii_case("pingleam.exe") || exe_name.eq_ignore_ascii_case(debug_name) {
        return true;
    }
    if let Some(path) = full_path {
        let p = Path::new(path);
        if p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("pingleam.exe"))
        {
            return true;
        }
        if path.eq_ignore_ascii_case(&debug_bin.to_string_lossy()) {
            return true;
        }
    }
    false
}

fn process_image_path(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 32768];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn find_existing_pingleam(debug_bin: &Path) -> Result<Option<String>, String> {
    let self_pid = std::process::id();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Err(format!(
                "CreateToolhelp32Snapshot failed ({:?})",
                GetLastError()
            ));
        }
        let mut entry = ProcessEntry32W {
            dw_size: size_of::<ProcessEntry32W>() as u32,
            cnt_usage: 0,
            th32_process_id: 0,
            th32_default_heap_id: 0,
            th32_module_id: 0,
            cnt_threads: 0,
            th32_parent_process_id: 0,
            pc_pri_class_base: 0,
            dw_flags: 0,
            sz_exe_file: [0; MAX_PATH_LEN],
        };
        let mut found = None;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                if entry.th32_process_id != self_pid {
                    let name = utf16_nul_to_string(&entry.sz_exe_file);
                    let path = if name.eq_ignore_ascii_case("pingleam.exe")
                        || debug_bin
                            .file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| name.eq_ignore_ascii_case(n))
                    {
                        process_image_path(entry.th32_process_id)
                    } else {
                        None
                    };
                    if is_pingleam_process(&name, path.as_deref(), debug_bin) {
                        let detail = path.unwrap_or(name);
                        found = Some(format!(
                            "existing PinGleam process is running (pid {}, {detail})",
                            entry.th32_process_id
                        ));
                        break;
                    }
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        Ok(found)
    }
}

fn single_instance_mutex_held() -> Option<String> {
    let name = single_instance_mutex_name();
    let wide = HSTRING::from(&name);
    unsafe {
        if let Ok(handle) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &wide) {
            let _ = CloseHandle(handle);
            return Some(format!(
                "PinGleam single-instance mutex '{name}' is already held"
            ));
        }
    }
    None
}

fn find_busy_hotkeys() -> Vec<&'static str> {
    let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
    let mut busy = Vec::new();
    for (index, &(label, vk)) in DEFAULT_HOTKEYS.iter().enumerate() {
        let probe_id = 0x5047 + index as i32;
        unsafe {
            if RegisterHotKey(None, probe_id, mods, vk.0 as u32).is_ok() {
                let _ = UnregisterHotKey(None, probe_id);
            } else {
                busy.push(label);
            }
        }
    }
    busy
}

/// Checks whether running a smoke test could collide with an existing PinGleam instance
/// or another app's registered hotkeys. Returns `Some(reason)` when the test must skip.
/// Never kills, focuses, or sends messages to any running process.
fn safety_guard_skip_reason() -> Option<String> {
    let debug_bin = Path::new(env!("CARGO_BIN_EXE_pingleam"));
    match find_existing_pingleam(debug_bin) {
        Ok(Some(reason)) => {
            return Some(format!("{reason}; refusing to start or disturb it"));
        }
        Err(err) => {
            return Some(format!(
                "could not check running processes ({err}); refusing to start"
            ));
        }
        Ok(None) => (),
    }
    if let Some(reason) = single_instance_mutex_held() {
        return Some(format!("{reason}; refusing to start or disturb it"));
    }
    let busy = find_busy_hotkeys();
    if !busy.is_empty() {
        return Some(format!(
            "global hotkey(s) already registered by another app ({}); refusing to start",
            busy.join(", ")
        ));
    }
    None
}

fn window_station_name() -> String {
    unsafe {
        let winsta = GetProcessWindowStation();
        if winsta.is_null() {
            return "WinSta0".into();
        }
        let mut needed = 0u32;
        let _ = GetUserObjectInformationW(winsta, UOI_NAME, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            return "WinSta0".into();
        }
        let mut buf = vec![0u16; (needed as usize).div_ceil(2)];
        if GetUserObjectInformationW(
            winsta,
            UOI_NAME,
            buf.as_mut_ptr().cast(),
            (buf.len() * 2) as u32,
            &mut needed,
        ) != 0
        {
            let name = utf16_nul_to_string(&buf);
            if !name.is_empty() {
                return name;
            }
        }
        "WinSta0".into()
    }
}

fn format_desktop_path(window_station: &str, desktop_name: &str) -> String {
    format!("{window_station}\\{desktop_name}")
}

/// A private, never-shown Win32 desktop (`CreateDesktopW` without `DESKTOP_SWITCHDESKTOP`).
struct HiddenDesktop {
    handle: Hdesk,
    path: String,
}

// Raw Win32 HDESK handles are valid to transfer to the dedicated worker thread.
unsafe impl Send for HiddenDesktop {}

impl HiddenDesktop {
    fn create(tag: &str) -> Self {
        let name = format!(
            "PinGleamSmoke-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let wide = wide_nul(&name);
        let handle = unsafe {
            CreateDesktopW(
                wide.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                HIDDEN_DESKTOP_ACCESS,
                std::ptr::null(),
            )
        };
        assert!(
            !handle.is_null(),
            "CreateDesktopW({name}) failed: {:?}",
            unsafe { GetLastError() }
        );
        let path = format_desktop_path(&window_station_name(), &name);
        Self { handle, path }
    }

    /// Runs `f` on a fresh OS thread attached to this hidden desktop via `SetThreadDesktop`.
    /// Always joins the thread and closes the desktop handle even if `f` panics.
    fn run<F>(self, f: F)
    where
        F: FnOnce(&str) + Send + 'static,
    {
        let raw_handle = self.handle as usize;
        let path = self.path.clone();
        let result = std::thread::Builder::new()
            .name("pingleam-hidden-desktop".into())
            .spawn(move || {
                // Must happen before any USER32 call on this thread.
                let ok = unsafe { SetThreadDesktop(raw_handle as Hdesk) };
                assert!(ok != 0, "SetThreadDesktop({path}) failed: {:?}", unsafe {
                    GetLastError()
                });
                f(&path);
            })
            .unwrap()
            .join();
        // Close the desktop handle after the worker thread (and its child app + fixtures) exited.
        drop(self);
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }
}

impl Drop for HiddenDesktop {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                let _ = CloseDesktop(self.handle);
            }
            self.handle = std::ptr::null_mut();
        }
    }
}

fn build_env_block<I>(base: I, key: &str, value: &OsStr) -> Vec<u16>
where
    I: IntoIterator<Item = (OsString, OsString)>,
{
    let mut entries: BTreeMap<String, (OsString, OsString)> = BTreeMap::new();
    for (k, v) in base {
        let sort_key = k.to_string_lossy().to_ascii_uppercase();
        entries.insert(sort_key, (k, v));
    }
    entries.insert(
        key.to_ascii_uppercase(),
        (OsString::from(key), value.to_os_string()),
    );
    let mut block = Vec::new();
    for (_, (k, v)) in entries {
        block.extend(k.encode_wide());
        block.push(b'=' as u16);
        block.extend(v.encode_wide());
        block.push(0);
    }
    block.push(0);
    block
}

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

/// Child `pingleam.exe` launched on a specific hidden Win32 desktop via `CreateProcessW`.
struct DesktopApp {
    process: HANDLE,
    pid: u32,
    dir: PathBuf,
}

impl DesktopApp {
    fn start(dir: &Path, desktop_path: &str) -> Self {
        let _ = fs::remove_file(dir.join("ready"));
        let _ = fs::remove_file(dir.join("quit"));
        let exe = Path::new(env!("CARGO_BIN_EXE_pingleam"));
        let app_name = HSTRING::from(exe.as_os_str());
        let mut cmd_line = wide_nul(format!("\"{}\"", exe.display()));
        let mut desktop_wide = wide_nul(desktop_path);
        let env_block =
            build_env_block(std::env::vars_os(), "WINDOW_PIN_TEST_DIR", dir.as_os_str());
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(desktop_wide.as_mut_ptr()),
            ..Default::default()
        };
        let mut info = PROCESS_INFORMATION::default();
        unsafe {
            CreateProcessW(
                &app_name,
                Some(PWSTR(cmd_line.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_UNICODE_ENVIRONMENT,
                Some(env_block.as_ptr().cast()),
                None,
                &startup,
                &mut info,
            )
            .expect("CreateProcessW failed for hidden desktop child");
            let _ = CloseHandle(info.hThread);
        }
        let app = Self {
            process: info.hProcess,
            pid: info.dwProcessId,
            dir: dir.into(),
        };
        wait("app and shortcuts on hidden desktop", || {
            if let Some(code) = app.try_exit_code() {
                panic!("hidden-desktop app exited prematurely with code {code}");
            }
            dir.join("ready").exists()
        });
        app
    }

    fn pid(&self) -> u32 {
        self.pid
    }

    fn try_exit_code(&self) -> Option<u32> {
        unsafe {
            if WaitForSingleObject(self.process, 0) == WAIT_OBJECT_0 {
                let mut code = 0u32;
                GetExitCodeProcess(self.process, &mut code).ok()?;
                Some(code)
            } else {
                None
            }
        }
    }

    fn stop(&mut self) {
        fs::write(self.dir.join("quit"), b"").unwrap();
        wait("clean exit on hidden desktop", || {
            self.try_exit_code().is_some()
        });
        assert_eq!(
            self.try_exit_code(),
            Some(0),
            "app exited with non-zero code"
        );
    }
}

impl Drop for DesktopApp {
    fn drop(&mut self) {
        if self.try_exit_code().is_none() {
            let _ = fs::write(self.dir.join("quit"), b"");
            for _ in 0..150 {
                if self.try_exit_code().is_some() {
                    break;
                }
                pump();
            }
            if self.try_exit_code().is_none() {
                unsafe {
                    let _ = TerminateProcess(self.process, 1);
                    let _ = WaitForSingleObject(self.process, 5_000);
                }
            }
        }
        unsafe {
            let _ = CloseHandle(self.process);
        }
    }
}

fn shortcut_id(accelerator: &str) -> u32 {
    accelerator
        .parse::<Shortcut>()
        .unwrap_or_else(|e| panic!("invalid shortcut {accelerator}: {e}"))
        .id()
}

fn find_window_by_class(pid: u32, expected_class: &str) -> Option<HWND> {
    struct Search<'a> {
        pid: u32,
        class: &'a str,
        found: Option<HWND>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
        let search = unsafe { &mut *(lparam.0 as *mut Search<'_>) };
        let mut owner = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut owner));
        }
        if owner == search.pid {
            let mut buf = [0u16; 128];
            let n = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
            if String::from_utf16_lossy(&buf[..n]) == search.class {
                search.found = Some(hwnd);
                return FALSE;
            }
        }
        TRUE
    }
    let mut search = Search {
        pid,
        class: expected_class,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM((&raw mut search) as isize));
    }
    search.found
}

/// Posts `WM_HOTKEY` directly to the child process's `global_hotkey_app` window on the
/// hidden desktop. Never calls `SendInput` and never touches the active input desktop.
fn post_hidden_hotkey(app_pid: u32, accelerator: &str, vk: VIRTUAL_KEY) {
    let mut target = None;
    wait("global_hotkey_app window on hidden desktop", || {
        target = find_window_by_class(app_pid, "global_hotkey_app");
        target.is_some()
    });
    let hwnd = target.unwrap();
    let id = shortcut_id(accelerator) as usize;
    let mods = (MOD_CONTROL.0 | MOD_ALT.0 | MOD_SHIFT.0) as usize;
    let lparam = (((vk.0 as usize) << 16) | mods) as isize;
    unsafe {
        PostMessageW(Some(hwnd), WM_HOTKEY, WPARAM(id), LPARAM(lparam))
            .expect("PostMessageW(WM_HOTKEY) failed");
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

fn window_class(h: HWND) -> String {
    let mut class = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut class) };
    String::from_utf16_lossy(&class[..n as usize])
}

struct Fixture(HWND);
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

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
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    dir
}

fn clean_directory(dir: PathBuf) {
    for name in ["ready", "quit", "settings.json", "restore.json"] {
        fs::remove_file(dir.join(name)).unwrap();
    }
    for optional in [
        "foreground",
        "off-record",
        "off-record-result",
        "peek-hold",
        "hotkey-result",
    ] {
        let _ = fs::remove_file(dir.join(optional));
    }
    let legacy = dir.join("legacy");
    if legacy.exists() {
        let _ = fs::remove_file(legacy.join("restore.json"));
        let _ = fs::remove_dir(&legacy);
    }
    let logs = dir.join("logs");
    if logs.exists() {
        let _ = fs::remove_dir_all(&logs);
    }
    fs::remove_dir(dir).unwrap();
}

fn saved_entry(h: HWND, original_ex_style: u32) -> serde_json::Value {
    serde_json::json!({
        "hwnd": h.0 as usize,
        "pid": std::process::id(),
        "exe": std::env::current_exe().unwrap(),
        "className": window_class(h),
        "originalExStyle": original_ex_style,
        "wasTopmost": false,
        "originalAlpha": null
    })
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn tray_startup_and_restore() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED tray_startup_and_restore: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("tray").run(move |desktop_path| {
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
        let pinned = style(h);
        let restored = pinned & !(WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT).0;
        assert_ne!(pinned, restored);
        let saved = serde_json::Value::Array(vec![saved_entry(h, restored)]);
        fs::write(dir_for_thread.join("restore.json"), saved.to_string()).unwrap();

        let mut app = DesktopApp::start(&dir_for_thread, desktop_path);
        assert_eq!(style(h), restored);
        assert_eq!(
            fs::read(dir_for_thread.join("restore.json")).unwrap(),
            b"[]"
        );
        app.stop();
        println!(
            "hidden desktop tray startup, recovery {pinned:#010x} -> {restored:#010x}, clean exit"
        );
    });
    clean_directory(dir);
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn hidden_desktop_recovery_and_hotkeys() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED hidden_desktop_recovery_and_hotkeys: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("recovery").run(move |desktop_path| {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let primary = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam hidden-desktop fixture"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                40,
                40,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let legacy_fixture = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam hidden-desktop legacy fixture"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                440,
                40,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let h1 = primary.0;
        let h2 = legacy_fixture.0;

        // Prove no external app's topmost window on the owner's desktop can cover our fixture.
        unsafe {
            let _ = ShowWindow(h1, SW_SHOW);
            let _ = BringWindowToTop(h1);
        }
        let mut area = RECT::default();
        unsafe {
            GetWindowRect(h1, &mut area).unwrap();
        }
        let center = POINT {
            x: (area.left + area.right) / 2,
            y: (area.top + area.bottom) / 2,
        };
        assert_eq!(
            unsafe { GetAncestor(WindowFromPoint(center), GA_ROOT) },
            h1,
            "fixture should be unobstructed on the hidden desktop"
        );

        let orig1 = style(h1);
        let orig2 = style(h2);
        let through1 = orig1 | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;
        let pinned2 = orig2 | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0;
        unsafe {
            SetWindowLongW(h1, GWL_EXSTYLE, through1 as i32);
            SetLayeredWindowAttributes(h1, COLORREF(0), 204, LWA_ALPHA).unwrap();
            SetWindowPos(
                h1,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
            .unwrap();
            SetWindowLongW(h2, GWL_EXSTYLE, pinned2 as i32);
            SetLayeredWindowAttributes(h2, COLORREF(0), 191, LWA_ALPHA).unwrap();
            SetWindowPos(
                h2,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
            .unwrap();
        }
        assert_eq!(style(h1), through1);
        assert_eq!(alpha(h1), Some(204));
        assert_eq!(style(h2), pinned2);
        assert_eq!(alpha(h2), Some(191));

        fs::write(
            dir_for_thread.join("restore.json"),
            serde_json::Value::Array(vec![saved_entry(h1, orig1)]).to_string(),
        )
        .unwrap();
        let legacy_dir = dir_for_thread.join("legacy");
        fs::create_dir(&legacy_dir).unwrap();
        fs::write(
            legacy_dir.join("restore.json"),
            serde_json::Value::Array(vec![saved_entry(h2, orig2)]).to_string(),
        )
        .unwrap();

        let mut app = DesktopApp::start(&dir_for_thread, desktop_path);
        assert_eq!(style(h1), orig1);
        assert_eq!(style(h2), orig2);
        assert_eq!(fs::read(dir_for_thread.join("restore.json")).unwrap(), b"[]");
        assert_eq!(fs::read(legacy_dir.join("restore.json")).unwrap(), b"[]");

        // Exercise WM_HOTKEY dispatch directly on the hidden desktop without SendInput.
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+Backspace", VK_BACK);
        for _ in 0..10 {
            pump();
        }
        assert!(
            app.try_exit_code().is_none(),
            "app stayed healthy after hidden-desktop WM_HOTKEY"
        );
        // Reserve the candidate in our fixture thread to force a real conflict.
        // The original key must still work. Then release, retry and prove both
        // the old WM_HOTKEY dispatch and the old OS registration are gone.
        let rebind = || {
            let result = dir_for_thread.join("hotkey-result");
            let _ = fs::remove_file(&result);
            fs::write(dir_for_thread.join("set-hotkey"), "Ctrl+Alt+Shift+F9").unwrap();
            let mut response = String::new();
            wait("shortcut command", || {
                response = fs::read_to_string(&result).unwrap_or_default();
                !response.is_empty()
            });
            response
        };
        let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
        fs::write(dir_for_thread.join("foreground"), (h1.0 as usize).to_string()).unwrap();
        unsafe { RegisterHotKey(None, 0x5047, mods, VK_F9.0.into()).unwrap() };
        assert_eq!(rebind(), "In use by another app");
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        wait("original shortcut after conflict", || style(h1) & WS_EX_TOPMOST.0 != 0);
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+Backspace", VK_BACK);
        wait("unpin all after conflict", || style(h1) == orig1);
        unsafe { UnregisterHotKey(None, 0x5047).unwrap() };
        assert_eq!(rebind(), "ok");
        let settings: serde_json::Value = serde_json::from_slice(
            &fs::read(dir_for_thread.join("settings.json")).unwrap()).unwrap();
        assert_eq!(settings["hotkeys"]["pin"], "Ctrl+Alt+Shift+F9");
        unsafe {
            RegisterHotKey(None, 0x5047, mods, VK_P.0.into()).unwrap();
            UnregisterHotKey(None, 0x5047).unwrap();
            assert!(RegisterHotKey(None, 0x5047, mods, VK_F9.0.into()).is_err());
        }
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        for _ in 0..30 { pump(); }
        assert_eq!(style(h1), orig1);
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+F9", VK_F9);
        wait("new shortcut after rebind", || style(h1) & WS_EX_TOPMOST.0 != 0);
        app.stop();
        println!(
            "hidden desktop isolation, crash+legacy recovery ({through1:#010x} -> {orig1:#010x}, {pinned2:#010x} -> {orig2:#010x}), WM_HOTKEY, clean exit"
        );
    });
    clean_directory(dir);
}

fn rect_of(h: HWND) -> RECT {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(h, &mut r).unwrap();
    }
    r
}

fn size_of_rect(r: RECT) -> (i32, i32) {
    (r.right - r.left, r.bottom - r.top)
}

fn outside_virtual_desktop(r: RECT) -> bool {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let right = left + GetSystemMetrics(SM_CXVIRTUALSCREEN);
        let bottom = top + GetSystemMetrics(SM_CYVIRTUALSCREEN);
        r.left >= right || r.top >= bottom || r.right <= left || r.bottom <= top
    }
}

fn display_affinity(h: HWND) -> u32 {
    let mut affinity = 0u32;
    unsafe {
        GetWindowDisplayAffinity(h, &mut affinity).unwrap();
    }
    affinity
}

fn off_record_cmd(dir: &Path, hwnd: HWND, op: &str) -> serde_json::Value {
    let result_path = dir.join("off-record-result");
    let _ = fs::remove_file(&result_path);
    fs::write(dir.join("off-record"), format!("{} {op}", hwnd.0 as usize)).unwrap();
    wait(&format!("off-record {op} result"), || result_path.exists());
    let raw = fs::read_to_string(&result_path).unwrap();
    let _ = fs::remove_file(&result_path);
    serde_json::from_str(&raw).unwrap()
}

fn thumbnail_dest(dir: &Path, hwnd: HWND) -> Option<[i32; 4]> {
    let status = off_record_cmd(dir, hwnd, "status");
    let arr = status["thumb"].as_array()?;
    if arr.len() != 4 {
        return None;
    }
    Some([
        arr[0].as_i64()? as i32,
        arr[1].as_i64()? as i32,
        arr[2].as_i64()? as i32,
        arr[3].as_i64()? as i32,
    ])
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn hidden_desktop_off_record_resize_and_minimize() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED hidden_desktop_off_record_resize_and_minimize: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("offrecord").run(move |desktop_path| {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let fixture = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam hidden off-record fixture"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                120,
                110,
                440,
                300,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let src = fixture.0;
        let orig_style = style(src);
        let mut app = DesktopApp::start(&dir_for_thread, desktop_path);

        // Pin the fixture on the hidden desktop using the debug foreground fallback + WM_HOTKEY.
        fs::write(
            dir_for_thread.join("foreground"),
            (src.0 as usize).to_string(),
        )
        .unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        wait("fixture pinned on hidden desktop", || {
            style(src) & WS_EX_TOPMOST.0 != 0 && alpha(src) == Some(204)
        });

        // Turn Off-record ON and verify host exclusion and parked source.
        let started = off_record_cmd(&dir_for_thread, src, "on");
        assert_eq!(started["ok"], true, "off-record on failed: {started}");
        assert_eq!(started["offRecord"], true);
        let host = HWND(started["host"].as_u64().unwrap() as usize as *mut _);
        assert_eq!(window_class(host), "PinGleamOffRecordHost");
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);
        assert!(outside_virtual_desktop(rect_of(src)));

        // Verify edge/corner/interior hit-testing on the host.
        let hr = rect_of(host);
        let pack = |x: i32, y: i32| {
            LPARAM(((y as u16 as usize) << 16 | (x as u16 as usize)) as isize)
        };
        let nchit = |x: i32, y: i32| unsafe {
            SendMessageW(host, WM_NCHITTEST, None, Some(pack(x, y)))
        };
        assert_eq!(nchit(hr.left + 1, hr.top + 1), LRESULT(HTTOPLEFT as isize));
        assert_eq!(nchit(hr.right - 2, hr.bottom - 2), LRESULT(HTBOTTOMRIGHT as isize));
        assert_eq!(
            nchit((hr.left + hr.right) / 2, (hr.top + hr.bottom) / 2),
            LRESULT(HTCLIENT as isize)
        );

        // Resize host -> source size follows 1:1 (stays parked) and thumbnail is 1:1.
        let resized = RECT {
            left: 160,
            top: 140,
            right: 800,
            bottom: 560,
        };
        unsafe {
            SetWindowPos(
                host,
                None,
                resized.left,
                resized.top,
                640,
                420,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .unwrap();
        }
        wait("source follows host resize 1:1", || {
            size_of_rect(rect_of(src)) == (640, 420)
        });
        assert!(outside_virtual_desktop(rect_of(src)));
        assert_eq!(
            thumbnail_dest(&dir_for_thread, src),
            Some([0, 0, 640, 420])
        );

        // Maximize host -> source size follows 1:1 (stays parked) and thumbnail is 1:1.
        unsafe {
            let _ = ShowWindow(host, SW_MAXIMIZE);
        }
        wait("host maximized", || unsafe { IsZoomed(host).as_bool() });
        let max_rect = rect_of(host);
        let (max_w, max_h) = size_of_rect(max_rect);
        assert!(max_w > 640 && max_h > 420);
        wait("source follows maximized host 1:1", || {
            size_of_rect(rect_of(src)) == (max_w, max_h)
        });
        assert!(outside_virtual_desktop(rect_of(src)));
        assert_eq!(
            thumbnail_dest(&dir_for_thread, src),
            Some([0, 0, max_w, max_h])
        );

        // Restore host from maximize back to 640x420.
        unsafe {
            let _ = ShowWindow(host, SW_RESTORE);
        }
        wait("host unmaximized and source back to 640x420", || {
            !unsafe { IsZoomed(host).as_bool() }
                && rect_of(host) == resized
                && size_of_rect(rect_of(src)) == (640, 420)
        });

        // Minimize source -> host hidden, Off-record stays on; restore source -> host shown & excluded.
        unsafe {
            let _ = ShowWindow(src, SW_MINIMIZE);
        }
        wait("host hidden when source minimized", || unsafe {
            IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool()
        });
        assert_eq!(off_record_cmd(&dir_for_thread, src, "status")["offRecord"], true);

        unsafe {
            let _ = ShowWindow(src, SW_RESTORE);
        }
        wait("host shown when source restored", || unsafe {
            !IsIconic(src).as_bool() && IsWindowVisible(host).as_bool()
        });
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);
        assert!(outside_virtual_desktop(rect_of(src)));
        assert_eq!(rect_of(host), resized);
        assert_eq!(
            thumbnail_dest(&dir_for_thread, src),
            Some([0, 0, 640, 420])
        );

        // Minimize mirror via SC_MINIMIZE -> host hidden & source minimized; restore source -> host shown.
        unsafe {
            let _ = SendMessageW(
                host,
                WM_SYSCOMMAND,
                Some(WPARAM(SC_MINIMIZE as usize)),
                None,
            );
        }
        wait("mirror minimize hides host and minimizes source", || unsafe {
            IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool()
        });
        unsafe {
            let _ = ShowWindow(src, SW_RESTORE);
        }
        wait("host returns after mirror minimize", || unsafe {
            !IsIconic(src).as_bool() && IsWindowVisible(host).as_bool()
        });
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);
        assert_eq!(rect_of(host), resized);

        // Turn Off-record OFF -> source restored at exact host rect.
        let stopped = off_record_cmd(&dir_for_thread, src, "off");
        assert_eq!(stopped["ok"], true, "off-record off failed: {stopped}");
        assert_eq!(stopped["offRecord"], false);
        assert_eq!(rect_of(src), resized);

        app.stop();
        assert_eq!(style(src), orig_style);
        println!(
            "hidden desktop Off-record resize (640x420), maximize ({max_w}x{max_h}), minimize/restore, Off-record restore, clean exit"
        );
    });
    clean_directory(dir);
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn hidden_desktop_off_record_input_routing() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED hidden_desktop_off_record_input_routing: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("offinput").run(move |desktop_path| {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let fixture = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("EDIT"),
                w!("seed "),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_VSCROLL | WINDOW_STYLE(0x0004),
                120,
                110,
                480,
                320,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let src = fixture.0;
        let orig_style = style(src);
        let mut app = DesktopApp::start(&dir_for_thread, desktop_path);

        fs::write(
            dir_for_thread.join("foreground"),
            (src.0 as usize).to_string(),
        )
        .unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        wait("editable fixture pinned on hidden desktop", || {
            style(src) & WS_EX_TOPMOST.0 != 0 && alpha(src) == Some(204)
        });

        let started = off_record_cmd(&dir_for_thread, src, "on");
        assert_eq!(started["ok"], true, "off-record on failed: {started}");
        let host = HWND(started["host"].as_u64().unwrap() as usize as *mut _);
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);
        assert_eq!(style(host) & WS_EX_NOACTIVATE.0, 0);
        assert_ne!(style(host) & WS_EX_TOOLWINDOW.0, 0);
        assert!(outside_virtual_desktop(rect_of(src)));

        // Click inside the mirror and type through it into the parked EDIT fixture.
        let hr = rect_of(host);
        let center_client = LPARAM(
            ((((hr.bottom - hr.top) / 2) as u16 as usize) << 16
                | (((hr.right - hr.left) / 2) as u16 as usize)) as isize,
        );
        unsafe {
            PostMessageW(Some(host), WM_LBUTTONDOWN, WPARAM(1), center_client).unwrap();
            PostMessageW(Some(host), WM_LBUTTONUP, WPARAM(0), center_client).unwrap();
        }
        for _ in 0..8 {
            pump();
        }
        for ch in "SMOKE_OK".chars() {
            unsafe {
                PostMessageW(Some(host), WM_CHAR, WPARAM(ch as usize), LPARAM(1)).unwrap();
            }
        }
        wait(
            "typed text arrived in parked EDIT fixture via child app mirror",
            || {
                let mut buf = [0u16; 256];
                let n = unsafe { GetWindowTextW(src, &mut buf) }.max(0) as usize;
                String::from_utf16_lossy(&buf[..n]).contains("SMOKE_OK")
            },
        );
        assert!(outside_virtual_desktop(rect_of(src)));

        let stopped = off_record_cmd(&dir_for_thread, src, "off");
        assert_eq!(stopped["ok"], true, "off-record off failed: {stopped}");
        app.stop();
        assert_eq!(style(src), orig_style);
        println!("hidden desktop child-process Off-record click + type routing verified");
    });
    clean_directory(dir);
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn hidden_desktop_peek_and_crash_recovery() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED hidden_desktop_peek_and_crash_recovery: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("peek").run(move |desktop_path| {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        let f1 = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam hidden peek fixture 1"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                80,
                90,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let f2 = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam hidden peek fixture 2"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                480,
                90,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let h1 = f1.0;
        let h2 = f2.0;
        let orig1 = style(h1);
        let orig2 = style(h2);
        let app = DesktopApp::start(&dir_for_thread, desktop_path);

        // Pin h1 at 80% non-click-through and h2 at 75% click-through + Off-record.
        fs::write(dir_for_thread.join("foreground"), (h1.0 as usize).to_string()).unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        wait("h1 pinned at 80%", || {
            style(h1) & WS_EX_TOPMOST.0 != 0 && alpha(h1) == Some(204)
        });
        fs::write(dir_for_thread.join("foreground"), (h2.0 as usize).to_string()).unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+P", VK_P);
        wait("h2 pinned at 80%", || {
            style(h2) & WS_EX_TOPMOST.0 != 0 && alpha(h2) == Some(204)
        });
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+ArrowDown", VK_DOWN);
        wait("h2 opacity 75%", || alpha(h2) == Some(191));
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+T", VK_T);
        wait("h2 click-through on", || style(h2) & WS_EX_TRANSPARENT.0 != 0);

        let started = off_record_cmd(&dir_for_thread, h2, "on");
        assert_eq!(started["ok"], true, "off-record on failed: {started}");
        let host = HWND(started["host"].as_u64().unwrap() as usize as *mut _);
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);

        // Hold peek via debug hook + WM_HOTKEY and verify both real window and mirror host.
        fs::write(dir_for_thread.join("peek-hold"), b"1").unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+Space", VK_SPACE);
        wait("h1 peeked to ~10% and click-through", || {
            alpha(h1) == Some(26) && style(h1) & WS_EX_TRANSPARENT.0 != 0
        });
        wait("mirror host peeked to ~10% and click-through", || {
            let status = off_record_cmd(&dir_for_thread, h2, "status");
            status["peeking"] == true
                && status["opacity"] == 26
                && style(host) & WS_EX_TRANSPARENT.0 != 0
        });
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);
        // Journal still holds original pre-pin styles, never peek values.
        let j = journal(&dir_for_thread);
        assert_eq!(j.len(), 2);
        assert_eq!(j[0]["originalExStyle"], orig1);
        assert_eq!(j[1]["originalExStyle"], orig2);

        // Release peek-hold -> 50 ms watchdog restores each pin's exact previous state.
        fs::remove_file(dir_for_thread.join("peek-hold")).unwrap();
        wait("h1 restored to 80% non-click-through", || {
            alpha(h1) == Some(204) && style(h1) & WS_EX_TRANSPARENT.0 == 0
        });
        wait("mirror host restored to 75% click-through", || {
            let status = off_record_cmd(&dir_for_thread, h2, "status");
            status["peeking"] == false
                && status["opacity"] == 191
                && style(host) & WS_EX_TRANSPARENT.0 != 0
        });
        assert_eq!(display_affinity(host), WDA_EXCLUDEFROMCAPTURE.0);

        // Crash mid-peek: terminate child while peeking, relaunch, verify original styles restored.
        fs::write(dir_for_thread.join("peek-hold"), b"1").unwrap();
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+Space", VK_SPACE);
        wait("h1 re-peeked before crash", || {
            alpha(h1) == Some(26) && style(h1) & WS_EX_TRANSPARENT.0 != 0
        });
        unsafe {
            let _ = TerminateProcess(app.process, 1);
            let _ = WaitForSingleObject(app.process, 5_000);
        }
        fs::remove_file(dir_for_thread.join("peek-hold")).unwrap();
        drop(app);

        let mut recovered = DesktopApp::start(&dir_for_thread, desktop_path);
        assert_eq!(style(h1), orig1);
        assert_eq!(style(h2), orig2);
        assert!(journal(&dir_for_thread).is_empty());
        recovered.stop();
        println!(
            "hidden desktop Peek (alpha 204->26->204, WS_EX_TRANSPARENT, Off-record mirror, mid-peek crash recovery)"
        );
    });
    clean_directory(dir);
}

#[test]
#[ignore = "runs on hidden Win32 desktop; skips if PinGleam or hotkeys are already active"]
fn hidden_desktop_remember_auto_pin() {
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED hidden_desktop_remember_auto_pin: {reason}");
        return;
    }
    let dir = test_directory();
    let dir_for_thread = dir.clone();
    HiddenDesktop::create("remember").run(move |desktop_path| {
        unsafe {
            let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
        // Pre-populate settings.json with a Remember rule matching this test fixture executable.
        let settings = serde_json::json!({
            "defaultOpacity": 80,
            "minOpacity": 15,
            "maxOpacity": 100,
            "step": 5,
            "hotkeys": {
                "pin": "Ctrl+Alt+Shift+P",
                "unpin": "Ctrl+Alt+Shift+U",
                "increase": "Ctrl+Alt+Shift+ArrowUp",
                "decrease": "Ctrl+Alt+Shift+ArrowDown",
                "toggle": "Ctrl+Alt+Shift+T",
                "unpinAll": "Ctrl+Alt+Shift+Backspace",
                "picker": "Ctrl+Alt+Shift+W"
            },
            "remembered": [{
                "exe": std::env::current_exe().unwrap().to_string_lossy(),
                "opacity": 65,
                "clickThrough": true,
                "offRecord": false
            }]
        });
        fs::write(
            dir_for_thread.join("settings.json"),
            serde_json::to_vec_pretty(&settings).unwrap(),
        )
        .unwrap();

        // Already-open main window before PinGleam starts -> pinned on startup scan.
        let startup_win = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam remembered startup fixture"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                60,
                60,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let startup_orig = style(startup_win.0);
        let expected_startup =
            startup_orig | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;

        let mut app = DesktopApp::start(&dir_for_thread, desktop_path);
        wait("startup remembered window auto-pinned", || {
            style(startup_win.0) == expected_startup && alpha(startup_win.0) == Some(166)
        });

        // Create a new main window and non-main popups AFTER PinGleam is running.
        let later_win = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!("PinGleam remembered later fixture"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                440,
                60,
                360,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let later_orig = style(later_win.0);
        let expected_later = later_orig | WS_EX_TOPMOST.0 | WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0;

        let owned_popup = Fixture(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("PinGleam owned popup"),
                WS_POPUP | WS_VISIBLE,
                480,
                100,
                200,
                120,
                Some(later_win.0),
                None,
                None,
                None,
            )
            .unwrap()
        });
        let splash_popup = Fixture(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                w!("STATIC"),
                w!("PinGleam splash popup"),
                WS_POPUP | WS_VISIBLE,
                500,
                120,
                200,
                120,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let tool_win = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("PinGleam tool window"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                520,
                140,
                220,
                120,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let untitled = Fixture(unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("STATIC"),
                w!(""),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                540,
                160,
                220,
                120,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        });
        let non_main = [
            ("owned_popup", owned_popup.0, style(owned_popup.0)),
            ("splash_popup", splash_popup.0, style(splash_popup.0)),
            ("tool_win", tool_win.0, style(tool_win.0)),
            ("untitled", untitled.0, style(untitled.0)),
        ];

        wait("post-launch remembered window auto-pinned via WinEventHook", || {
            style(later_win.0) == expected_later && alpha(later_win.0) == Some(166)
        });

        // Give debounce extra time and confirm none of the popups/tools/untitled windows were pinned.
        for _ in 0..25 {
            pump();
        }
        for (name, h, orig) in non_main {
            assert_eq!(style(h), orig, "{name} must remain unpinned");
            assert_eq!(alpha(h), None, "{name} must have no layered alpha");
        }
        assert_eq!(journal(&dir_for_thread).len(), 2);

        // Unpin all and re-show later_win -> dedupe must not re-pin it twice.
        post_hidden_hotkey(app.pid(), "Ctrl+Alt+Shift+Backspace", VK_BACK);
        wait("unpin-all restored remembered windows", || {
            style(startup_win.0) == startup_orig
                && style(later_win.0) == later_orig
                && journal(&dir_for_thread).is_empty()
        });
        unsafe {
            let _ = ShowWindow(later_win.0, SW_HIDE);
            let _ = ShowWindow(later_win.0, SW_SHOW);
        }
        for _ in 0..25 {
            pump();
        }
        assert_eq!(
            style(later_win.0),
            later_orig,
            "unpinned window must not be auto-pinned twice"
        );

        app.stop();
        assert_eq!(style(startup_win.0), startup_orig);
        assert_eq!(style(later_win.0), later_orig);
        println!(
            "hidden desktop Remember auto-pin (startup + WinEventHook at 65% click-through, popups skipped, dedupe verified), clean exit"
        );
    });
    clean_directory(dir);
}

// --- Opt-in visible-desktop interactive smoke test (requires WINDOW_PIN_VISIBLE_SMOKE=1) ---

struct VisibleApp {
    child: Child,
    dir: PathBuf,
}

impl VisibleApp {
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

impl Drop for VisibleApp {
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

fn picker_click(app: &VisibleApp, h: HWND, right: bool) {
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

fn check_flyout(app: &VisibleApp, h: HWND) {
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

/// Opt-in interactive smoke test on the visible desktop.
///
/// Covers assertions that cannot run on a non-active hidden Win32 desktop without `src/`
/// hooks because `GetForegroundWindow()` returns `NULL`, `GetCursorPos()`/`SetCursorPos()`
/// fail with `ERROR_ACCESS_DENIED`, and `SendInput` targets only the active input desktop:
/// - Hotkey pin/unpin/opacity/click-through/unpin-all via real `SendInput` chords
/// - Picker overlay hover outline, Escape cancel, right-click cancel, left-click pin
/// - Flyout focus, blur hide, WebView2 `AcceleratorKeyPressed` Escape hide, optional shots
/// - Live pin -> kill -> relaunch crash & legacy journal recovery
/// - Optional `TEST_NOTEPAD_HWND` real-app check
#[test]
#[ignore = "opt-in visible desktop: set WINDOW_PIN_VISIBLE_SMOKE=1 when not working/recording"]
fn visible_desktop_interactive() {
    if std::env::var("WINDOW_PIN_VISIBLE_SMOKE").as_deref() != Ok("1") {
        println!(
            "SKIPPED visible_desktop_interactive: requires active input desktop (GetForegroundWindow returns NULL and GetCursorPos returns ERROR_ACCESS_DENIED on a hidden desktop). Set WINDOW_PIN_VISIBLE_SMOKE=1 when not working or recording to run it."
        );
        return;
    }
    let _guard = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(reason) = safety_guard_skip_reason() {
        println!("SKIPPED visible_desktop_interactive: {reason}");
        return;
    }
    let dir = test_directory();
    let fixture;
    let external = std::env::var("TEST_NOTEPAD_HWND").ok();
    let h = if let Some(ref hwnd) = external {
        let h = HWND(hwnd.parse::<usize>().unwrap() as *mut _);
        assert_eq!(window_class(h), "Notepad");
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
    let mut app = VisibleApp::start(&dir);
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
        app = VisibleApp::start(&dir);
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
        app = VisibleApp::start(&dir);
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

// --- Pure unit tests (run under `cargo test --locked`, never open windows) ---

#[test]
fn process_entry_layout_matches_win32() {
    #[cfg(target_pointer_width = "64")]
    assert_eq!(size_of::<ProcessEntry32W>(), 568);
}

#[test]
fn matches_pingleam_release_and_debug_executables() {
    let debug = Path::new(r"D:\repo\src-tauri\target\debug\pingleam.exe");
    assert!(is_pingleam_process("pingleam.exe", None, debug));
    assert!(is_pingleam_process("PINGLEAM.EXE", None, debug));
    assert!(is_pingleam_process(
        "other.exe",
        Some(r"D:\repo\src-tauri\target\debug\pingleam.exe"),
        debug
    ));
    assert!(!is_pingleam_process(
        "notepad.exe",
        Some(r"C:\Windows\notepad.exe"),
        debug
    ));
    let custom_debug = Path::new(r"D:\repo\target\debug\pingleam-custom.exe");
    assert!(is_pingleam_process(
        "pingleam-custom.exe",
        None,
        custom_debug
    ));
}

#[test]
fn env_block_overrides_test_dir_case_insensitively() {
    let block = build_env_block(
        [
            (OsString::from("Path"), OsString::from(r"C:\Windows")),
            (
                OsString::from("window_pin_test_dir"),
                OsString::from(r"C:\old"),
            ),
        ],
        "WINDOW_PIN_TEST_DIR",
        OsStr::new(r"C:\new-test-dir"),
    );
    assert!(block.ends_with(&[0, 0]));
    let entries: Vec<String> = block[..block.len() - 1]
        .split(|&c| c == 0)
        .filter(|s| !s.is_empty())
        .map(String::from_utf16_lossy)
        .collect();
    assert_eq!(
        entries,
        vec![r"Path=C:\Windows", r"WINDOW_PIN_TEST_DIR=C:\new-test-dir"]
    );
}

#[test]
fn desktop_path_and_default_shortcut_ids_are_valid() {
    assert_eq!(
        format_desktop_path("WinSta0", "PinGleamSmoke-1"),
        r"WinSta0\PinGleamSmoke-1"
    );
    assert_eq!(single_instance_mutex_name(), "dev.windowtools.pingleam-sim");
    let mut ids = Vec::new();
    for &(accel, _) in &DEFAULT_HOTKEYS {
        let id = shortcut_id(accel);
        assert_ne!(id, 0, "shortcut {accel} must produce a non-zero id");
        assert!(!ids.contains(&id), "duplicate shortcut id for {accel}");
        ids.push(id);
    }
    // Hidden desktop access mask must never include DESKTOP_SWITCHDESKTOP (0x0100).
    assert_eq!(HIDDEN_DESKTOP_ACCESS & 0x0100, 0);
}
