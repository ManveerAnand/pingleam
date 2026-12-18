use crate::{
    core::{Board, Hwnd, Result, Settings, exe_display_name},
    icon, picker, remember,
    store::Store,
    win::{self, Desktop},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant, SystemTime},
};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition,
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
#[cfg(not(feature = "store"))]
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[cfg(feature = "store")]
mod msix;
#[cfg(not(feature = "store"))]
pub(crate) mod updates;

/// Placeholder until the owner's account exists. Also in README, site, FUNDING.yml and docs.
const SUPPORT_URL: &str = "https://buymeacoffee.com/manveeranand";
const PEEK_POLL_INTERVAL: Duration = Duration::from_millis(50);
const PEEK_HARD_TIMEOUT: Duration = Duration::from_secs(30);

type Pins = Board<Desktop, Store>;
type State = Mutex<Session>;

pub struct Session {
    board: Pins,
    icons: HashMap<Hwnd, Vec<u8>>,
    exe_icons: HashMap<String, Option<Vec<u8>>>,
    watcher: Option<remember::Watcher>,
    previous: Option<Hwnd>,
    peek_generation: u64,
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
    off_record: bool,
    remembered: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RememberedRow {
    exe: String,
    name: String,
    icon: String,
    opacity: u8,
    click_through: bool,
    off_record: bool,
}

#[test]
fn row_reports_click_through_and_off_record_independently() {
    let mut row = Row {
        hwnd: 42,
        title: String::new(),
        exe: String::new(),
        icon: String::new(),
        opacity: 80,
        click_through: true,
        off_record: true,
        remembered: true,
    };
    for enabled in [true, false] {
        row.off_record = enabled;
        let json = serde_json::to_value(&row).unwrap();
        assert_eq!(json["offRecord"], enabled);
        assert_eq!(json["clickThrough"], true);
        assert_eq!(json["remembered"], true);
    }
}

#[test]
fn peek_watchdog_ends_on_lost_release_timeout_or_sleep() {
    let timeout = Duration::from_secs(30);
    // Still held within timeout -> keep peeking.
    assert!(!should_end_peek(
        Some(0x20),
        |_| true,
        Duration::from_secs(2),
        Some(Duration::from_secs(2)),
        timeout,
    ));
    // Lost ShortcutState::Released: GetAsyncKeyState shows key is up -> end peek.
    assert!(should_end_peek(
        Some(0x20),
        |_| false,
        Duration::from_millis(50),
        Some(Duration::from_millis(50)),
        timeout,
    ));
    // Hard monotonic timeout reached even if key still reads down -> end peek.
    assert!(should_end_peek(
        Some(0x20),
        |_| true,
        timeout,
        Some(Duration::from_secs(1)),
        timeout,
    ));
    // Sleep/hibernate: wall clock advanced past timeout even if monotonic did not -> end peek.
    assert!(should_end_peek(
        Some(0x20),
        |_| true,
        Duration::from_secs(1),
        Some(timeout),
        timeout,
    ));
    // UI-triggered peek (vk = None) stays active until released or hard timeout.
    assert!(!should_end_peek(
        None,
        |_| false,
        Duration::from_secs(5),
        Some(Duration::from_secs(5)),
        timeout,
    ));
    assert!(should_end_peek(
        None,
        |_| false,
        timeout,
        Some(timeout),
        timeout,
    ));
}

impl Session {
    fn rows(&mut self) -> Vec<Row> {
        let pins = self.board.pins();
        self.icons
            .retain(|id, _| pins.iter().any(|p| p.saved.hwnd == *id));
        let settings = &self.board.settings;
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
                    off_record: pin.off_record(),
                    remembered: settings.is_remembered(&s.exe),
                }
            })
            .collect()
    }

    fn remembered_rows(&mut self) -> Vec<RememberedRow> {
        let rules = self.board.settings.remembered.clone();
        self.exe_icons
            .retain(|exe, _| rules.iter().any(|r| r.exe.eq_ignore_ascii_case(exe)));
        rules
            .into_iter()
            .map(|rule| {
                let key = rule.exe.to_ascii_lowercase();
                let icon = self
                    .exe_icons
                    .entry(key)
                    .or_insert_with(|| icon::png_for_exe(&rule.exe))
                    .as_ref()
                    .map(|png| format!("data:image/png;base64,{}", STANDARD.encode(png)))
                    .unwrap_or_default();
                RememberedRow {
                    name: exe_display_name(&rule.exe),
                    exe: rule.exe,
                    icon,
                    opacity: rule.opacity,
                    click_through: rule.click_through,
                    off_record: rule.off_record,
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
        "unpinAll": keys.unpin_all, "picker": keys.picker, "peek": keys.peek
    })
}

#[tauri::command]
pub fn open_support() -> Result<()> {
    win::open_url(SUPPORT_URL)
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
pub fn list_remembered(app: AppHandle) -> Vec<RememberedRow> {
    lock(&app).remembered_rows()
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
pub fn set_off_record(app: AppHandle, hwnd: Hwnd, on: bool) -> Result<()> {
    change(&app, |b| b.set_off_record(hwnd, on))
}
#[tauri::command]
pub fn touch_source(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    change(&app, |b| b.touch_source(hwnd))
}
#[tauri::command]
pub fn set_remember(app: AppHandle, hwnd: Hwnd, on: bool) -> Result<()> {
    change(&app, |b| b.set_remember(hwnd, on))
}
#[tauri::command]
pub fn forget_app(app: AppHandle, exe: String) -> Result<()> {
    change(&app, |b| b.forget_app(&exe))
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

#[tauri::command]
pub fn set_peek(app: AppHandle, on: bool) -> Result<()> {
    if on {
        start_peek_mode(&app, None)
    } else {
        end_peek_mode(&app, None)
    }
}

fn should_end_peek(
    vk: Option<i32>,
    key_down: impl FnOnce(i32) -> bool,
    monotonic_elapsed: Duration,
    wall_elapsed: Option<Duration>,
    timeout: Duration,
) -> bool {
    if monotonic_elapsed >= timeout || wall_elapsed.is_some_and(|d| d >= timeout) {
        return true;
    }
    vk.is_some_and(|key| !key_down(key))
}

fn start_peek_mode(app: &AppHandle, vk: Option<i32>) -> Result<()> {
    let (result, generation) = {
        let mut session = lock(app);
        if session.board.is_peeking() {
            return Ok(());
        }
        let result = session.board.start_peek();
        if !session.board.is_peeking() {
            return result.map(|_| ());
        }
        session.peek_generation = session.peek_generation.wrapping_add(1);
        (result, session.peek_generation)
    };
    let _ = app.emit("peek-changed", true);
    let app_watch = app.clone();
    let started_mono = Instant::now();
    let started_wall = SystemTime::now();
    let _ = std::thread::Builder::new()
        .name("peek-watchdog".into())
        .spawn(move || {
            loop {
                std::thread::sleep(PEEK_POLL_INTERVAL);
                let still_active = {
                    let session = lock(&app_watch);
                    session.peek_generation == generation && session.board.is_peeking()
                };
                if !still_active {
                    break;
                }
                if should_end_peek(
                    vk,
                    win::key_down,
                    started_mono.elapsed(),
                    started_wall.elapsed().ok(),
                    PEEK_HARD_TIMEOUT,
                ) {
                    if let Err(e) = end_peek_mode(&app_watch, Some(generation)) {
                        warn(&app_watch, &e);
                    }
                    break;
                }
            }
        });
    result.map(|_| ())
}

fn end_peek_mode(app: &AppHandle, expected_generation: Option<u64>) -> Result<()> {
    let result = {
        let mut session = lock(app);
        if let Some(generation) = expected_generation
            && session.peek_generation != generation
        {
            return Ok(());
        }
        if !session.board.is_peeking() {
            return Ok(());
        }
        session.peek_generation = session.peek_generation.wrapping_add(1);
        session.board.end_peek()
    };
    let _ = app.emit("peek-changed", false);
    result.map(|_| ())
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
    #[cfg(not(feature = "store"))]
    let (editable, enabled) = {
        let startup = app.autolaunch().is_enabled();
        (startup.is_ok(), startup.unwrap_or(false))
    };
    #[cfg(feature = "store")]
    let (editable, enabled) = msix::startup_status(app);
    menu.append(&CheckMenuItem::with_id(
        app,
        "autostart",
        "Start with Windows",
        editable,
        enabled,
        None::<&str>,
    )?)?;
    #[cfg(not(feature = "store"))]
    updates::append_item(app, &menu)?;
    menu.append(&item("support", "Support PinGleam")?)?;
    menu.append(&item("quit", "Quit")?)?;
    Ok(menu)
}

fn refresh(app: &AppHandle) {
    let (rows, remembered) = {
        let mut session = lock(app);
        (session.rows(), session.remembered_rows())
    };
    let _ = app.emit("pins-changed", &rows);
    let _ = app.emit("remembered-changed", &remembered);
    if let Some(tray) = app.tray_by_id("main")
        && let Err(e) = menu(app, &rows).and_then(|m| tray.set_menu(Some(m)))
    {
        warn(app, &e.to_string());
    }
}

#[cfg(not(feature = "store"))]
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

fn change(app: &AppHandle, f: impl FnOnce(&mut Pins) -> Result<()>) -> Result<()> {
    let (result, peek_ended) = {
        let mut session = lock(app);
        let was_peeking = session.board.is_peeking();
        let result = f(&mut session.board);
        let peek_ended = was_peeking && !session.board.is_peeking();
        if peek_ended {
            session.peek_generation = session.peek_generation.wrapping_add(1);
        }
        (result, peek_ended)
    };
    if peek_ended {
        let _ = app.emit("peek-changed", false);
    }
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
    crate::panel::place_flyout(&w.as_ref().window(), rect, cursor)?;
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
        #[cfg(feature = "store")]
        "autostart" => msix::toggle_autostart(app),
        #[cfg(not(feature = "store"))]
        "autostart" => toggle_autostart(app),
        #[cfg(not(feature = "store"))]
        "check-updates" => {
            updates::check(app, true);
            Ok(())
        }
        #[cfg(not(feature = "store"))]
        "update" | "update-later" => {
            updates::card::action(app, action == "update");
            Ok(())
        }
        "support" => win::open_url(SUPPORT_URL),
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
    let peek_key = keys.peek.as_str();
    let peek_vk = peek_key
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .ok()
        .and_then(|s| win::code_to_vk(s.key));
    app.global_shortcut()
        .on_shortcut(peek_key, move |app, _, event| match event.state {
            ShortcutState::Pressed => {
                if let Err(e) = start_peek_mode(app, peek_vk) {
                    warn(app, &e);
                }
            }
            ShortcutState::Released => {
                #[cfg(debug_assertions)]
                if win::smoke_peek_hold() {
                    return;
                }
                if let Err(e) = end_peek_mode(app, None) {
                    warn(app, &e);
                }
            }
        })
        .map_err(|e| format!("Cannot register {peek_key}. Check settings.json. {e}"))?;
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
    #[cfg(feature = "store")]
    let mut directory = msix::local_state()?;
    #[cfg(not(feature = "store"))]
    let mut directory = app.path().app_config_dir().map_err(|e| e.to_string())?;
    if cfg!(debug_assertions)
        && let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR")
    {
        directory = dir.into();
    }
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    // Drain the previous identifier's journal independently. A successful restore
    // clears it atomically. Failed entries stay there for the next launch.
    #[cfg(not(feature = "store"))]
    {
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
    // Coalesce drag completions and window-show wakeups.
    let (move_wake, moved) = std::sync::mpsc::sync_channel(1);
    board.move_wake = Some(move_wake.clone());
    let (watcher, watch_rx) = remember::Watcher::start(Some(move_wake))?;
    let settings = board.settings.clone();
    app.manage(Mutex::new(Session {
        board,
        icons: HashMap::new(),
        exe_icons: HashMap::new(),
        watcher: Some(watcher),
        previous: None,
        peek_generation: 0,
    }));
    let name = app_name(app);
    // WebView2 pumps messages while building the second window. Initialize Session
    // before the first page can invoke list_pinned or get_hotkeys.
    for config in &app.config().app.windows {
        let window = tauri::WebviewWindowBuilder::from_config(app, config)
            .and_then(|builder| builder.build())
            .map_err(|e| e.to_string())?;
        win::corners(window.hwnd().map_err(|e| e.to_string())?, true);
        crate::panel::watch_settings(&window).map_err(|e| e.to_string())?;
    }
    #[cfg(not(feature = "store"))]
    updates::setup(app);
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
    #[cfg(feature = "store")]
    msix::load_startup_task(app);
    #[cfg(not(feature = "store"))]
    updates::check(app, false);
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
        let mut tracker = remember::Tracker::new(remember::DEFAULT_DEBOUNCE);
        scan_open_remembered(&app, &mut tracker);
        if smoke {
            let _ = std::fs::write(directory.join("ready"), flyout_id.to_string());
        }
        loop {
            let wait = tracker.next_timeout(Instant::now(), Duration::from_millis(350));
            if let Err(std::sync::mpsc::RecvTimeoutError::Disconnected) = moved.recv_timeout(wait) {
                break;
            }
            if smoke && directory.join("quit").exists() {
                app.exit(0);
                break;
            }
            let now = Instant::now();
            for hwnd in watch_rx.try_iter() {
                tracker.note_show(hwnd, now);
            }
            mark_pinned_seen(&app, &mut tracker);
            for hwnd in tracker.take_ready(now) {
                try_auto_pin(&app, &mut tracker, hwnd);
            }
            tracker.retain_seen(|hwnd, pid, class| {
                let (live_pid, live_class) = win::window_identity(hwnd);
                live_pid == pid && live_class == class
            });
            #[cfg(not(feature = "store"))]
            updates::check(&app, false);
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
            #[cfg(debug_assertions)]
            if smoke
                && let Ok(cmd) = std::fs::read_to_string(directory.join("off-record"))
                && std::fs::remove_file(directory.join("off-record")).is_ok()
            {
                let mut parts = cmd.split_whitespace();
                let target = parts.next().and_then(|s| s.parse::<Hwnd>().ok());
                let op = parts.next().unwrap_or("");
                let result = match (target, op) {
                    (Some(id), "on") => change(&app, |b| b.set_off_record(id, true)),
                    (Some(id), "off") => change(&app, |b| b.set_off_record(id, false)),
                    (Some(_), "status") => Ok(()),
                    _ => Err("Invalid off-record smoke command.".into()),
                };
                let (info, peeking) = {
                    let s = lock(&app);
                    let info = target.and_then(|id| {
                        s.board
                            .pins()
                            .iter()
                            .find(|p| p.saved.hwnd == id)
                            .map(|p| (p.off_record(), p.mirror_debug_info()))
                    });
                    (info, s.board.is_peeking())
                };
                let payload = serde_json::json!({
                    "ok": result.is_ok(),
                    "error": result.err(),
                    "offRecord": info.as_ref().is_some_and(|(on, _)| *on),
                    "host": info.as_ref().and_then(|(_, d)| d.map(|(h, _, _)| h)),
                    "thumb": info.as_ref().and_then(|(_, d)| d.map(|(_, t, _)| t)),
                    "opacity": info.as_ref().and_then(|(_, d)| d.map(|(_, _, o)| o)),
                    "peeking": peeking,
                });
                let _ = std::fs::write(directory.join("off-record-result"), payload.to_string());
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
                Err(e) => {
                    // A stopped host must clear its Off-record indicator even on error.
                    refresh(&app);
                    warn(&app, &e);
                }
                _ => (),
            }
        }
    });
    Ok(())
}

fn mark_pinned_seen(app: &AppHandle, tracker: &mut remember::Tracker) {
    let session = lock(app);
    for pin in session.board.pins() {
        tracker.mark_seen(pin.saved.hwnd, pin.saved.pid, pin.saved.class_name.clone());
    }
}

fn scan_open_remembered(app: &AppHandle, tracker: &mut remember::Tracker) {
    if lock(app).board.settings.remembered.is_empty() {
        return;
    }
    for hwnd in remember::enumerate_top_level() {
        try_auto_pin(app, tracker, hwnd);
    }
}

fn try_auto_pin(app: &AppHandle, tracker: &mut remember::Tracker, hwnd: Hwnd) {
    {
        let session = lock(app);
        if session.board.settings.remembered.is_empty()
            || session.board.pins().iter().any(|p| p.saved.hwnd == hwnd)
        {
            return;
        }
    }
    let Some(cand) = remember::probe_window(hwnd) else {
        return;
    };
    if !remember::is_main_window(&cand) || tracker.is_seen(cand.hwnd, cand.pid, &cand.class_name) {
        return;
    }
    let Some(exe) = win::executable_path(cand.pid) else {
        return;
    };
    let rule = lock(app).board.settings.rule_for(&exe).cloned();
    let Some(rule) = rule else {
        return;
    };
    tracker.mark_seen(cand.hwnd, cand.pid, cand.class_name);
    if let Err(e) = change(app, |b| b.pin_remembered(cand.hwnd, &rule)) {
        warn(app, &e);
    }
}

pub fn exit(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
    if app.try_state::<State>().is_some() {
        let watcher = lock(app).watcher.take();
        drop(watcher);
        if let Err(e) = lock(app).board.unpin_all() {
            report_fatal(app, &e);
        }
    }
}
