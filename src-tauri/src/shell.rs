use crate::{
    core::{Board, Hwnd, Result, Settings},
    icon, picker,
    store::Store,
    win::{self, Desktop},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_updater::{Update, UpdaterExt};

type Pins = Board<Desktop, Store>;
type State = Mutex<Session>;

struct ReadyUpdate {
    update: Update,
    installer: Vec<u8>,
}

pub struct Session {
    board: Pins,
    icons: HashMap<Hwnd, Vec<u8>>,
    previous: Option<Hwnd>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    hwnd: Hwnd,
    title: String,
    exe: String,
    icon: String,
    opacity: u8,
    click_through: bool,
}

impl Session {
    fn rows(&mut self) -> Vec<Row> {
        let pins = self.board.pins();
        self.icons
            .retain(|id, _| pins.iter().any(|p| p.saved.hwnd == *id));
        pins.iter()
            .map(|pin| {
                let s = &pin.saved;
                let png = self.icons.entry(s.hwnd).or_insert_with(|| icon::png(s));
                Row {
                    hwnd: s.hwnd,
                    title: win::title(s.hwnd),
                    exe: s.exe.clone(),
                    icon: format!("data:image/png;base64,{}", STANDARD.encode(png)),
                    opacity: pin.effect.opacity,
                    click_through: pin.effect.click_through,
                }
            })
            .collect()
    }
}

fn lock(app: &AppHandle) -> MutexGuard<'_, Session> {
    app.state::<State>()
        .inner()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

pub fn app_name(app: &AppHandle) -> &str {
    app.config()
        .product_name
        .as_deref()
        .unwrap_or(&app.package_info().name)
}

fn is_smoke_mode() -> bool {
    cfg!(debug_assertions) && std::env::var_os("WINDOW_PIN_TEST_DIR").is_some()
}

pub fn report_fatal(app: &AppHandle, e: &str) {
    eprintln!("{e}");
    if !is_smoke_mode() {
        win::message(app_name(app), e);
    }
}

#[tauri::command]
pub fn product_name(app: AppHandle) -> String {
    app_name(&app).to_string()
}

#[tauri::command]
pub fn get_hotkeys(app: AppHandle) -> serde_json::Value {
    let keys = &lock(&app).board.settings.hotkeys;
    serde_json::json!({
        "pin": keys.pin, "unpin": keys.unpin, "opacityUp": keys.increase,
        "opacityDown": keys.decrease, "clickThrough": keys.toggle,
        "unpinAll": keys.unpin_all, "picker": keys.picker
    })
}

#[tauri::command]
pub fn hide_flyout(app: AppHandle) -> Result<()> {
    if let Some(w) = app.get_webview_window("flyout") {
        w.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn open_main(app: AppHandle) {
    show(&app);
}

#[tauri::command]
pub fn list_pinned(app: AppHandle) -> Vec<Row> {
    lock(&app).rows()
}

#[tauri::command]
pub fn set_opacity(app: AppHandle, hwnd: Hwnd, opacity: u8) -> Result<()> {
    change(&app, |b| b.opacity(hwnd, opacity))
}
#[tauri::command]
pub fn toggle_click_through(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    change(&app, |b| b.toggle(hwnd))
}
#[tauri::command]
pub fn unpin(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    change(&app, |b| b.unpin(hwnd))
}
#[tauri::command]
pub fn unpin_all(app: AppHandle) -> Result<()> {
    change(&app, Board::unpin_all)
}
#[tauri::command]
pub fn pin_foreground(app: AppHandle) -> Result<()> {
    pin_previous(&app)
}

fn pin_previous(app: &AppHandle) -> Result<()> {
    let current = win::foreground();
    let id = if win::targetable(current) {
        current
    } else {
        lock(app).previous.unwrap_or(0)
    };
    change(app, |b| b.pin(id))
}

pub fn pin_picked(app: &AppHandle, id: Hwnd) {
    if let Err(e) = change(app, |board| board.pin(id)) {
        warn(app, &e);
    }
}

fn menu(app: &AppHandle, rows: &[Row]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    menu.append(&item("show", app_name(app))?)?;
    menu.append(&item("pick", "Pick a window")?)?;
    menu.append(&item("pin", "Pin foreground")?)?;
    menu.append(&item("all", "Unpin all")?)?;
    for row in rows {
        let title = if row.title.is_empty() {
            &row.exe
        } else {
            &row.title
        };
        let text = title
            .chars()
            .take(55)
            .collect::<String>()
            .replace('&', "&&");
        let png = STANDARD
            .decode(row.icon.trim_start_matches("data:image/png;base64,"))
            .unwrap_or_default();
        let sub = Submenu::with_id_and_icon(
            app,
            format!("pin-{}", row.hwnd),
            format!("{}%  {text}", row.opacity),
            true,
            Image::from_bytes(&png).ok(),
        )?;
        for (action, label) in [
            ("up", "Opacity +"),
            ("down", "Opacity −"),
            (
                "toggle",
                if row.click_through {
                    "Disable click-through"
                } else {
                    "Enable click-through"
                },
            ),
            ("unpin", "Unpin"),
        ] {
            sub.append(&item(&format!("{action}:{}", row.hwnd), label)?)?;
        }
        menu.append(&sub)?;
    }
    let startup = app.autolaunch().is_enabled();
    menu.append(&CheckMenuItem::with_id(
        app,
        "autostart",
        "Start with Windows",
        startup.is_ok(),
        startup.unwrap_or(false),
        None::<&str>,
    )?)?;
    if app.try_state::<ReadyUpdate>().is_some() {
        menu.append(&item("update", "Update and restart")?)?;
    }
    menu.append(&item("quit", "Quit")?)?;
    Ok(menu)
}

fn refresh(app: &AppHandle) {
    let rows = lock(app).rows();
    let _ = app.emit("pins-changed", &rows);
    if let Some(tray) = app.tray_by_id("main")
        && let Err(e) = menu(app, &rows).and_then(|m| tray.set_menu(Some(m)))
    {
        warn(app, &e.to_string());
    }
}

fn toggle_autostart(app: &AppHandle) -> Result<()> {
    let startup = app.autolaunch();
    let result = startup.is_enabled().and_then(|enabled| {
        if enabled {
            startup.disable()
        } else {
            startup.enable()
        }
    });
    // Re-read Windows even on failure so the checkmark follows the actual setting.
    refresh(app);
    result.map_err(|e| e.to_string())
}

async fn check_update(app: AppHandle) -> tauri_plugin_updater::Result<()> {
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    if let Some(update) = updater.check().await? {
        // The plugin verifies both the signature and the version before we offer it.
        let installer = update.download(|_, _| {}, || {}).await?;
        app.manage(ReadyUpdate { update, installer });
        refresh(&app);
    }
    Ok(())
}

fn install_update(app: &AppHandle) -> Result<()> {
    let Some(ready) = app.try_state::<ReadyUpdate>() else {
        return Ok(());
    };
    // The Windows updater exits directly, bypassing RunEvent::Exit. Restore first
    // and cancel the update if any window could not be restored.
    change(app, Board::unpin_all)?;
    if let Err(error) = ready.update.install(&ready.installer) {
        // The plugin may already have removed the tray before ShellExecute failed.
        report_fatal(app, &error.to_string());
        app.exit(1);
    }
    Ok(())
}

fn change(app: &AppHandle, f: impl FnOnce(&mut Pins) -> Result<()>) -> Result<()> {
    let result = f(&mut lock(app).board);
    refresh(app);
    if let Err(e) = &result {
        let _ = app.emit("pin-error", e);
    }
    result
}

pub fn show(app: &AppHandle) {
    let _ = hide_flyout(app.clone());
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn show_flyout(
    app: &AppHandle,
    rect: tauri::Rect,
    cursor: PhysicalPosition<f64>,
) -> tauri::Result<()> {
    let Some(w) = app.get_webview_window("flyout") else {
        return Ok(());
    };
    // Fit one to three compact cards. Longer lists scroll inside the glass.
    let count = lock(app).board.pins().len().clamp(1, 3);
    let logical = LogicalSize::new(332., 216. + 80. * (count - 1) as f64);
    w.set_size(logical)?;
    if let Some(monitor) = w.monitor_from_point(cursor.x, cursor.y)? {
        let scale = monitor.scale_factor();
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
        let area = monitor.work_area();
        let gap = (10. * scale).round() as i32;
        let tauri::PhysicalSize { width, height } = logical.to_physical::<i32>(scale);
        let left = area.position.x + gap;
        let upper = area.position.y + gap;
        let right = area.position.x + area.size.width as i32 - width - gap;
        let lower = area.position.y + area.size.height as i32 - height - gap;
        let above = top - height - gap;
        let y = if above >= upper { above } else { bottom + gap };
        w.set_position(PhysicalPosition::new(
            (center - width / 2).clamp(left, right.max(left)),
            y.clamp(upper, lower.max(upper)),
        ))?;
    }
    w.show()?;
    w.set_focus()
}

pub fn warn(app: &AppHandle, e: &str) {
    eprintln!("{e}");
    if is_smoke_mode() {
        return;
    }
    let name = app_name(app).to_string();
    let detail = e.to_string();
    std::thread::spawn(move || win::message(&name, &detail));
}

fn action(app: &AppHandle, action: &str, id: Option<Hwnd>) -> Result<()> {
    match action {
        "show" => {
            show(app);
            Ok(())
        }
        "quit" => {
            app.exit(0);
            Ok(())
        }
        "all" => change(app, Board::unpin_all),
        "autostart" => toggle_autostart(app),
        "update" => install_update(app),
        "pick" => picker::start_picker(app.clone()),
        "pin" => pin_previous(app),
        "hotpin" => change(app, |b| b.pin(win::foreground())),
        _ => change(app, |b| {
            let hwnd = match id {
                Some(id) => id,
                None => b.target(win::foreground())?,
            };
            match action {
                "up" | "down" => b.step(hwnd, action == "up"),
                "toggle" => b.toggle(hwnd),
                "unpin" => b.unpin(hwnd),
                _ => Err("Unknown action".into()),
            }
        }),
    }
}

fn hotkeys(app: &AppHandle, settings: &Settings) -> Result<()> {
    let keys = &settings.hotkeys;
    // Reserve the escape hatch first. Do not enable pinning without it.
    for (key, action_name) in [
        (&keys.unpin_all, "all"),
        (&keys.pin, "hotpin"),
        (&keys.unpin, "unpin"),
        (&keys.increase, "up"),
        (&keys.decrease, "down"),
        (&keys.toggle, "toggle"),
        (&keys.picker, "pick"),
    ] {
        app.global_shortcut()
            .on_shortcut(key.as_str(), move |app, _, event| {
                if event.state == ShortcutState::Pressed
                    && let Err(e) = action(app, action_name, None)
                {
                    warn(app, &e);
                }
            })
            .map_err(|e| format!("Cannot register {key}. Check settings.json. {e}"))?;
    }
    Ok(())
}

fn tray_icon() -> tauri::Result<Image<'static>> {
    use windows::{
        Win32::UI::{
            Shell::SHRegGetBoolUSValueW,
            WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON},
        },
        core::w,
    };

    // Windows lets the taskbar use a different theme from application windows.
    let light = unsafe {
        SHRegGetBoolUSValueW(
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            false,
            false,
        )
        .as_bool()
    };
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    let png: &[u8] = match (light, size) {
        (true, ..=16) => include_bytes!("../icons/tray-light-16.png"),
        (true, 17..=20) => include_bytes!("../icons/tray-light-20.png"),
        (true, 21..=24) => include_bytes!("../icons/tray-light-24.png"),
        (true, _) => include_bytes!("../icons/tray-light-32.png"),
        (false, ..=16) => include_bytes!("../icons/tray-dark-16.png"),
        (false, 17..=20) => include_bytes!("../icons/tray-dark-20.png"),
        (false, 21..=24) => include_bytes!("../icons/tray-dark-24.png"),
        (false, _) => include_bytes!("../icons/tray-dark-32.png"),
    };
    Image::from_bytes(png)
}

pub fn setup(app: &AppHandle) -> Result<()> {
    let mut directory = app.path().app_config_dir().map_err(|e| e.to_string())?;
    if cfg!(debug_assertions)
        && let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR")
    {
        directory = dir.into();
    }
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    // Drain the previous identifier's journal independently. A successful restore
    // clears it atomically. Failed entries stay there for the next launch.
    let legacy = Store(if is_smoke_mode() {
        directory.join("legacy")
    } else {
        directory.with_file_name("dev.windowtools.pinning")
    });
    let recovery = legacy
        .load()
        .and_then(|saved| Board::new(Desktop, legacy, Settings::default(), saved).unpin_all());
    if let Err(e) = recovery {
        warn(app, &e);
    }
    let first_run = !directory.join("settings.json").exists();
    let store = Store(directory.clone());
    let saved = store.load()?;
    let settings = store.settings();
    let mut board = Board::new(Desktop, store, Settings::default(), saved);
    // Recovery must also run when an unrelated hotkey or settings edit is invalid.
    if let Err(e) = board.unpin_all() {
        warn(app, &e);
    }
    board.settings = settings?;
    let settings = board.settings.clone();
    app.manage(Mutex::new(Session {
        board,
        icons: HashMap::new(),
        previous: None,
    }));
    let name = app_name(app);
    // WebView2 pumps messages while building the second window. Initialize Session
    // before the first page can invoke list_pinned or get_hotkeys.
    for config in &app.config().app.windows {
        let window = tauri::WebviewWindowBuilder::from_config(app, config)
            .and_then(|builder| builder.build())
            .map_err(|e| e.to_string())?;
        win::corners(window.hwnd().map_err(|e| e.to_string())?, true);
    }
    let initial = menu(app, &lock(app).rows()).map_err(|e| e.to_string())?;
    TrayIconBuilder::with_id("main")
        .icon(tray_icon().map_err(|e| e.to_string())?)
        .tooltip(name)
        .menu(&initial)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                position,
                ..
            } = event
                && let Err(e) = show_flyout(tray.app_handle(), rect, position)
            {
                warn(tray.app_handle(), &e.to_string());
            }
        })
        .on_menu_event(|app, event| {
            let raw = event.id.as_ref();
            let (name, id) = raw
                .split_once(':')
                .map(|(name, id)| (name, id.parse().ok()))
                .unwrap_or((raw, None));
            if let Err(e) = action(app, name, id) {
                warn(app, &e);
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;
    hotkeys(app, &settings)?;
    if !cfg!(debug_assertions) {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            // Offline, private releases and invalid signatures stay quiet at launch.
            let _ = check_update(handle).await;
        });
    }
    if first_run && !is_smoke_mode() {
        show(app);
    }
    let flyout = app
        .get_webview_window("flyout")
        .ok_or("Missing tray flyout")?;
    let flyout_id = flyout.hwnd().map_err(|e| e.to_string())?.0 as usize;
    win::flyout_escape(&flyout).map_err(|e| e.to_string())?;
    let app = app.clone();
    std::thread::spawn(move || {
        let smoke = is_smoke_mode();
        if smoke {
            let _ = std::fs::write(directory.join("ready"), flyout_id.to_string());
        }
        loop {
            std::thread::sleep(Duration::from_millis(350));
            if smoke && directory.join("quit").exists() {
                app.exit(0);
                break;
            }
            // WebView2 can miss a blur when focus moves directly between native
            // controls. Recheck against the foreground HWND on the existing tick.
            if win::visible(flyout_id) && win::foreground() != flyout_id {
                let _ = flyout.hide();
            }
            #[cfg(debug_assertions)]
            if smoke && std::fs::remove_file(directory.join("show-flyout")).is_ok() {
                let rect = app
                    .tray_by_id("main")
                    .and_then(|tray| tray.rect().ok().flatten())
                    .unwrap_or_default();
                let cursor = app.cursor_position().unwrap_or_default();
                if let Err(e) = show_flyout(&app, rect, cursor) {
                    eprintln!("{e}");
                }
            }
            #[cfg(debug_assertions)]
            if smoke && std::fs::remove_file(directory.join("capture-flyout")).is_ok() {
                if let Err(e) = crate::capture::save(&flyout, &directory.join("flyout.png")) {
                    eprintln!("{e}");
                }
                let _ = std::fs::write(directory.join("flyout-done"), b"");
            }
            let foreground = win::foreground();
            let update = {
                let mut session = lock(&app);
                if win::targetable(foreground) {
                    session.previous = Some(foreground);
                }
                session.board.prune()
            };
            match update {
                Ok(true) => refresh(&app),
                Err(e) => warn(&app, &e),
                _ => (),
            }
        }
    });
    Ok(())
}

pub fn exit(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    if app.try_state::<State>().is_some()
        && let Err(e) = lock(app).board.unpin_all()
    {
        report_fatal(app, &e);
    }
}
