//! The page measures the natural height in CSS pixels. Only the host knows
//! which monitor owns the window and how much of its work area is usable.
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};
use tauri::{Manager, PhysicalPosition, PhysicalSize, Rect, Window};
use windows::{
    Win32::{Graphics::Dwm::*, UI::Shell::SHRegGetBoolUSValueW},
    core::w,
};

#[derive(Default)]
pub struct Panels {
    board: AtomicU32,
    flyout: AtomicU32,
    tray: Mutex<Option<(Rect, PhysicalPosition<f64>)>>,
}

#[tauri::command]
pub fn set_material(window: Window, dark: bool) -> bool {
    if !matches!(window.label(), "main" | "flyout") {
        return false;
    }
    let Ok(hwnd) = window.hwnd() else {
        return false;
    };
    // Match DWM to the in-app toggle, which can differ from the OS theme.
    // Request Desktop Acrylic directly so we can detect failure (including
    // Windows 10) instead of silently falling back to a legacy blur effect.
    let dark = i32::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of_val(&dark) as u32,
        );
        let enabled = SHRegGetBoolUSValueW(
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("EnableTransparency"),
            false,
            true,
        )
        .as_bool();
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
            let tray = *panels.tray.lock().unwrap();
            if let Some((rect, cursor)) = tray
                && window.is_visible()?
            {
                place_flyout(&window, rect, cursor)?;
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
    *panels.tray.lock().unwrap() = Some((rect, cursor));
    if let Some(monitor) = window.monitor_from_point(cursor.x, cursor.y)? {
        let scale = monitor.scale_factor();
        let area = monitor.work_area();
        let content = panels.flyout.load(Ordering::Relaxed).max(130);
        let width = (320. * scale).round() as i32;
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
}
