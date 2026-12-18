use crate::core::{Effect, Hwnd, Original, Result, Windows};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Dwm::*,
        Security::*,
        System::Threading::*,
        UI::{Accessibility::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::{Error, HSTRING, PWSTR},
};

pub struct Desktop;
const ADMIN: &str = "This app runs as administrator or restricts access. PinGleam can't change it.";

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

fn failure(e: Error) -> String {
    if e.code() == E_ACCESSDENIED {
        ADMIN.into()
    } else {
        e.to_string()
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
            if let Some(args) = args {
                let mut key = 0;
                let mut kind = Default::default();
                args.VirtualKey(&mut key)?;
                args.KeyEventKind(&mut kind)?;
                if key == VK_ESCAPE.0 as u32 && kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                    args.SetHandled(true)?;
                    PostMessageW(Some(handle(id)), WM_CLOSE, WPARAM(0), LPARAM(0))?;
                }
            }
            Ok(())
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
    let mut buf = [0; 256];
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut pid));
        let n = GetClassNameW(h, &mut buf);
        (pid, String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn elevated(process: HANDLE) -> Result<bool> {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(process, TOKEN_QUERY, &mut token).map_err(failure)?;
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
        result.map_err(failure)?;
        Ok(level.TokenIsElevated != 0)
    }
}

fn executable(pid: u32) -> Result<String> {
    unsafe {
        let process =
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).map_err(failure)?;
        let mut buf = vec![0; 32768];
        let mut n = buf.len() as u32;
        let query = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut n,
        );
        let admin = elevated(process);
        let _ = CloseHandle(process);
        if admin? && !elevated(GetCurrentProcess())? {
            return Err(ADMIN.into());
        }
        query.map_err(failure)?;
        Ok(String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn style(h: HWND) -> Result<u32> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        let bits = GetWindowLongW(h, GWL_EXSTYLE);
        if bits == 0 && GetLastError() != ERROR_SUCCESS {
            return Err(failure(Error::from_thread()));
        }
        Ok(bits as u32)
    }
}

fn set_style(h: HWND, bits: u32) -> Result<()> {
    unsafe {
        SetLastError(ERROR_SUCCESS);
        if SetWindowLongW(h, GWL_EXSTYLE, bits as i32) == 0 && GetLastError() != ERROR_SUCCESS {
            return Err(failure(Error::from_thread()));
        }
    }
    Ok(())
}

fn topmost(h: HWND, on: bool) -> Result<()> {
    unsafe {
        SetWindowPos(
            h,
            Some(if on { HWND_TOPMOST } else { HWND_NOTOPMOST }),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
        .map_err(failure)
    }
}

fn layer(h: HWND) -> Result<(u32, u8, u32)> {
    let (mut key, mut alpha, mut flags) = Default::default();
    unsafe {
        GetLayeredWindowAttributes(h, Some(&mut key), Some(&mut alpha), Some(&mut flags))
            .map_err(failure)?;
    }
    Ok((key.0, alpha, flags.0))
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

impl Windows for Desktop {
    fn snapshot(&self, id: Hwnd) -> Result<Original> {
        if !targetable(id) {
            return Err("Focus an app window first.".into());
        }
        let h = handle(id);
        let (pid, class_name) = identity(h);
        let exe = executable(pid)?;
        let bits = style(h)?;
        let (color_key, original_alpha, layer_flags) = if bits & WS_EX_LAYERED.0 != 0 {
            let (key, alpha, flags) =
                layer(h).map_err(|_| "Cannot safely restore this layered window.")?;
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
        pid == s.pid && class == s.class_name
    }

    fn apply(&self, s: &Original, effect: Effect) -> Result<()> {
        let h = handle(s.hwnd);
        let mut bits = style(h)? | WS_EX_LAYERED.0;
        if effect.click_through {
            bits |= WS_EX_TRANSPARENT.0
        } else {
            bits &= !WS_EX_TRANSPARENT.0
        }
        set_style(h, bits)?;
        let alpha = ((effect.opacity as u32 * 255 + 50) / 100) as u8;
        unsafe {
            SetLayeredWindowAttributes(
                h,
                COLORREF(s.color_key),
                alpha,
                LWA_ALPHA | LAYERED_WINDOW_ATTRIBUTES_FLAGS(s.layer_flags),
            )
            .map_err(failure)?;
        }
        topmost(h, true)?;
        let mask = WS_EX_LAYERED.0 | WS_EX_TOPMOST.0 | WS_EX_TRANSPARENT.0;
        if (style(h)? & mask) != ((bits | WS_EX_TOPMOST.0) & mask) || layer(h)?.1 != alpha {
            return Err("Window rejected pinning. Check administrator privileges.".into());
        }
        Ok(())
    }

    fn restore(&self, s: &Original) -> Result<()> {
        let h = handle(s.hwnd);
        // Try all three even on partial failure. Keep the journal until readback succeeds.
        let ex = set_style(h, s.original_ex_style);
        let attrs = s.original_alpha.map_or(Ok(()), |alpha| unsafe {
            SetLayeredWindowAttributes(
                h,
                COLORREF(s.color_key),
                alpha,
                LAYERED_WINDOW_ATTRIBUTES_FLAGS(s.layer_flags),
            )
            .map_err(failure)
        });
        let z = topmost(h, s.was_topmost);
        ex.and(attrs).and(z)?;
        if style(h)? != s.original_ex_style {
            return Err("Window style restoration failed.".into());
        }
        if let Some(alpha) = s.original_alpha {
            let (key, actual, flags) = layer(h)?;
            if flags != s.layer_flags
                || (flags & LWA_ALPHA.0 != 0 && alpha != actual)
                || (flags & LWA_COLORKEY.0 != 0 && key != s.color_key)
            {
                return Err("Window transparency restoration failed.".into());
            }
        }
        Ok(())
    }
}
