use crate::{
    core::{Board, Hwnd, Result, Settings},
    icon,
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
    AppHandle, Emitter, Manager,
    image::Image,
    menu::{Menu, MenuItem, Submenu},
    tray::TrayIconBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

type Pins = Board<Desktop, Store>;
type State = Mutex<Session>;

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

fn menu(app: &AppHandle, rows: &[Row]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    let item = |id: &str, text: &str| MenuItem::with_id(app, id, text, true, None::<&str>);
    menu.append(&item("show", app_name(app))?)?;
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

fn change(app: &AppHandle, f: impl FnOnce(&mut Pins) -> Result<()>) -> Result<()> {
    let result = f(&mut lock(app).board);
    refresh(app);
    if let Err(e) = &result {
        let _ = app.emit("pin-error", e);
    }
    result
}

pub fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn warn(app: &AppHandle, e: &str) {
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
    if let Some(window) = app.get_webview_window("main") {
        window.set_title(name).map_err(|e| e.to_string())?;
    }
    let initial = menu(app, &lock(app).rows()).map_err(|e| e.to_string())?;
    TrayIconBuilder::with_id("main")
        .icon(tray_icon().map_err(|e| e.to_string())?)
        .tooltip(name)
        .menu(&initial)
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
    let app = app.clone();
    std::thread::spawn(move || {
        let smoke = is_smoke_mode();
        if smoke {
            let _ = std::fs::write(directory.join("ready"), b"");
        }
        loop {
            std::thread::sleep(Duration::from_millis(350));
            if smoke && directory.join("quit").exists() {
                app.exit(0);
                break;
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
