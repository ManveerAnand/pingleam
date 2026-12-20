use crate::core::{Effect, Hwnd, Original, Result, Windows};
use std::time::Duration;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        Security::*,
        System::Threading::*,
        UI::{Accessibility::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::{Error, HRESULT, HSTRING, PWSTR},
};

pub struct Desktop;
const ADMIN: &str = "This app runs as administrator. PinGleam can't change it.";
const REJECTED: &str = "Windows didn't accept the change. Try again.";
const APPLY_ATTEMPTS: usize = 3;
const APPLY_RETRY_BASE_MS: u64 = 35;

pub fn high_contrast() -> bool {
    let mut info = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            info.cbSize,
            Some((&raw mut info).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && info.dwFlags.contains(HCF_HIGHCONTRASTON)
    }
}

pub fn corners(h: HWND, round: bool) {
    let style = if round {
        DWMWCP_ROUND
    } else {
        DWMWCP_DONOTROUND
    };
    // Windows 10 and older builds ignore this preference.
    unsafe {
        let _ = DwmSetWindowAttribute(
            h,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const style).cast(),
            size_of_val(&style) as u32,
        );
    }
}

fn error_message(
    code: Option<HRESULT>,
    target_elevated: Option<bool>,
    self_elevated: Option<bool>,
) -> String {
    if target_elevated == Some(true) && self_elevated == Some(false) {
        return ADMIN.into();
    }
    let _ = code;
    REJECTED.into()
}

fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis(APPLY_RETRY_BASE_MS * (attempt as u64 + 1))
}

fn retry_with_wait<E>(
    attempts: usize,
    mut attempt: impl FnMut(usize) -> std::result::Result<(), E>,
    mut should_retry: impl FnMut(usize, &E) -> bool,
    mut wait: impl FnMut(usize),
) -> std::result::Result<(), E> {
    let total = attempts.max(1);
    for index in 0..total {
        match attempt(index) {
            Ok(()) => return Ok(()),
            Err(err) if index + 1 < total && should_retry(index, &err) => wait(index),
            Err(err) => return Err(err),
        }
    }
    unreachable!()
}

pub fn raise_topmost_no_activate(h: HWND) -> bool {
    unsafe {
        if !IsWindow(Some(h)).as_bool() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return false;
        }
        SetWindowPos(
            h,
            Some(HWND_TOPMOST),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
        .is_ok()
    }
}
pub fn handle(id: Hwnd) -> HWND {
    HWND(id as *mut _)
}

pub fn foreground() -> Hwnd {
    let real = unsafe { GetForegroundWindow().0 as usize };
    #[cfg(debug_assertions)]
    if real == 0
        && let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR")
        && let Ok(raw) = std::fs::read_to_string(std::path::Path::new(&dir).join("foreground"))
    {
        return fixture_foreground(&raw, |id| unsafe { IsWindow(Some(handle(id))).as_bool() });
    }
    real
}

#[cfg(debug_assertions)]
fn fixture_foreground(raw: &str, exists: impl FnOnce(Hwnd) -> bool) -> Hwnd {
    raw.trim()
        .parse()
        .ok()
        .filter(|&id| id != 0 && exists(id))
        .unwrap_or(0)
}

#[cfg(all(test, debug_assertions))]
#[test]
fn fixture_foreground_requires_a_live_numeric_handle() {
    let exists = |id| id == 42;
    assert_eq!(fixture_foreground(" 42\r\n", exists), 42);
    for raw in ["", "41", "0", "-1", "42,43"] {
        assert_eq!(fixture_foreground(raw, exists), 0);
    }
}

pub fn visible(id: Hwnd) -> bool {
    unsafe { IsWindowVisible(handle(id)).as_bool() }
}

#[cfg(debug_assertions)]
pub fn smoke_peek_hold() -> bool {
    std::env::var_os("WINDOW_PIN_TEST_DIR")
        .is_some_and(|dir| std::path::Path::new(&dir).join("peek-hold").exists())
}

pub fn key_down(vk: i32) -> bool {
    #[cfg(debug_assertions)]
    if smoke_peek_hold() {
        return true;
    }
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

pub fn code_to_vk(code: tauri_plugin_global_shortcut::Code) -> Option<i32> {
    use tauri_plugin_global_shortcut::Code;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let vk = match code {
        Code::KeyA => VK_A,
        Code::KeyB => VK_B,
        Code::KeyC => VK_C,
        Code::KeyD => VK_D,
        Code::KeyE => VK_E,
        Code::KeyF => VK_F,
        Code::KeyG => VK_G,
        Code::KeyH => VK_H,
        Code::KeyI => VK_I,
        Code::KeyJ => VK_J,
        Code::KeyK => VK_K,
        Code::KeyL => VK_L,
        Code::KeyM => VK_M,
        Code::KeyN => VK_N,
        Code::KeyO => VK_O,
        Code::KeyP => VK_P,
        Code::KeyQ => VK_Q,
        Code::KeyR => VK_R,
        Code::KeyS => VK_S,
        Code::KeyT => VK_T,
        Code::KeyU => VK_U,
        Code::KeyV => VK_V,
        Code::KeyW => VK_W,
        Code::KeyX => VK_X,
        Code::KeyY => VK_Y,
        Code::KeyZ => VK_Z,
        Code::Digit0 => VK_0,
        Code::Digit1 => VK_1,
        Code::Digit2 => VK_2,
        Code::Digit3 => VK_3,
        Code::Digit4 => VK_4,
        Code::Digit5 => VK_5,
        Code::Digit6 => VK_6,
        Code::Digit7 => VK_7,
        Code::Digit8 => VK_8,
        Code::Digit9 => VK_9,
        Code::Equal => VK_OEM_PLUS,
        Code::Comma => VK_OEM_COMMA,
        Code::Minus => VK_OEM_MINUS,
        Code::Period => VK_OEM_PERIOD,
        Code::Semicolon => VK_OEM_1,
        Code::Slash => VK_OEM_2,
        Code::Backquote => VK_OEM_3,
        Code::BracketLeft => VK_OEM_4,
        Code::Backslash => VK_OEM_5,
        Code::BracketRight => VK_OEM_6,
        Code::Quote => VK_OEM_7,
        Code::Backspace => VK_BACK,
        Code::Tab => VK_TAB,
        Code::Space => VK_SPACE,
        Code::Enter => VK_RETURN,
        Code::CapsLock => VK_CAPITAL,
        Code::Escape => VK_ESCAPE,
        Code::PageUp => VK_PRIOR,
        Code::PageDown => VK_NEXT,
        Code::End => VK_END,
        Code::Home => VK_HOME,
        Code::ArrowLeft => VK_LEFT,
        Code::ArrowUp => VK_UP,
        Code::ArrowRight => VK_RIGHT,
        Code::ArrowDown => VK_DOWN,
        Code::PrintScreen => VK_SNAPSHOT,
        Code::Insert => VK_INSERT,
        Code::Delete => VK_DELETE,
        Code::F1 => VK_F1,
        Code::F2 => VK_F2,
        Code::F3 => VK_F3,
        Code::F4 => VK_F4,
        Code::F5 => VK_F5,
        Code::F6 => VK_F6,
        Code::F7 => VK_F7,
        Code::F8 => VK_F8,
        Code::F9 => VK_F9,
        Code::F10 => VK_F10,
        Code::F11 => VK_F11,
        Code::F12 => VK_F12,
        Code::F13 => VK_F13,
        Code::F14 => VK_F14,
        Code::F15 => VK_F15,
        Code::F16 => VK_F16,
        Code::F17 => VK_F17,
        Code::F18 => VK_F18,
        Code::F19 => VK_F19,
        Code::F20 => VK_F20,
        Code::F21 => VK_F21,
        Code::F22 => VK_F22,
        Code::F23 => VK_F23,
        Code::F24 => VK_F24,
        Code::NumLock => VK_NUMLOCK,
        Code::Numpad0 => VK_NUMPAD0,
        Code::Numpad1 => VK_NUMPAD1,
        Code::Numpad2 => VK_NUMPAD2,
        Code::Numpad3 => VK_NUMPAD3,
        Code::Numpad4 => VK_NUMPAD4,
        Code::Numpad5 => VK_NUMPAD5,
        Code::Numpad6 => VK_NUMPAD6,
        Code::Numpad7 => VK_NUMPAD7,
        Code::Numpad8 => VK_NUMPAD8,
        Code::Numpad9 => VK_NUMPAD9,
        Code::NumpadAdd => VK_ADD,
        Code::NumpadDecimal => VK_DECIMAL,
        Code::NumpadDivide => VK_DIVIDE,
        Code::NumpadEnter => VK_RETURN,
        Code::NumpadEqual => VK_E,
        Code::NumpadMultiply => VK_MULTIPLY,
        Code::NumpadSubtract => VK_SUBTRACT,
        Code::ScrollLock => VK_SCROLL,
        Code::AudioVolumeDown => VK_VOLUME_DOWN,
        Code::AudioVolumeUp => VK_VOLUME_UP,
        Code::AudioVolumeMute => VK_VOLUME_MUTE,
        Code::MediaPlay => VK_PLAY,
        Code::MediaPause => VK_PAUSE,
        Code::MediaPlayPause => VK_MEDIA_PLAY_PAUSE,
        Code::MediaStop => VK_MEDIA_STOP,
        Code::MediaTrackNext => VK_MEDIA_NEXT_TRACK,
        Code::MediaTrackPrevious => VK_MEDIA_PREV_TRACK,
        Code::Pause => VK_PAUSE,
        _ => return None,
    };
    Some(vk.0 as i32)
}

// WebView2 can consume Escape before the DOM handler after the tray window
// regains focus. Handle it on this controller only, without a global shortcut.
pub fn flyout_escape(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    use webview2_com::{
        AcceleratorKeyPressedEventHandler,
        Microsoft::Web::WebView2::Win32::COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    let id = window.hwnd()?.0 as usize;
    window.with_webview(move |view| unsafe {
        let handler = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            crate::diagnostics::callback(
                "flyout-accelerator",
                || Ok(()),
                || {
                    if let Some(args) = args {
                        let mut key = 0;
                        let mut kind = Default::default();
                        args.VirtualKey(&mut key)?;
                        args.KeyEventKind(&mut kind)?;
                        if key == VK_ESCAPE.0 as u32 && kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                        {
                            args.SetHandled(true)?;
                            PostMessageW(Some(handle(id)), WM_CLOSE, WPARAM(0), LPARAM(0))?;
                        }
                    }
                    Ok(())
                },
            )
        }));
        if let Err(e) = view
            .controller()
            .add_AcceleratorKeyPressed(&handler, &mut 0)
        {
            eprintln!("Flyout keyboard handler: {e}");
        }
    })
}

pub fn title(id: Hwnd) -> String {
    let mut buf = [0; 512];
    let n = unsafe { GetWindowTextW(handle(id), &mut buf) };
    String::from_utf16_lossy(&buf[..n as usize])
}

/// Opens an https link in the default browser. Windows returns a value above 32 on success.
pub fn open_url(url: &str) -> Result<()> {
    let result = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from("open"),
            &HSTRING::from(url),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    if result.0 as usize > 32 {
        Ok(())
    } else {
        Err("Couldn't open the link in your browser.".into())
    }
}

pub fn message(name: &str, detail: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(detail),
            &HSTRING::from(name),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
        );
    }
}

pub fn window_identity(id: Hwnd) -> (u32, String) {
    identity(handle(id))
}

pub fn executable_path(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 32768];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut n,
        )
        .is_ok();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn identity(h: HWND) -> (u32, String) {
    let mut pid = 0;
    let mut buf = [0; 257];
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        let n = GetClassNameW(h, &mut buf);
        (pid, String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn window_identity_matches(
    saved_pid: u32,
    saved_class: &str,
    live_pid: u32,
    live_class: &str,
) -> bool {
    if saved_pid == 0 || live_pid != saved_pid {
        return false;
    }
    live_class.is_empty() || saved_class.is_empty() || live_class == saved_class
}

fn token_elevated(process: HANDLE) -> Option<bool> {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(process, TOKEN_QUERY, &mut token).is_err() {
            return None;
        }
        let mut level = TOKEN_ELEVATION::default();
        let mut len = 0;
        let result = GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut level).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        let _ = CloseHandle(token);
        result.ok().map(|()| level.TokenIsElevated != 0)
    }
}

fn current_process_elevated() -> Option<bool> {
    token_elevated(unsafe { GetCurrentProcess() })
}

fn process_elevated(pid: u32) -> Option<bool> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let result = token_elevated(process);
        let _ = CloseHandle(process);
        result
    }
}

fn executable(pid: u32) -> Result<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
            .map_err(|e| error_message(Some(e.code()), None, current_process_elevated()))?;
        let mut buf = vec![0; 32768];
        let mut n = buf.len() as u32;
        let query = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut n,
        );
        let target_admin = token_elevated(process);
        let _ = CloseHandle(process);
        let self_admin = current_process_elevated();
        if target_admin == Some(true) && self_admin == Some(false) {
            return Err(ADMIN.into());
        }
        query.map_err(|e| error_message(Some(e.code()), target_admin, self_admin))?;
        Ok(String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn style_raw(h: HWND) -> std::result::Result<u32, HRESULT> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        let bits = GetWindowLongW(h, GWL_EXSTYLE);
        if bits == 0 && GetLastError() != ERROR_SUCCESS {
            return Err(Error::from_thread().code());
        }
        Ok(bits as u32)
    }
}

fn set_style_raw(h: HWND, bits: u32) -> std::result::Result<(), HRESULT> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        if SetWindowLongW(h, GWL_EXSTYLE, bits as i32) == 0 && GetLastError() != ERROR_SUCCESS {
            return Err(Error::from_thread().code());
        }
    }
    Ok(())
}

fn topmost_raw(h: HWND, on: bool) -> std::result::Result<(), HRESULT> {
    unsafe {
        SetWindowPos(
            h,
            Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
        )
        .map_err(|e| e.code())
    }
}

fn layer_raw(h: HWND) -> std::result::Result<(u32, u8, u32), HRESULT> {
    let (mut key, mut alpha, mut flags) = Default::default();
    unsafe {
        GetLayeredWindowAttributes(h, Some(&mut key), Some(&mut alpha), Some(&mut flags))
            .map_err(|e| e.code())?;
    }
    Ok((key.0, alpha, flags.0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ApplyFailure {
    Win32(HRESULT),
    VerifyMismatch,
}

fn apply_once(h: HWND, s: &Original, effect: Effect) -> std::result::Result<(), ApplyFailure> {
    let mut bits = style_raw(h).map_err(ApplyFailure::Win32)? | WS_EX_LAYERED.0;
    if effect.click_through {
        bits |= WS_EX_TRANSPARENT.0
    } else {
        bits &= !WS_EX_TRANSPARENT.0
    }
    set_style_raw(h, bits).map_err(ApplyFailure::Win32)?;
    let alpha = ((effect.opacity as u32 * 255 + 50) / 100) as u8;
    unsafe {
        SetLayeredWindowAttributes(
            h,
            COLORREF(s.color_key),
            alpha,
            LWA_ALPHA | LAYERED_WINDOW_ATTRIBUTES_FLAGS(s.layer_flags),
        )
        .map_err(|e| ApplyFailure::Win32(e.code()))?;
    }
    topmost_raw(h, true).map_err(ApplyFailure::Win32)?;
    let mask = WS_EX_LAYERED.0 | WS_EX_TOPMOST.0 | WS_EX_TRANSPARENT.0;
    let actual_style = style_raw(h).map_err(ApplyFailure::Win32)?;
    if (actual_style & mask) != ((bits | WS_EX_TOPMOST.0) & mask) {
        return Err(ApplyFailure::VerifyMismatch);
    }
    let (_, actual_alpha, _) = layer_raw(h).map_err(|_| ApplyFailure::VerifyMismatch)?;
    if actual_alpha != alpha {
        return Err(ApplyFailure::VerifyMismatch);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RestoreFailure {
    Win32(HRESULT),
    Style,
    Transparency,
}

fn restore_once(h: HWND, s: &Original) -> std::result::Result<(), RestoreFailure> {
    // Try all three even on partial failure. Keep the journal until readback succeeds.
    let ex = set_style_raw(h, s.original_ex_style);
    let attrs = s.original_alpha.map_or(Ok(()), |alpha| unsafe {
        SetLayeredWindowAttributes(
            h,
            COLORREF(s.color_key),
            alpha,
            LAYERED_WINDOW_ATTRIBUTES_FLAGS(s.layer_flags),
        )
        .map_err(|e| e.code())
    });
    let z = topmost_raw(h, s.was_topmost);
    ex.and(attrs).and(z).map_err(RestoreFailure::Win32)?;
    if style_raw(h).map_err(RestoreFailure::Win32)? != s.original_ex_style {
        return Err(RestoreFailure::Style);
    }
    if let Some(alpha) = s.original_alpha {
        let (key, actual, flags) = layer_raw(h).map_err(RestoreFailure::Win32)?;
        if flags != s.layer_flags
            || (flags & LWA_ALPHA.0 != 0 && alpha != actual)
            || (flags & LWA_COLORKEY.0 != 0 && key != s.color_key)
        {
            return Err(RestoreFailure::Transparency);
        }
    }
    Ok(())
}

pub(crate) fn eligible(pid: u32, class: &str, own_pid: u32) -> bool {
    pid != 0
        && pid != own_pid
        && !matches!(
            class,
            "" | "Progman"
                | "WorkerW"
                | "Shell_TrayWnd"
                | "Shell_SecondaryTrayWnd"
                | "NotifyIconOverflowWindow"
                | "TopLevelWindowForOverflowXamlIsland"
                | "#32768"
                | "tooltips_class32"
                | "Windows.UI.Core.CoreWindow"
        )
}

pub fn targetable(id: Hwnd) -> bool {
    let h = handle(id);
    let (pid, class_name) = identity(h);
    eligible(pid, &class_name, std::process::id())
        && unsafe {
            h != GetDesktopWindow()
                && h != GetShellWindow()
                && GetAncestor(h, GA_ROOT) == h
                && IsWindowVisible(h).as_bool()
                && !IsIconic(h).as_bool()
        }
}

impl Windows for Desktop {
    fn snapshot(&self, id: Hwnd) -> Result<Original> {
        if !targetable(id) {
            return Err("Focus an app window first.".into());
        }
        let h = handle(id);
        let (pid, class_name) = identity(h);
        let exe = executable(pid)?;
        let bits = style_raw(h).map_err(|code| {
            error_message(
                Some(code),
                process_elevated(pid),
                current_process_elevated(),
            )
        })?;
        let (color_key, original_alpha, layer_flags) = if bits & WS_EX_LAYERED.0 != 0 {
            let (key, alpha, flags) =
                layer_raw(h).map_err(|_| "Cannot safely restore this layered window.")?;
            (key, Some(alpha), flags)
        } else {
            (0, None, 0)
        };
        Ok(Original {
            hwnd: id,
            pid,
            exe,
            class_name,
            original_ex_style: bits,
            was_topmost: bits & WS_EX_TOPMOST.0 != 0,
            original_alpha,
            color_key,
            layer_flags,
        })
    }

    fn matches(&self, s: &Original) -> bool {
        let h = handle(s.hwnd);
        if s.pid == 0 || s.pid == std::process::id() || !unsafe { IsWindow(Some(h)) }.as_bool() {
            return false;
        }
        let (pid, class) = identity(h);
        window_identity_matches(s.pid, &s.class_name, pid, &class)
    }

    fn still_exists(&self, s: &Original) -> bool {
        let h = handle(s.hwnd);
        if s.pid == 0 || s.pid == std::process::id() || !unsafe { IsWindow(Some(h)) }.as_bool() {
            return false;
        }
        let (pid, _) = identity(h);
        pid == s.pid
    }

    fn is_hidden(&self, s: &Original) -> bool {
        let h = handle(s.hwnd);
        if s.pid == 0 || s.pid == std::process::id() || !unsafe { IsWindow(Some(h)) }.as_bool() {
            return false;
        }
        let (pid, _) = identity(h);
        pid == s.pid && unsafe { !IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool() }
    }

    fn apply(&self, s: &Original, effect: Effect) -> Result<()> {
        let h = handle(s.hwnd);
        retry_with_wait(
            APPLY_ATTEMPTS,
            |_| apply_once(h, s, effect),
            |_, _| unsafe { IsWindow(Some(h)) }.as_bool(),
            |attempt| std::thread::sleep(retry_delay(attempt)),
        )
        .map_err(|err| {
            let code = match err {
                ApplyFailure::Win32(code) => Some(code),
                ApplyFailure::VerifyMismatch => None,
            };
            error_message(code, process_elevated(s.pid), current_process_elevated())
        })
    }

    fn restore(&self, s: &Original) -> Result<()> {
        let h = handle(s.hwnd);
        retry_with_wait(
            APPLY_ATTEMPTS,
            |_| restore_once(h, s),
            |_, _| unsafe { IsWindow(Some(h)) }.as_bool(),
            |attempt| std::thread::sleep(retry_delay(attempt)),
        )
        .map_err(|err| match err {
            RestoreFailure::Style => "Window style restoration failed.".into(),
            RestoreFailure::Transparency => "Window transparency restoration failed.".into(),
            RestoreFailure::Win32(code) => error_message(
                Some(code),
                process_elevated(s.pid),
                current_process_elevated(),
            ),
        })
    }
}

#[cfg(test)]
#[test]
fn filters_shell_and_own_windows_but_accepts_uwp_frame() {
    for class in [
        "",
        "Progman",
        "WorkerW",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
        "#32768",
        "NotifyIconOverflowWindow",
        "Windows.UI.Core.CoreWindow",
    ] {
        assert!(!eligible(1, class, 2), "{class}");
    }
    assert!(!eligible(0, "App", 2));
    assert!(!eligible(2, "App", 2));
    assert!(eligible(1, "ApplicationFrameWindow", 2));
    assert!(eligible(1, "Notepad", 2));
}

#[cfg(test)]
#[test]
fn code_to_vk_maps_space_and_common_keys() {
    use tauri_plugin_global_shortcut::Code;
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_BACK, VK_F12, VK_P, VK_SPACE, VK_UP};
    assert_eq!(code_to_vk(Code::Space), Some(VK_SPACE.0 as i32));
    assert_eq!(code_to_vk(Code::KeyP), Some(VK_P.0 as i32));
    assert_eq!(code_to_vk(Code::ArrowUp), Some(VK_UP.0 as i32));
    assert_eq!(code_to_vk(Code::Backspace), Some(VK_BACK.0 as i32));
    assert_eq!(code_to_vk(Code::F12), Some(VK_F12.0 as i32));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Board, Journal, Settings};
    use std::{
        cell::RefCell,
        ffi::c_void,
        rc::Rc,
        sync::atomic::{AtomicI32, AtomicUsize, Ordering},
    };
    use windows::core::w;

    #[test]
    fn error_message_only_mentions_administrator_when_target_is_elevated_and_self_is_not() {
        // Confirmed elevated target while PinGleam is standard user -> admin message.
        for code in [Some(E_ACCESSDENIED), Some(E_FAIL), None] {
            let msg = error_message(code, Some(true), Some(false));
            assert_eq!(msg, ADMIN);
            assert!(msg.contains("administrator"));
        }

        // Non-elevated target, unknown elevation, or both elevated -> honest retry message,
        // NEVER blaming administrator privileges even on E_ACCESSDENIED or verify mismatch.
        for (code, target, self_el) in [
            (Some(E_ACCESSDENIED), Some(false), Some(false)),
            (Some(E_ACCESSDENIED), None, Some(false)),
            (Some(E_ACCESSDENIED), Some(true), Some(true)),
            (Some(E_ACCESSDENIED), Some(false), None),
            (None, Some(false), Some(false)),
            (None, None, Some(false)),
            (None, Some(true), Some(true)),
            (Some(E_FAIL), Some(false), Some(false)),
        ] {
            let msg = error_message(code, target, self_el);
            assert_eq!(msg, REJECTED);
            assert!(!msg.to_ascii_lowercase().contains("administrator"));
        }
    }

    #[test]
    fn retry_with_wait_retries_transient_failures_and_stops_when_window_gone() {
        let mut calls = 0;
        let mut waits = Vec::new();
        let res: std::result::Result<(), &'static str> = retry_with_wait(
            3,
            |_| {
                calls += 1;
                Ok(())
            },
            |_, _| true,
            |attempt| waits.push(attempt),
        );
        assert_eq!(res, Ok(()));
        assert_eq!(calls, 1);
        assert!(waits.is_empty());

        // Succeeds on third attempt after two transient mismatches.
        let mut calls = 0;
        let mut waits = Vec::new();
        let res = retry_with_wait(
            3,
            |i| {
                calls += 1;
                if i < 2 { Err("lag") } else { Ok(()) }
            },
            |_, _| true,
            |attempt| waits.push(retry_delay(attempt)),
        );
        assert_eq!(res, Ok(()));
        assert_eq!(calls, 3);
        assert_eq!(
            waits,
            vec![Duration::from_millis(35), Duration::from_millis(70)]
        );

        // Exhausts all 3 attempts and returns final error.
        let mut calls = 0;
        let mut waits = 0;
        let res = retry_with_wait(
            3,
            |i| {
                calls += 1;
                Err(i)
            },
            |_, _| true,
            |_| waits += 1,
        );
        assert_eq!(res, Err(2));
        assert_eq!(calls, 3);
        assert_eq!(waits, 2);

        // Stops immediately without sleeping when should_retry returns false (e.g. window closed).
        let mut calls = 0;
        let mut waits = 0;
        let res = retry_with_wait(
            3,
            |_| {
                calls += 1;
                Err("gone")
            },
            |_, _| false,
            |_| waits += 1,
        );
        assert_eq!(res, Err("gone"));
        assert_eq!(calls, 1);
        assert_eq!(waits, 0);
    }

    #[test]
    fn window_identity_matches_allows_transient_empty_class_but_blocks_reused_hwnd() {
        assert!(window_identity_matches(
            100,
            "Chrome_WidgetWin_1",
            100,
            "Chrome_WidgetWin_1"
        ));
        assert!(window_identity_matches(100, "Chrome_WidgetWin_1", 100, ""));
        assert!(window_identity_matches(100, "", 100, "Chrome_WidgetWin_1"));
        assert!(!window_identity_matches(
            100,
            "Chrome_WidgetWin_1",
            200,
            "Chrome_WidgetWin_1"
        ));
        assert!(!window_identity_matches(
            100,
            "Chrome_WidgetWin_1",
            100,
            "OtherClass"
        ));
        assert!(!window_identity_matches(0, "Notepad", 0, "Notepad"));
    }

    fn run_on_hidden_desktop(tag: &str, f: impl FnOnce() + Send + 'static) {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn CreateDesktopW(
                lpsz_desktop: *const u16,
                lpsz_device: *const u16,
                p_devmode: *const c_void,
                dw_flags: u32,
                dw_desired_access: u32,
                lpsa: *const c_void,
            ) -> *mut c_void;
            fn CloseDesktop(h_desktop: *mut c_void) -> i32;
            fn SetThreadDesktop(h_desktop: *mut c_void) -> i32;
        }
        // Desktop rights without DESKTOP_SWITCHDESKTOP (0x0100): never visible on the user's screen.
        const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;
        let name = format!(
            "PinGleamWinTest-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let hdesk = unsafe {
            CreateDesktopW(
                wide.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                HIDDEN_DESKTOP_ACCESS,
                std::ptr::null(),
            )
        };
        assert!(!hdesk.is_null(), "CreateDesktopW failed: {:?}", unsafe {
            GetLastError()
        });
        let raw_desk = hdesk as usize;
        let result = std::thread::Builder::new()
            .name(format!("win-hidden-{tag}"))
            .spawn(move || {
                let ok = unsafe { SetThreadDesktop(raw_desk as *mut c_void) };
                assert!(ok != 0, "SetThreadDesktop failed: {:?}", unsafe {
                    GetLastError()
                });
                f();
            })
            .unwrap()
            .join();
        unsafe {
            let _ = CloseDesktop(hdesk);
        }
        if let Err(payload) = result {
            std::panic::resume_unwind(payload);
        }
    }

    #[test]
    fn hidden_desktop_apply_retries_transient_rejection_and_rolls_back_persistent_failure() {
        static REJECT_REMAINING: AtomicI32 = AtomicI32::new(0);
        static TOPMOST_CALLS: AtomicUsize = AtomicUsize::new(0);

        unsafe extern "system" fn flaky_proc(
            hwnd: HWND,
            msg: u32,
            wparam: WPARAM,
            lparam: LPARAM,
        ) -> LRESULT {
            if msg == WM_WINDOWPOSCHANGING && lparam.0 != 0 {
                let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
                if !pos.flags.contains(SWP_NOZORDER)
                    && pos.flags.contains(SWP_NOMOVE)
                    && pos.flags.contains(SWP_NOSIZE)
                {
                    TOPMOST_CALLS.fetch_add(1, Ordering::SeqCst);
                    if REJECT_REMAINING.fetch_sub(1, Ordering::SeqCst) > 0 {
                        // Simulate a freshly activated XAML/packaged window briefly rejecting topmost.
                        pos.flags |= SWP_NOZORDER;
                    }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }

        struct SameProcessDesktop(HWND);
        impl Windows for SameProcessDesktop {
            fn snapshot(&self, id: Hwnd) -> Result<Original> {
                assert_eq!(handle(id), self.0);
                let original_ex_style = style_raw(self.0).unwrap();
                Ok(Original {
                    hwnd: id,
                    pid: std::process::id(),
                    exe: "notepad.exe".into(),
                    class_name: "PinGleamFlakyFixture".into(),
                    original_ex_style,
                    was_topmost: original_ex_style & WS_EX_TOPMOST.0 != 0,
                    original_alpha: None,
                    color_key: 0,
                    layer_flags: 0,
                })
            }
            fn matches(&self, s: &Original) -> bool {
                handle(s.hwnd) == self.0 && unsafe { IsWindow(Some(self.0)) }.as_bool()
            }
            fn apply(&self, s: &Original, effect: Effect) -> Result<()> {
                Desktop.apply(s, effect)
            }
            fn restore(&self, s: &Original) -> Result<()> {
                Desktop.restore(s)
            }
        }

        #[derive(Clone, Default)]
        struct MemJournal(Rc<RefCell<Vec<Original>>>);
        impl Journal for MemJournal {
            fn save(&self, entries: &[&Original]) -> Result<()> {
                *self.0.borrow_mut() = entries.iter().map(|e| (*e).clone()).collect();
                Ok(())
            }
        }

        run_on_hidden_desktop("retry", || {
            let class_name = w!("PinGleamFlakyFixture");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(flaky_proc),
                lpszClassName: class_name,
                ..Default::default()
            };
            unsafe {
                let _ = RegisterClassW(&wc);
            }
            let hwnd = unsafe {
                CreateWindowExW(
                    WS_EX_WINDOWEDGE | WS_EX_ACCEPTFILES,
                    class_name,
                    w!("Flaky Notepad Fixture"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    40,
                    40,
                    320,
                    240,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let id = hwnd.0 as usize;
            let original_style = style_raw(hwnd).unwrap();
            let journal = MemJournal::default();
            let mut board = Board::new(
                SameProcessDesktop(hwnd),
                journal.clone(),
                Settings::default(),
                Vec::<Original>::new(),
            );

            // 1. Transient rejection on first attempt (like Win11 Notepad activating):
            //    retry succeeds cleanly on attempt 2 without surfacing an error.
            TOPMOST_CALLS.store(0, Ordering::SeqCst);
            REJECT_REMAINING.store(1, Ordering::SeqCst);
            board.pin(id).unwrap();
            assert_eq!(TOPMOST_CALLS.load(Ordering::SeqCst), 2);
            let pinned_style = style_raw(hwnd).unwrap();
            assert_ne!(pinned_style & WS_EX_LAYERED.0, 0);
            assert_ne!(pinned_style & WS_EX_TOPMOST.0, 0);
            assert_eq!(layer_raw(hwnd).unwrap().1, 204);
            board.unpin(id).unwrap();
            assert_eq!(style_raw(hwnd).unwrap(), original_style);
            assert!(journal.0.borrow().is_empty());

            // 2. Persistent rejection on a non-elevated window: fails with honest REJECTED
            //    message (never "administrator"), restores original style, and clears journal.
            TOPMOST_CALLS.store(0, Ordering::SeqCst);
            REJECT_REMAINING.store(10, Ordering::SeqCst);
            let err = board.pin(id).unwrap_err();
            assert_eq!(err, REJECTED);
            assert!(!err.to_ascii_lowercase().contains("administrator"));
            // 3 apply attempts + 1 rollback restore topmost(false) call.
            assert_eq!(TOPMOST_CALLS.load(Ordering::SeqCst), APPLY_ATTEMPTS + 1);
            assert_eq!(style_raw(hwnd).unwrap(), original_style);
            assert!(board.pins().is_empty());
            assert!(journal.0.borrow().is_empty());

            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        });
    }

    #[test]
    fn hidden_desktop_raise_topmost_keeps_board_above_pinned_window_without_stealing_focus() {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetActiveWindow, SetActiveWindow};

        fn is_above(upper: HWND, lower: HWND) -> bool {
            let mut cur = upper;
            while let Ok(next) = unsafe { GetWindow(cur, GW_HWNDNEXT) } {
                if next.0.is_null() {
                    break;
                }
                if next == lower {
                    return true;
                }
                cur = next;
            }
            false
        }

        run_on_hidden_desktop("zorder", || {
            let board = unsafe {
                CreateWindowExW(
                    WS_EX_TOPMOST,
                    w!("STATIC"),
                    w!("PinGleam board fixture"),
                    WS_POPUP | WS_VISIBLE,
                    20,
                    20,
                    380,
                    260,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            let target = unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW,
                    w!("STATIC"),
                    w!("Pinned target fixture"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    60,
                    60,
                    480,
                    320,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            };
            unsafe {
                let _ = SetActiveWindow(target);
            }
            assert!(is_above(board, target));

            let saved = Original {
                hwnd: target.0 as usize,
                pid: std::process::id(),
                exe: "orca.exe".into(),
                class_name: "STATIC".into(),
                original_ex_style: style_raw(target).unwrap(),
                was_topmost: false,
                original_alpha: None,
                color_key: 0,
                layer_flags: 0,
            };
            // Pinning target calls SetWindowPos(HWND_TOPMOST), putting target ABOVE board.
            Desktop
                .apply(
                    &saved,
                    Effect {
                        opacity: 88,
                        click_through: false,
                    },
                )
                .unwrap();
            assert!(
                is_above(target, board),
                "expected newly pinned topmost target to cover board before re-asserting"
            );

            // Re-asserting board topmost puts board back above target without stealing focus.
            assert!(raise_topmost_no_activate(board));
            assert!(
                is_above(board, target),
                "expected board to stay above pinned target after raise_topmost_no_activate"
            );
            assert_ne!(style_raw(target).unwrap() & WS_EX_TOPMOST.0, 0);
            assert_eq!(unsafe { GetActiveWindow() }, target);

            // Hidden or minimized panels are ignored.
            unsafe {
                let _ = ShowWindow(board, SW_HIDE);
            }
            assert!(!raise_topmost_no_activate(board));

            Desktop.restore(&saved).unwrap();
            unsafe {
                let _ = DestroyWindow(target);
                let _ = DestroyWindow(board);
            }
        });
    }
}
