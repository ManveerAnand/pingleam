//! One WebView per display. All hit testing stays in physical screen coordinates.
use crate::{
    core::{Hwnd, Result, Windows},
    icon, shell,
    win::{self, Desktop},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Mutex, mpsc},
    time::Duration,
};
use tauri::{
    AppHandle, Manager, Monitor, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    webview::PageLoadEvent,
};
use windows::Win32::{
    Foundation::*,
    Graphics::Dwm::*,
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE},
        WindowsAndMessaging::*,
    },
};

#[derive(Default)]
pub struct Picker(Mutex<Option<mpsc::Sender<Action>>>);

pub fn active(app: &AppHandle) -> bool {
    app.state::<Picker>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some()
}

#[derive(Deserialize)]
pub struct Click {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Next,
    Prev,
}

enum Action {
    Cancel,
    Select(String, Click),
    Cycle(Step),
    Confirm,
}

pub fn cancel(app: &AppHandle) {
    if let Some(tx) = app
        .state::<Picker>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        let _ = tx.send(Action::Cancel);
    }
}

#[tauri::command]
pub fn finish_picker(window: WebviewWindow, click: Option<Click>) {
    if window.label().starts_with("picker-")
        && let Some(tx) = window
            .state::<Picker>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
    {
        let _ = tx.send(match click {
            Some(p) => Action::Select(window.label().to_owned(), p),
            None => Action::Cancel,
        });
    }
}

#[tauri::command]
pub fn picker_key(window: WebviewWindow, action: String) {
    if !window.label().starts_with("picker-") {
        return;
    }
    let parsed = match action.as_str() {
        "next" => Action::Cycle(Step::Next),
        "prev" => Action::Cycle(Step::Prev),
        "confirm" => Action::Confirm,
        "cancel" => Action::Cancel,
        _ => return,
    };
    if let Some(tx) = window
        .state::<Picker>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
    {
        let _ = tx.send(parsed);
    }
}

#[tauri::command]
pub fn start_picker(app: AppHandle) -> Result<()> {
    shell::hide_flyout(app.clone())?;
    let (tx, rx) = mpsc::channel();
    {
        let picker = app.state::<Picker>();
        let mut active = picker.0.lock().unwrap_or_else(|e| e.into_inner());
        if active.is_some() {
            return Ok(());
        }
        *active = Some(tx);
    }
    #[cfg(not(feature = "store"))]
    shell::updates::card::suspend(&app);
    // Building a WebView2 window in a synchronous command can deadlock the UI thread.
    std::thread::spawn(move || {
        let mut overlays = Vec::new();
        let result = run(&app, &mut overlays, rx);
        for overlay in overlays {
            let _ = overlay.window.destroy();
        }
        *app.state::<Picker>()
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        #[cfg(not(feature = "store"))]
        shell::updates::card::resume(&app);
        match result {
            Ok(Some(id)) => shell::pin_picked(&app, id),
            Ok(None) => (),
            Err(e) => shell::warn(&app, &e.to_string()),
        }
    });
    Ok(())
}

struct Overlay {
    window: WebviewWindow,
    monitor: Monitor,
    handle: HWND,
}

#[derive(Serialize, Debug, PartialEq)]
struct Bounds {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

// Let each WebView clip the *same* frame. Clipping first creates a false edge at the seam.
fn to_dip(r: RECT, x: i32, y: i32, scale: f64) -> Bounds {
    Bounds {
        left: (r.left - x) as f64 / scale,
        top: (r.top - y) as f64 / scale,
        width: (r.right - r.left) as f64 / scale,
        height: (r.bottom - r.top) as f64 / scale,
    }
}

impl Overlay {
    fn contains(&self, p: POINT) -> bool {
        let origin = self.monitor.position();
        let size = self.monitor.size();
        (origin.x..origin.x + size.width as i32).contains(&p.x)
            && (origin.y..origin.y + size.height as i32).contains(&p.y)
    }

    fn paint(
        &self,
        target: Option<(Hwnd, RECT)>,
        chip: Option<&Chip>,
        announcement: Option<&str>,
    ) -> tauri::Result<()> {
        let origin = self.monitor.position();
        let bounds =
            target.map(|(_, r)| to_dip(r, origin.x, origin.y, self.monitor.scale_factor()));
        self.window.eval(format!(
            "window.paintPicker({})",
            serde_json::to_string(&(bounds, chip, announcement))?
        ))
    }
}

#[derive(Serialize)]
struct Chip {
    title: String,
    icon: Option<String>,
    keyboard: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<usize>,
}

fn chip(id: Hwnd, keyboard: bool, position: Option<(usize, usize)>) -> Chip {
    let mut title = win::title(id);
    let icon = Desktop.snapshot(id).ok().map(|saved| {
        if title.is_empty() {
            title = std::path::Path::new(&saved.exe)
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
        }
        format!(
            "data:image/png;base64,{}",
            STANDARD.encode(icon::png(&saved))
        )
    });
    Chip {
        title,
        icon,
        keyboard,
        index: position.map(|(idx, _)| idx + 1),
        total: position.map(|(_, total)| total),
    }
}

fn cycle_candidate(candidates: &[Hwnd], current: Option<Hwnd>, step: Step) -> Option<Hwnd> {
    if candidates.is_empty() {
        return None;
    }
    match current.and_then(|id| candidates.iter().position(|&c| c == id)) {
        Some(index) => {
            let next = match step {
                Step::Next => (index + 1) % candidates.len(),
                Step::Prev => (index + candidates.len() - 1) % candidates.len(),
            };
            Some(candidates[next])
        }
        None => match step {
            Step::Next => Some(candidates[0]),
            Step::Prev => Some(candidates[candidates.len() - 1]),
        },
    }
}

fn pointer_moved(from: POINT, to: POINT) -> bool {
    (to.x - from.x).abs() > 3 || (to.y - from.y).abs() > 3
}

fn target_center(r: RECT) -> POINT {
    POINT {
        x: r.left + (r.right - r.left) / 2,
        y: r.top + (r.bottom - r.top) / 2,
    }
}

fn announcement_text(title: &str, position: Option<(usize, usize)>) -> String {
    let label = if title.trim().is_empty() {
        "Window"
    } else {
        title.trim()
    };
    match position {
        Some((index, total)) => format!("{label}, {} of {total}", index + 1),
        None => label.to_string(),
    }
}

fn cursor_pos() -> windows::core::Result<POINT> {
    let mut point = POINT::default();
    let result = unsafe { GetCursorPos(&mut point) };
    // An inactive desktop has no OS cursor. Never override a real one.
    #[cfg(debug_assertions)]
    if result.is_err()
        && let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR")
    {
        return Ok(test_cursor(std::path::Path::new(&dir)));
    }
    result.map(|()| point)
}

#[cfg(debug_assertions)]
fn test_cursor(dir: &std::path::Path) -> POINT {
    std::fs::read_to_string(dir.join("cursor"))
        .ok()
        .and_then(|raw| {
            let (x, y) = raw.split_once(',')?;
            Some(POINT {
                x: x.trim().parse().ok()?,
                y: y.trim().parse().ok()?,
            })
        })
        .unwrap_or_default()
}

#[cfg(debug_assertions)]
#[derive(Debug, PartialEq)]
enum TestAction {
    Cancel,
    Click,
}

#[cfg(debug_assertions)]
fn take_test_action(dir: &std::path::Path) -> Option<TestAction> {
    let path = dir.join("picker-action");
    let action = match std::fs::read_to_string(&path).ok()?.trim() {
        "cancel" => TestAction::Cancel,
        "click" => TestAction::Click,
        _ => return None, // A fixture may still be writing the file.
    };
    std::fs::remove_file(path).ok()?;
    Some(action)
}

fn run(
    app: &AppHandle,
    overlays: &mut Vec<Overlay>,
    rx: mpsc::Receiver<Action>,
) -> std::result::Result<Option<Hwnd>, Box<dyn std::error::Error>> {
    let (ready, loaded) = mpsc::channel();
    for (index, monitor) in app.available_monitors()?.into_iter().enumerate() {
        let ready = ready.clone();
        let window = WebviewWindowBuilder::new(
            app,
            format!("picker-{index}"),
            WebviewUrl::App("picker/index.html".into()),
        )
        .title(format!("{} · Pick a window", shell::app_name(app)))
        .visible(false)
        .focused(false)
        .decorations(false)
        .shadow(false)
        .transparent(true)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .on_page_load(move |_, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let _ = ready.send(());
            }
        })
        .build()?;
        crate::diagnostics::watch_webview(&window);
        let handle = window.hwnd()?;
        win::corners(handle, false);
        overlays.push(Overlay {
            window,
            monitor,
            handle,
        });
    }
    if overlays.is_empty() {
        return Err("No display available".into());
    }
    for overlay in overlays.iter() {
        loaded.recv_timeout(Duration::from_secs(5))?;
        overlay.window.set_position(*overlay.monitor.position())?;
        overlay.window.set_size(*overlay.monitor.size())?;
    }
    let cursor = cursor_pos()?;
    for overlay in overlays.iter() {
        overlay.window.show()?;
    }
    let focused_index = overlays
        .iter()
        .position(|o| o.contains(cursor))
        .unwrap_or(0);
    overlays[focused_index].window.set_focus()?;

    #[cfg(debug_assertions)]
    let test_dir = std::env::var_os("WINDOW_PIN_TEST_DIR").map(std::path::PathBuf::from);
    let mut last = None;
    let mut last_cursor = cursor;
    let mut keyboard_target: Option<Hwnd> = None;
    let mut keyboard_pos: Option<(usize, usize)> = None;
    let mut empty_notice = false;
    loop {
        if unsafe { GetAsyncKeyState(VK_ESCAPE.0 as i32) } < 0 {
            return Ok(None);
        }
        let cursor = cursor_pos()?;
        if (keyboard_target.is_some() || empty_notice) && pointer_moved(last_cursor, cursor) {
            keyboard_target = None;
            keyboard_pos = None;
            empty_notice = false;
            last_cursor = cursor;
        }
        let (target, current, is_keyboard) = if let Some(id) = keyboard_target {
            let live = win::targetable(id)
                .then(|| frame(win::handle(id)).map(|r| (id, r)))
                .flatten();
            if let Some((id, rect)) = live {
                let monitor = overlays
                    .iter()
                    .position(|o| o.contains(target_center(rect)))
                    .or(Some(focused_index));
                (Some((id, rect)), monitor, true)
            } else {
                keyboard_target = None;
                keyboard_pos = None;
                last_cursor = cursor;
                (
                    hit_test(overlays, cursor),
                    overlays.iter().position(|o| o.contains(cursor)),
                    false,
                )
            }
        } else {
            last_cursor = cursor;
            (
                hit_test(overlays, cursor),
                overlays.iter().position(|o| o.contains(cursor)),
                false,
            )
        };
        let paint_state = (target, current, is_keyboard, keyboard_pos, empty_notice);
        if last != Some(paint_state) {
            let detail = target.map(|(id, _)| chip(id, is_keyboard, keyboard_pos));
            let announcement = detail
                .as_ref()
                .map(|d| announcement_text(&d.title, keyboard_pos))
                .or_else(|| empty_notice.then(|| "No windows available".to_string()));
            for (i, overlay) in overlays.iter().enumerate() {
                overlay.paint(
                    target,
                    detail.as_ref().filter(|_| current == Some(i)),
                    announcement.as_deref().filter(|_| i == focused_index),
                )?;
            }
            #[cfg(debug_assertions)]
            if let (Some((id, _)), Some(index)) = (target, current) {
                crate::capture::outlined(&overlays[index].window, id)?;
            }
            last = Some(paint_state);
        }
        #[cfg(debug_assertions)]
        match test_dir.as_deref().and_then(take_test_action) {
            Some(TestAction::Cancel) => return Ok(None),
            Some(TestAction::Click) => {
                return Ok(hit_test(overlays, cursor_pos()?).map(|(id, _)| id));
            }
            None => (),
        }
        match rx.recv_timeout(Duration::from_millis(25)) {
            Ok(Action::Cancel) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(None),
            Ok(Action::Select(label, click)) => {
                let Some(o) = overlays.iter().find(|o| o.window.label() == label) else {
                    continue;
                };
                let origin = o.monitor.position();
                let scale = o.monitor.scale_factor();
                let point = POINT {
                    x: origin.x + (click.x * scale).round() as i32,
                    y: origin.y + (click.y * scale).round() as i32,
                };
                if o.contains(point)
                    && let Some((id, _)) = hit_test(overlays, point)
                {
                    return Ok(Some(id));
                }
            }
            Ok(Action::Cycle(step)) => {
                let candidates = enumerate_candidates(overlays);
                let ids: Vec<Hwnd> = candidates.iter().map(|&(id, _)| id).collect();
                let anchor = keyboard_target.or_else(|| target.map(|(id, _)| id));
                keyboard_target = cycle_candidate(&ids, anchor, step);
                keyboard_pos = keyboard_target.and_then(|id| {
                    ids.iter()
                        .position(|&c| c == id)
                        .map(|index| (index, ids.len()))
                });
                empty_notice = keyboard_target.is_none();
                last_cursor = cursor;
            }
            Ok(Action::Confirm) => {
                let chosen = keyboard_target.or_else(|| target.map(|(id, _)| id));
                if let Some(id) = chosen
                    && win::targetable(id)
                {
                    return Ok(Some(id));
                }
                empty_notice = true;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => (),
        }
    }
}

fn frame(h: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        DwmGetWindowAttribute(
            h,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast(),
            size_of::<RECT>() as u32,
        )
        .or_else(|_| GetWindowRect(h, &mut r))
        .ok()?;
    }
    Some(r)
}

fn hit_test(overlays: &[Overlay], point: POINT) -> Option<(Hwnd, RECT)> {
    let root = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    let mut hit = Hit {
        overlays,
        point,
        result: None,
    };
    if overlays.iter().any(|o| o.handle == root) {
        // Our click catcher is the normal WindowFromPoint result. Walk behind it
        // in z-order without dropping the shield or changing another window.
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM((&raw mut hit) as isize));
        }
    } else if win::targetable(root.0 as usize) {
        hit.result = Some((root.0 as usize, frame(root)?));
    }
    hit.result
}

struct Hit<'a> {
    overlays: &'a [Overlay],
    point: POINT,
    result: Option<(Hwnd, RECT)>,
}

unsafe extern "system" fn visit(h: HWND, param: LPARAM) -> windows::core::BOOL {
    crate::diagnostics::callback(
        "picker-hit-test",
        || FALSE,
        || {
            // EnumWindows invokes this callback synchronously while hit_test owns Hit.
            let hit = unsafe { &mut *(param.0 as *mut Hit<'_>) };
            if hit.overlays.iter().any(|o| o.handle == h)
                || unsafe {
                    !IsWindowVisible(h).as_bool()
                        || IsIconic(h).as_bool()
                        || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0
                }
            {
                return TRUE;
            }
            let mut area = RECT::default();
            let p = hit.point;
            if unsafe { GetWindowRect(h, &mut area) }.is_err()
                || !(area.left..area.right).contains(&p.x)
                || !(area.top..area.bottom).contains(&p.y)
            {
                return TRUE;
            }
            let mut cloaked = 0u32;
            unsafe {
                let _ = DwmGetWindowAttribute(
                    h,
                    DWMWA_CLOAKED,
                    (&raw mut cloaked).cast(),
                    size_of::<u32>() as u32,
                );
            }
            if cloaked != 0 {
                return TRUE;
            }
            let id = h.0 as usize;
            if win::targetable(id) {
                hit.result = frame(h).map(|r| (id, r));
            }
            // Stop even on a rejected surface. Picking through the board or taskbar
            // would pin a window the user cannot see under their pointer.
            FALSE
        },
    )
}

fn enumerate_candidates(overlays: &[Overlay]) -> Vec<(Hwnd, RECT)> {
    struct Collector<'a> {
        overlays: &'a [Overlay],
        results: Vec<(Hwnd, RECT)>,
    }

    unsafe extern "system" fn collect(h: HWND, param: LPARAM) -> windows::core::BOOL {
        crate::diagnostics::callback(
            "picker-enumerate",
            || FALSE,
            || {
                let state = unsafe { &mut *(param.0 as *mut Collector<'_>) };
                if state.overlays.iter().any(|o| o.handle == h)
                    || unsafe {
                        !IsWindowVisible(h).as_bool()
                            || IsIconic(h).as_bool()
                            || GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0
                    }
                {
                    return TRUE;
                }
                let mut cloaked = 0u32;
                unsafe {
                    let _ = DwmGetWindowAttribute(
                        h,
                        DWMWA_CLOAKED,
                        (&raw mut cloaked).cast(),
                        size_of::<u32>() as u32,
                    );
                }
                if cloaked != 0 {
                    return TRUE;
                }
                let id = h.0 as usize;
                if win::targetable(id)
                    && let Some(rect) = frame(h)
                    && rect.right > rect.left
                    && rect.bottom > rect.top
                {
                    state.results.push((id, rect));
                }
                TRUE
            },
        )
    }

    let mut collector = Collector {
        overlays,
        results: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM((&raw mut collector) as isize));
    }
    collector.results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_candidates_forward_backward_with_wraparound_and_missing_current() {
        assert_eq!(cycle_candidate(&[], None, Step::Next), None);
        assert_eq!(cycle_candidate(&[], Some(10), Step::Prev), None);

        let list = [101, 202, 303];
        assert_eq!(cycle_candidate(&list, None, Step::Next), Some(101));
        assert_eq!(cycle_candidate(&list, None, Step::Prev), Some(303));

        assert_eq!(cycle_candidate(&list, Some(101), Step::Next), Some(202));
        assert_eq!(cycle_candidate(&list, Some(202), Step::Next), Some(303));
        assert_eq!(cycle_candidate(&list, Some(303), Step::Next), Some(101));

        assert_eq!(cycle_candidate(&list, Some(101), Step::Prev), Some(303));
        assert_eq!(cycle_candidate(&list, Some(303), Step::Prev), Some(202));
        assert_eq!(cycle_candidate(&list, Some(202), Step::Prev), Some(101));

        // Disappeared window falls back to the ends of the current z-order list.
        assert_eq!(cycle_candidate(&list, Some(999), Step::Next), Some(101));
        assert_eq!(cycle_candidate(&list, Some(999), Step::Prev), Some(303));

        // Single candidate stays selected on both directions.
        assert_eq!(cycle_candidate(&[55], Some(55), Step::Next), Some(55));
        assert_eq!(cycle_candidate(&[55], Some(55), Step::Prev), Some(55));
    }

    #[test]
    fn ignores_micro_pointer_jitter_and_formats_picker_announcements() {
        let origin = POINT { x: 400, y: 300 };
        assert!(!pointer_moved(origin, POINT { x: 403, y: 297 }));
        assert!(pointer_moved(origin, POINT { x: 404, y: 300 }));
        assert!(pointer_moved(origin, POINT { x: 400, y: 296 }));

        assert_eq!(
            announcement_text("Notepad", Some((0, 3))),
            "Notepad, 1 of 3"
        );
        assert_eq!(announcement_text("  ", Some((1, 2))), "Window, 2 of 2");
        assert_eq!(announcement_text("Obsidian", None), "Obsidian");
        assert_eq!(
            target_center(RECT {
                left: -100,
                top: 20,
                right: 100,
                bottom: 220,
            }),
            POINT { x: 0, y: 120 }
        );
    }

    #[cfg(debug_assertions)]
    #[test]
    fn hidden_picker_accepts_signed_points_and_consumes_each_action_once() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("pingleam-picker-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert_eq!(test_cursor(&dir), POINT::default());
        for raw in ["", "2", "1,2,3", "x,5"] {
            fs::write(dir.join("cursor"), raw).unwrap();
            assert_eq!(test_cursor(&dir), POINT::default());
        }
        fs::write(dir.join("cursor"), " -420, 193\r\n").unwrap();
        assert_eq!(test_cursor(&dir), POINT { x: -420, y: 193 });
        let action = dir.join("picker-action");
        fs::write(&action, "cli").unwrap();
        assert_eq!(take_test_action(&dir), None);
        for (raw, expected) in [
            ("click\n", TestAction::Click),
            ("cancel", TestAction::Cancel),
        ] {
            fs::write(&action, raw).unwrap();
            assert_eq!(take_test_action(&dir), Some(expected));
            assert_eq!(take_test_action(&dir), None);
        }
        fs::remove_file(dir.join("cursor")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn physical_frame_spans_negative_origin_and_mixed_dpi() {
        let rect = RECT {
            left: -450,
            top: 150,
            right: 300,
            bottom: 525,
        };
        assert_eq!(
            to_dip(rect, -1920, -150, 1.5),
            Bounds {
                left: 980.,
                top: 200.,
                width: 500.,
                height: 250.
            }
        );
        assert_eq!(
            to_dip(rect, 0, 0, 1.25),
            Bounds {
                left: -360.,
                top: 120.,
                width: 600.,
                height: 300.
            }
        );
    }
}
