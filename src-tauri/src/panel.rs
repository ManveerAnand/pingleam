//! The page measures the natural height in CSS pixels. Only the host knows
//! which monitor owns the window and how much of its work area is usable.
use crate::win;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
};
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize, Rect, WebviewWindow, Window};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        Graphics::Dwm::*,
        UI::{
            Shell::{
                DefSubclassProc, RemoveWindowSubclass, SHRegGetBoolUSValueW, SetWindowSubclass,
            },
            WindowsAndMessaging::{
                SPI_GETHIGHCONTRAST, SPI_SETHIGHCONTRAST, WM_ENDSESSION, WM_NCDESTROY,
                WM_SETTINGCHANGE, WM_THEMECHANGED,
            },
        },
    },
    core::{PCWSTR, w},
};

const SETTINGS_SUBCLASS_ID: usize = 0x5047_4843;

#[derive(Default)]
pub struct Panels {
    board: AtomicU32,
    flyout: AtomicU32,
    update: AtomicU32,
    board_dark: AtomicBool,
    flyout_dark: AtomicBool,
    update_dark: AtomicBool,
    tray: Mutex<Option<(Rect, PhysicalPosition<f64>)>>,
}

#[cfg(not(feature = "store"))]
pub fn update_height(app: &tauri::AppHandle, fallback: u32) -> u32 {
    let measured = app.state::<Panels>().update.load(Ordering::Relaxed);
    if measured > 0 { measured } else { fallback }
}

fn acrylic_allowed(transparency_enabled: bool, high_contrast: bool) -> bool {
    transparency_enabled && !high_contrast
}

fn should_refresh_material(msg: u32, wparam: usize, area: Option<&str>) -> bool {
    if msg == WM_THEMECHANGED {
        return true;
    }
    if msg != WM_SETTINGCHANGE {
        return false;
    }
    if wparam == SPI_GETHIGHCONTRAST.0 as usize || wparam == SPI_SETHIGHCONTRAST.0 as usize {
        return true;
    }
    wparam == 0
        && match area {
            None => true,
            Some(name) => {
                name.eq_ignore_ascii_case("ImmersiveColorSet")
                    || name.eq_ignore_ascii_case("HighContrast")
                    || name.eq_ignore_ascii_case("WindowMetrics")
            }
        }
}

fn apply_material(window: &Window, dark: bool) -> bool {
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    // Match DWM to the in-app toggle, which can differ from the OS theme.
    // Request Desktop Acrylic directly so we can detect failure (including
    // Windows 10) instead of silently falling back to a legacy blur effect.
    // In High Contrast mode, disable acrylic so the opaque fallback and
    // forced-colors system palette remain legible.
    let dark = i32::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of_val(&dark) as u32,
        );
        let transparency = SHRegGetBoolUSValueW(
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("EnableTransparency"),
            false,
            true,
        )
        .as_bool();
        let enabled = acrylic_allowed(transparency, win::high_contrast());
        let backdrop = if enabled {
            DWMSBT_TRANSIENTWINDOW
        } else {
            DWMSBT_NONE
        };
        let applied = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const backdrop).cast(),
            size_of_val(&backdrop) as u32,
        )
        .is_ok();
        enabled && applied
    }
}

#[tauri::command]
pub fn set_material(window: Window, dark: bool) -> bool {
    let panels = window.state::<Panels>();
    match window.label() {
        "main" => panels.board_dark.store(dark, Ordering::Relaxed),
        "flyout" => panels.flyout_dark.store(dark, Ordering::Relaxed),
        "update" => panels.update_dark.store(dark, Ordering::Relaxed),
        _ => return false,
    }
    apply_material(&window, dark)
}

fn refresh_material(window: &Window) {
    let panels = window.state::<Panels>();
    let dark = match window.label() {
        "main" => panels.board_dark.load(Ordering::Relaxed),
        "flyout" => panels.flyout_dark.load(Ordering::Relaxed),
        "update" => panels.update_dark.load(Ordering::Relaxed),
        _ => return,
    };
    let enabled = apply_material(window, dark);
    let _ = window.emit("material-changed", enabled);
}

pub fn watch_settings(window: &WebviewWindow) -> tauri::Result<()> {
    let hwnd = window.hwnd()?.0 as usize;
    let owned = window.as_ref().window().clone();
    // SetWindowSubclass cannot subclass across threads. Update cards are built
    // on a worker; with_webview dispatches installation onto the owning UI thread.
    window.with_webview(move |_| {
        crate::diagnostics::callback(
            "install-settings-subclass",
            || (),
            || {
                let data = Box::into_raw(Box::new(owned)) as usize;
                let ok = unsafe {
                    SetWindowSubclass(
                        win::handle(hwnd),
                        Some(settings_proc),
                        SETTINGS_SUBCLASS_ID,
                        data,
                    )
                    .as_bool()
                };
                if !ok {
                    unsafe {
                        drop(Box::from_raw(data as *mut Window));
                    }
                    crate::diagnostics::record(
                        "settings-subclass-unavailable",
                        "session/material hooks unavailable",
                    );
                }
            },
        );
    })
}

unsafe extern "system" fn settings_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    crate::diagnostics::callback(
        "settings-proc",
        || LRESULT(0),
        || unsafe { settings_body(hwnd, msg, wparam, lparam, id, data) },
    )
}

unsafe fn settings_body(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(settings_proc), id);
            if data != 0 {
                drop(Box::from_raw(data as *mut Window));
            }
            return DefSubclassProc(hwnd, msg, wparam, lparam);
        }
    }
    if msg == WM_ENDSESSION && data != 0 {
        crate::diagnostics::record(
            "session-end",
            &format!("confirmed={} flags={:#x}", wparam.0 != 0, lparam.0),
        );
        if wparam.0 != 0 {
            let window = unsafe { &*(data as *const Window) }.clone();
            crate::shell::session_end(window.app_handle());
            // Tao calls process::exit from its WM_ENDSESSION handler. Route through
            // our exit handler instead, even when this message arrives reentrantly.
            return LRESULT(0);
        }
    }
    if (msg == WM_SETTINGCHANGE || msg == WM_THEMECHANGED) && data != 0 {
        let area = if msg == WM_SETTINGCHANGE && wparam.0 == 0 && lparam.0 != 0 {
            unsafe { PCWSTR(lparam.0 as *const u16).to_string().ok() }
        } else {
            None
        };
        if should_refresh_material(msg, wparam.0, area.as_deref()) {
            let window = unsafe { &*(data as *const Window) }.clone();
            refresh_material(&window);
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

fn height(content: u32, scale: f64, work: u32) -> u32 {
    let desired = (content as f64 * scale).ceil() as u32;
    desired.min((work as f64 * 0.7).floor() as u32)
}

fn board_height(content: u32, scale: f64, work: u32, top: i32) -> u32 {
    // The top is relative to this work area, including on monitors above
    // the primary. Scroll sooner when dragged low. Keep one row usable.
    let minimum = (260. * scale).ceil() as i32;
    let available = (work as i32 - top).max(minimum) as u32;
    height(content, scale, work).min(available)
}

#[tauri::command]
pub fn fit_panel(window: Window, content: u32) -> tauri::Result<()> {
    let panels = window.state::<Panels>();
    match window.label() {
        "main" => {
            panels.board.store(content, Ordering::Relaxed);
            fit_board(&window)
        }
        "flyout" => {
            panels.flyout.store(content, Ordering::Relaxed);
            let tray = *panels.tray.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((rect, cursor)) = tray
                && window.is_visible()?
            {
                place_flyout(&window, rect, cursor)?;
            }
            Ok(())
        }
        "update" => {
            panels.update.store(content, Ordering::Relaxed);
            #[cfg(not(feature = "store"))]
            if window.is_visible()? {
                crate::shell::updates::card::place(&window)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub fn fit_board(window: &Window) -> tauri::Result<()> {
    let content = window.state::<Panels>().board.load(Ordering::Relaxed);
    if content == 0 || window.is_minimized()? {
        return Ok(());
    }
    if let Some(monitor) = window.current_monitor()? {
        let scale = monitor.scale_factor();
        let area = monitor.work_area();
        let top = window.outer_position()?.y - area.position.y;
        let target = board_height(content, scale, area.size.height, top);
        let current = window.inner_size()?;
        if current.height != target {
            window.set_size(PhysicalSize::new(current.width, target))?;
        }
    }
    Ok(())
}

pub fn place_flyout(
    window: &Window,
    rect: Rect,
    cursor: PhysicalPosition<f64>,
) -> tauri::Result<()> {
    let panels = window.state::<Panels>();
    *panels.tray.lock().unwrap_or_else(|e| e.into_inner()) = Some((rect, cursor));
    place_tray_panel(
        window,
        rect,
        cursor,
        320.,
        panels.flyout.load(Ordering::Relaxed).max(130),
    )
}

pub fn place_tray_panel(
    window: &Window,
    rect: Rect,
    cursor: PhysicalPosition<f64>,
    logical_width: f64,
    content: u32,
) -> tauri::Result<()> {
    if let Some(monitor) = window.monitor_from_point(cursor.x, cursor.y)? {
        let scale = monitor.scale_factor();
        let area = monitor.work_area();
        let width = (logical_width * scale).round() as i32;
        let height = height(content, scale, area.size.height) as i32;
        let pos = rect.position.to_physical::<i32>(scale);
        let size = rect.size.to_physical::<u32>(scale);
        let (center, top, bottom) = if size.width == 0 || size.height == 0 {
            (cursor.x as i32, cursor.y as i32, cursor.y as i32)
        } else {
            (
                pos.x + size.width as i32 / 2,
                pos.y,
                pos.y + size.height as i32,
            )
        };
        let gap = (10. * scale).round() as i32;
        let left = area.position.x + gap;
        let upper = area.position.y + gap;
        let right = area.position.x + area.size.width as i32 - width - gap;
        let lower = area.position.y + area.size.height as i32 - height - gap;
        let above = top - height - gap;
        let y = if above >= upper { above } else { bottom + gap };
        window.set_position(PhysicalPosition::new(
            (center - width / 2).clamp(left, right.max(left)),
            y.clamp(upper, lower.max(upper)),
        ))?;
        window.set_size(PhysicalSize::new(width as u32, height as u32))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_content_at_fractional_dpi() {
        assert_eq!(height(140, 1., 1040), 140);
        assert_eq!(height(260, 1.25, 1040), 325);
        assert_eq!(height(484, 1.5, 1040), 726);
    }

    #[test]
    fn fits_below_board_top_without_recentering() {
        assert_eq!(board_height(382, 1., 800, 500), 300);
        assert_eq!(board_height(382, 1., 800, 600), 260);
        assert_eq!(board_height(140, 1., 800, 600), 140);
        assert_eq!(board_height(2000, 1.5, 900, -20), 630);
    }

    #[test]
    fn caps_long_lists_in_physical_work_area_pixels() {
        assert_eq!(height(1220, 1., 900), 630);
        assert_eq!(height(448, 2., 1040), 728);
        assert_eq!(height(448, 2., 1680), 896);
    }

    #[test]
    fn disables_acrylic_when_high_contrast_is_active() {
        assert!(acrylic_allowed(true, false));
        assert!(!acrylic_allowed(true, true));
        assert!(!acrylic_allowed(false, false));
        assert!(!acrylic_allowed(false, true));
    }

    #[test]
    fn setting_change_filter_matches_high_contrast_and_theme_updates() {
        assert!(should_refresh_material(WM_THEMECHANGED, 0, None));
        assert!(should_refresh_material(
            WM_SETTINGCHANGE,
            SPI_GETHIGHCONTRAST.0 as usize,
            None
        ));
        assert!(should_refresh_material(
            WM_SETTINGCHANGE,
            SPI_SETHIGHCONTRAST.0 as usize,
            None
        ));
        assert!(should_refresh_material(
            WM_SETTINGCHANGE,
            0,
            Some("ImmersiveColorSet")
        ));
        assert!(should_refresh_material(
            WM_SETTINGCHANGE,
            0,
            Some("HighContrast")
        ));
        assert!(should_refresh_material(WM_SETTINGCHANGE, 0, None));
        assert!(!should_refresh_material(
            WM_SETTINGCHANGE,
            0,
            Some("Environment")
        ));
        assert!(!should_refresh_material(WM_NCDESTROY, 0, None));
    }
}
