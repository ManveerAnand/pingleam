use crate::{
    core::{Board, Hwnd, Result, Settings, exe_display_name},
    icon, picker, relaunch, remember,
    store::Store,
    win::{self, Desktop},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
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
use tauri_plugin_global_shortcut::GlobalShortcutExt;

pub mod shortcuts;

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
// Serialize close/end/launch against Unpin all and controlled exit. Never keep
// Session locked while waiting for a foreign process to terminate.
static RESTART_OPERATIONS: Mutex<()> = Mutex::new(());

pub struct Session {
    board: Pins,
    icons: HashMap<Hwnd, Vec<u8>>,
    exe_icons: HashMap<String, Option<Vec<u8>>>,
    watcher: Option<remember::Watcher>,
    move_wake: Option<std::sync::mpsc::SyncSender<()>>,
    live: relaunch::LiveTracker,
    restarts: HashMap<Hwnd, relaunch::RestartJob>,
    live_confirmations: HashSet<Hwnd>,
    previous: Option<Hwnd>,
    peek_generation: u64,
    shortcuts: shortcuts::Shortcuts,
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
    can_restart_live: bool,
    live_consent_required: bool,
    live_app_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    restart_state: Option<relaunch::RestartPhase>,
    restarting: bool,
    restart_error: Option<String>,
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
    chromium: bool,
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
        can_restart_live: true,
        live_consent_required: false,
        live_app_name: String::new(),
        restart_state: None,
        restarting: false,
        restart_error: None,
    };
    for enabled in [true, false] {
        row.off_record = enabled;
        let json = serde_json::to_value(&row).unwrap();
        assert_eq!(json["offRecord"], enabled);
        assert_eq!(json["clickThrough"], true);
        assert_eq!(json["remembered"], true);
        assert_eq!(json["canRestartLive"], true);
        assert_eq!(json["restarting"], false);
        assert!(json.get("restartState").is_none());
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
        self.live_confirmations
            .retain(|id| pins.iter().any(|p| p.saved.hwnd == *id && p.off_record()));
        self.icons
            .retain(|id, _| pins.iter().any(|p| p.saved.hwnd == *id));
        let settings = &self.board.settings;
        let mut pinned_hwnds = HashSet::with_capacity(pins.len());
        let mut out: Vec<Row> = pins
            .iter()
            .map(|pin| {
                let s = &pin.saved;
                pinned_hwnds.insert(s.hwnd);
                let png = self.icons.entry(s.hwnd).or_insert_with(|| icon::png(s));
                let restart_state = self.restarts.get(&s.hwnd).map(|j| j.phase);
                let can_restart_live = restart_state.is_some()
                    || (pin.off_record()
                        && pin.is_chromium()
                        && !self
                            .live
                            .is_live(s.pid, relaunch::process_creation_time(s.pid)));
                Row {
                    hwnd: s.hwnd,
                    title: win::title(s.hwnd),
                    exe: s.exe.clone(),
                    icon: format!("data:image/png;base64,{}", STANDARD.encode(png)),
                    opacity: pin.effect.opacity,
                    click_through: pin.effect.click_through,
                    off_record: pin.off_record(),
                    remembered: settings.is_remembered(&s.exe),
                    can_restart_live,
                    live_consent_required: can_restart_live
                        && self.live_confirmations.contains(&s.hwnd),
                    live_app_name: exe_display_name(&s.exe),
                    restart_state,
                    restarting: restart_state.is_some(),
                    restart_error: self.restarts.get(&s.hwnd).and_then(|j| j.error.clone()),
                }
            })
            .collect();
        let mut pending: Vec<&relaunch::RestartJob> = self
            .restarts
            .values()
            .filter(|job| !job.cancelled && !pinned_hwnds.contains(&job.old_hwnd))
            .collect();
        pending.sort_by_key(|job| job.old_hwnd);
        for job in pending {
            out.push(Row {
                hwnd: job.old_hwnd,
                title: job.title.clone(),
                exe: job.exe.clone(),
                icon: job.icon.clone(),
                opacity: job.effect.opacity,
                click_through: job.effect.click_through,
                // This is a job card, not an active excluded pin. Never claim
                // capture exclusion while its source is released or recovering.
                off_record: false,
                remembered: job.remembered,
                can_restart_live: true,
                live_consent_required: false,
                live_app_name: exe_display_name(&job.exe),
                restart_state: Some(job.phase),
                restarting: true,
                restart_error: (job.phase == relaunch::RestartPhase::Failed)
                    .then(|| job.error.clone())
                    .flatten(),
            });
        }
        out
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
                    chromium: rule.chromium,
                }
            })
            .collect()
    }

    fn wake_watcher(&self) {
        if let Some(wake) = &self.move_wake {
            let _ = wake.try_send(());
        }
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
    crate::diagnostics::fatal(e);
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
    let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
    if !on && cancel_active_restart(&app, hwnd) {
        refresh(&app);
        return Ok(());
    }
    if lock(&app).restarts.contains_key(&hwnd) {
        return Err("App is restarting.".into());
    }
    change(&app, |b| b.set_off_record(hwnd, on))?;
    let action = {
        let mut session = lock(&app);
        session.live_confirmations.remove(&hwnd);
        if !on {
            relaunch::OffRecordAction::Mirror
        } else {
            let pin = session
                .board
                .pins()
                .iter()
                .find(|p| p.saved.hwnd == hwnd)
                .ok_or("Window is no longer pinned.")?;
            relaunch::off_record_action(
                &pin.saved.class_name,
                session.live.is_live(
                    pin.saved.pid,
                    relaunch::process_creation_time(pin.saved.pid),
                ),
                session.board.settings.allows_live_restart(&pin.saved.exe),
            )
        }
    };
    let result = match action {
        relaunch::OffRecordAction::Mirror => Ok(()),
        relaunch::OffRecordAction::Confirm => {
            lock(&app).live_confirmations.insert(hwnd);
            crate::diagnostics::record("restart-consent-needed", &format!("hwnd={hwnd}"));
            Ok(())
        }
        relaunch::OffRecordAction::Restart => {
            crate::diagnostics::record("restart-consent-reused", &format!("hwnd={hwnd}"));
            start_restart_locked(&app, hwnd)
        }
    };
    if let Err(e) = &result {
        crate::diagnostics::record("restart-error", e);
    }
    refresh(&app);
    result
}
#[tauri::command]
pub fn decline_live_restart(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    lock(&app).live_confirmations.remove(&hwnd);
    crate::diagnostics::record("restart-consent-declined", &format!("hwnd={hwnd}"));
    refresh(&app);
    Ok(())
}
#[tauri::command]
pub fn touch_source(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    change(&app, |b| b.touch_source(hwnd))
}
#[tauri::command]
pub fn restart_live(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
    let result = start_restart_locked(&app, hwnd).inspect_err(|e| {
        crate::diagnostics::record("restart-error", e);
    });
    refresh(&app);
    result
}

// Caller holds RESTART_OPERATIONS, including automatic restarts from set_off_record.
fn start_restart_locked(app: &AppHandle, hwnd: Hwnd) -> Result<()> {
    crate::diagnostics::record("restart-requested", &format!("hwnd={hwnd}"));
    let instance = {
        let mut session = lock(app);
        if crate::diagnostics::is_closing() {
            return Ok(());
        }
        if session.restarts.contains_key(&hwnd) {
            return Ok(());
        }
        let Some(pin) = session.board.pins().iter().find(|p| p.saved.hwnd == hwnd) else {
            return Err("Window is no longer pinned.".into());
        };
        if !pin.is_chromium() {
            return Err("Only Chromium apps need Restart live.".into());
        }
        if !pin.off_record() {
            return Err("Turn Off-record on first.".into());
        }
        let s = pin.saved.clone();
        let effect = pin.effect;
        session.board.allow_live_restart(&s.exe)?;
        session.live_confirmations.remove(&hwnd);
        crate::diagnostics::record("restart-consent-saved", &format!("hwnd={hwnd}"));
        let remembered = session.board.settings.is_remembered(&s.exe);
        let png = session
            .icons
            .entry(s.hwnd)
            .or_insert_with(|| icon::png(&s))
            .clone();
        let aumid = relaunch::process_aumid(s.pid);
        let package_family = aumid
            .as_deref()
            .and_then(relaunch::package_family_from_aumid)
            .map(ToString::to_string)
            .or_else(|| relaunch::package_family_from_exe(&s.exe));
        let mut existing_hwnds: HashSet<Hwnd> = remember::enumerate_top_level()
            .into_iter()
            .filter(|&id| id != hwnd)
            .collect();
        for p in session.board.pins() {
            if p.saved.hwnd != hwnd {
                existing_hwnds.insert(p.saved.hwnd);
            }
        }
        let instance = relaunch::AppInstance::capture(s.pid, &s.exe).inspect_err(|e| {
            crate::diagnostics::record("restart-error", e);
        })?;
        let mut job = relaunch::RestartJob {
            old_hwnd: hwnd,
            pid: s.pid,
            creation_time: relaunch::process_creation_time(s.pid),
            instance: instance.clone(),
            title: win::title(s.hwnd),
            exe: s.exe,
            icon: format!("data:image/png;base64,{}", STANDARD.encode(&png)),
            aumid,
            package_family,
            effect,
            remembered,
            phase: relaunch::RestartPhase::Closing,
            phase_changed_at: Instant::now(),
            existing_hwnds,
            discovered: None,
            error: None,
            cancelled: false,
        };
        // Restore and release before closing. The saved job owns the busy card and
        // desired effects; hidden-source pruning can no longer race this pin.
        if let Err(e) = session.board.unpin(hwnd) {
            crate::diagnostics::record("restart-error", &e);
            job.phase = relaunch::RestartPhase::Failed;
            job.error = Some("Couldn't release pin.".into());
            session.restarts.insert(hwnd, job);
            return Ok(());
        }
        crate::diagnostics::record("restart-pin-released", &format!("hwnd={hwnd}"));
        session.restarts.insert(hwnd, job);
        session.wake_watcher();
        instance
    };
    let count = instance.request_close();
    crate::diagnostics::record("restart-close-sent", &format!("windows={count}"));
    Ok(())
}
#[tauri::command]
pub fn cancel_restart(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    let mut session = lock(&app);
    if session
        .restarts
        .get(&hwnd)
        .is_some_and(|j| j.phase == relaunch::RestartPhase::Failed)
    {
        session.restarts.remove(&hwnd);
    }
    drop(session);
    refresh(&app);
    Ok(())
}
#[tauri::command]
pub fn set_remember(app: AppHandle, hwnd: Hwnd, on: bool) -> Result<()> {
    let aumid = if on {
        let pid = lock(&app)
            .board
            .pins()
            .iter()
            .find(|p| p.saved.hwnd == hwnd)
            .map(|p| p.saved.pid);
        pid.and_then(relaunch::process_aumid)
    } else {
        None
    };
    change(&app, |b| b.set_remember_with_aumid(hwnd, on, aumid))
}
#[tauri::command]
pub fn forget_app(app: AppHandle, exe: String) -> Result<()> {
    change(&app, |b| b.forget_app(&exe))
}
#[tauri::command]
pub fn open_remembered(app: AppHandle, exe: String) -> Result<()> {
    let rule = {
        let session = lock(&app);
        session
            .board
            .settings
            .rule_for(&exe)
            .cloned()
            .ok_or_else(|| "App is not remembered.".to_string())?
    };
    let include_live_flag = rule.off_record && rule.chromium;
    let alias = if relaunch::is_windows_apps_exe(&rule.exe) || rule.aumid.is_some() {
        relaunch::find_app_execution_alias(&rule.exe, rule.aumid.as_deref())
    } else {
        None
    };
    let plan = relaunch::plan_launch(
        &rule.exe,
        rule.aumid.as_deref(),
        alias.as_deref(),
        &[],
        include_live_flag,
    )?;
    let launched_pid = match relaunch::execute_launch(&plan) {
        Ok(pid) => pid,
        Err(e) => {
            let _ = app.emit("pin-error", &e);
            return Err(e);
        }
    };
    if include_live_flag {
        let creation = relaunch::process_creation_time(launched_pid);
        let pfn = rule
            .aumid
            .as_deref()
            .and_then(relaunch::package_family_from_aumid)
            .map(ToString::to_string)
            .or_else(|| relaunch::package_family_from_exe(&rule.exe));
        let mut session = lock(&app);
        session.live.record_pid(launched_pid, creation);
        session
            .live
            .record_pending_launch(rule.exe, pfn, Instant::now());
        session.wake_watcher();
    }
    Ok(())
}
// Caller holds RESTART_OPERATIONS, so a cancellation cannot race end/launch.
fn cancel_active_restart(app: &AppHandle, hwnd: Hwnd) -> bool {
    {
        let mut session = lock(app);
        let Some(job) = session.restarts.get_mut(&hwnd) else {
            return false;
        };
        if job.phase == relaunch::RestartPhase::Failed {
            session.restarts.remove(&hwnd);
            return true;
        }
        job.cancelled = true;
        if job.phase == relaunch::RestartPhase::Recovering {
            return true;
        }
    }
    fail_restart(app, hwnd, "restart cancelled; reopening normally");
    true
}

#[tauri::command]
pub fn unpin(app: AppHandle, hwnd: Hwnd) -> Result<()> {
    let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
    if cancel_active_restart(&app, hwnd) {
        refresh(&app);
        return Ok(());
    }
    change(&app, |b| b.unpin(hwnd))
}
#[tauri::command]
pub fn unpin_all(app: AppHandle) -> Result<()> {
    let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
    let keys: Vec<_> = lock(&app).restarts.keys().copied().collect();
    for hwnd in keys {
        cancel_active_restart(&app, hwnd);
    }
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
    raise_open_panels(app);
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
    raise_open_panels(app);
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
        if row.restarting {
            continue;
        }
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

fn raise_open_panels(app: &AppHandle) {
    if picker::active(app) {
        return;
    }
    for label in ["main", "flyout"] {
        if let Some(window) = app.get_webview_window(label)
            && let Ok(hwnd) = window.hwnd()
        {
            win::raise_topmost_no_activate(hwnd);
        }
    }
}

fn change(app: &AppHandle, f: impl FnOnce(&mut Pins) -> Result<()>) -> Result<()> {
    let (result, peek_ended) = {
        let mut session = lock(app);
        if crate::diagnostics::is_closing() {
            return Ok(());
        }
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
    if result.is_ok() {
        raise_open_panels(app);
    }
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
        if let Ok(hwnd) = w.hwnd() {
            win::raise_topmost_no_activate(hwnd);
        }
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
    w.set_focus()?;
    if let Ok(hwnd) = w.hwnd() {
        win::raise_topmost_no_activate(hwnd);
    }
    Ok(())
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
    if action == "unpin"
        && let Some(hwnd) = id
    {
        return unpin(app.clone(), hwnd);
    }
    match action {
        "show" => {
            show(app);
            Ok(())
        }
        "quit" => {
            request_exit(app, "tray-quit", 0);
            Ok(())
        }
        "all" => unpin_all(app.clone()),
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
    let (watcher, watch_rx) = remember::Watcher::start(Some(move_wake.clone()))?;
    let shortcuts = shortcuts::install(app, &board.settings.hotkeys)?;
    app.manage(Mutex::new(Session {
        board,
        icons: HashMap::new(),
        exe_icons: HashMap::new(),
        watcher: Some(watcher),
        move_wake: Some(move_wake),
        live: relaunch::LiveTracker::default(),
        restarts: HashMap::new(),
        live_confirmations: HashSet::new(),
        previous: None,
        peek_generation: 0,
        shortcuts,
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
        crate::diagnostics::watch_webview(&window);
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
            crate::diagnostics::callback(
                "tray-event",
                || (),
                || {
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
                },
            )
        })
        .on_menu_event(|app, event| {
            crate::diagnostics::callback(
                "menu-event",
                || (),
                || {
                    let raw = event.id.as_ref();
                    let (name, id) = raw
                        .split_once(':')
                        .map(|(name, id)| (name, id.parse().ok()))
                        .unwrap_or((raw, None));
                    if let Err(e) = action(app, name, id) {
                        warn(app, &e);
                    }
                },
            )
        })
        .build(app)
        .map_err(|e| e.to_string())?;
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
    let main_id = app
        .get_webview_window("main")
        .ok_or("Missing board")?
        .hwnd()
        .map_err(|e| e.to_string())?
        .0 as usize;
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
            let max_wait = if lock(&app).restarts.is_empty() {
                Duration::from_millis(350)
            } else {
                Duration::from_millis(120)
            };
            let wait = tracker.next_timeout(Instant::now(), max_wait);
            if let Err(std::sync::mpsc::RecvTimeoutError::Disconnected) = moved.recv_timeout(wait) {
                break;
            }
            if smoke && directory.join("quit").exists() {
                request_exit(&app, "smoke-quit", 0);
                break;
            }
            let now = Instant::now();
            for hwnd in watch_rx.try_iter() {
                tracker.note_show(hwnd, now);
            }
            tick_restarts(&app, &mut tracker);
            mark_pinned_seen(&app, &mut tracker);
            for hwnd in tracker.take_ready(now) {
                try_auto_pin(&app, &mut tracker, hwnd);
            }
            tracker.retain_seen(|hwnd, pid, class| {
                let (live_pid, live_class) = win::window_identity(hwnd);
                live_pid == pid && live_class == class
            });
            lock(&app)
                .live
                .prune(relaunch::is_process_alive, Instant::now());
            #[cfg(not(feature = "store"))]
            updates::check(&app, false);
            // WebView2 can miss a blur when focus moves directly between native
            // controls. Recheck against the foreground HWND on the existing tick.
            shortcuts::check_recorder(&app, main_id);
            #[cfg(debug_assertions)]
            if smoke
                && let Ok(cmd) = std::fs::read_to_string(directory.join("set-hotkey"))
                && std::fs::remove_file(directory.join("set-hotkey")).is_ok()
            {
                let handle = app.clone();
                let output = directory.join("hotkey-result");
                let _ = app.run_on_main_thread(move || {
                    let result = shortcuts::set_hotkey(handle, "pin".into(), Some(cmd));
                    let _ = std::fs::write(output, result.err().unwrap_or_else(|| "ok".into()));
                });
            }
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

fn launch_restart_job(app: &AppHandle, old_hwnd: Hwnd) -> Result<()> {
    let spec = {
        let session = lock(app);
        let Some(job) = session.restarts.get(&old_hwnd) else {
            return Ok(());
        };
        (
            job.exe.clone(),
            job.aumid.clone(),
            job.package_family.clone(),
        )
    };
    let alias = if relaunch::is_windows_apps_exe(&spec.0) || spec.1.is_some() {
        relaunch::find_app_execution_alias(&spec.0, spec.1.as_deref())
    } else {
        None
    };
    crate::diagnostics::record(
        "restart-launch-route",
        if alias.is_some() {
            "app-execution-alias"
        } else if spec.1.is_some() {
            "activate-application"
        } else {
            "executable"
        },
    );
    let plan = relaunch::plan_launch(&spec.0, spec.1.as_deref(), alias.as_deref(), &[], true)?;
    let new_pid = relaunch::execute_launch(&plan)?;
    crate::diagnostics::record("restart-launched", &format!("pid={new_pid}"));
    let creation = relaunch::process_creation_time(new_pid);
    let now = Instant::now();
    let mut session = lock(app);
    session.live.record_pid(new_pid, creation);
    session.live.record_pending_launch(spec.0, spec.2, now);
    if let Some(job) = session.restarts.get_mut(&old_hwnd) {
        job.phase = relaunch::RestartPhase::Relaunching;
        job.phase_changed_at = now;
        job.discovered = None;
    }
    session.wake_watcher();
    Ok(())
}

pub(crate) fn find_restarted_window(
    job: &relaunch::RestartJob,
    pinned_hwnds: &HashSet<Hwnd>,
) -> Option<(Hwnd, u32, String)> {
    for cand_hwnd in remember::enumerate_top_level() {
        if pinned_hwnds.contains(&cand_hwnd) || job.existing_hwnds.contains(&cand_hwnd) {
            continue;
        }
        let Some(cand) = remember::probe_window(cand_hwnd) else {
            continue;
        };
        if !remember::is_main_window(&cand) || !relaunch::is_chromium_class(&cand.class_name) {
            continue;
        }
        if job.phase != relaunch::RestartPhase::Recovering
            && cand.pid == job.pid
            && relaunch::process_creation_time(cand.pid) == job.creation_time
        {
            continue;
        }
        let Some(cand_exe) = win::executable_path(cand.pid) else {
            continue;
        };
        let cand_pfn = relaunch::process_aumid(cand.pid)
            .as_deref()
            .and_then(relaunch::package_family_from_aumid)
            .map(ToString::to_string)
            .or_else(|| relaunch::package_family_from_exe(&cand_exe));
        if relaunch::app_matches_target(
            &job.exe,
            job.package_family.as_deref(),
            &cand_exe,
            cand_pfn.as_deref(),
        ) {
            return Some((cand.hwnd, cand.pid, cand.class_name));
        }
    }
    None
}

fn fail_restart(app: &AppHandle, hwnd: Hwnd, error: &str) {
    crate::diagnostics::record("restart-error", error);
    let job = lock(app).restarts.get(&hwnd).cloned();
    let Some(job) = job else {
        return;
    };
    lock(app)
        .live
        .cancel_pending_launch(&job.exe, job.package_family.as_deref());
    // Re-enter the app's own show path, including when a partially ended Electron
    // process tree still holds its single-instance mutex. Never externally ShowWindow.
    let recovery = relaunch::recover_app(&job.exe, job.aumid.as_deref());
    let mut session = lock(app);
    if let Some(job) = session.restarts.get_mut(&hwnd) {
        job.error = Some("Couldn't restart app.".into());
        job.phase_changed_at = Instant::now();
        match recovery {
            Ok(pid) => {
                crate::diagnostics::record("restart-recovery-launched", &format!("pid={pid}"));
                job.phase = relaunch::RestartPhase::Recovering;
            }
            Err(e) => {
                crate::diagnostics::record("restart-recovery-error", &e);
                job.phase = relaunch::RestartPhase::Failed;
                job.error = Some("Couldn't reopen app.".into());
            }
        }
    }
}

fn tick_restarts(app: &AppHandle, tracker: &mut remember::Tracker) {
    let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
    if crate::diagnostics::is_closing() {
        return;
    }
    let keys: Vec<Hwnd> = lock(app).restarts.keys().copied().collect();
    if keys.is_empty() {
        return;
    }
    let mut needs_refresh = false;
    for old_hwnd in keys {
        let snapshot = lock(app).restarts.get(&old_hwnd).cloned();
        let Some(job) = snapshot else {
            continue;
        };
        if job.phase == relaunch::RestartPhase::Failed {
            // Cancelled jobs have no card to dismiss; do not leave an invisible
            // auto-pin suppression entry behind if normal recovery also failed.
            if job.cancelled {
                lock(app).restarts.remove(&old_hwnd);
                needs_refresh = true;
            }
            continue;
        }
        let alive = if job.phase == relaunch::RestartPhase::Closing {
            let mut instance = job.instance.clone();
            if let Err(e) = instance.refresh() {
                fail_restart(app, old_hwnd, &e);
                needs_refresh = true;
                continue;
            }
            let alive = instance.is_alive();
            if let Some(live_job) = lock(app).restarts.get_mut(&old_hwnd) {
                live_job.instance = instance;
            }
            alive
        } else {
            false
        };
        // A succession of splash/recreated HWNDs must not keep resetting the
        // settle timer forever. Enforce the overall discovery deadline first.
        if job.phase == relaunch::RestartPhase::Relaunching
            && job.phase_changed_at.elapsed() >= relaunch::RELAUNCH_WINDOW_TIMEOUT
        {
            fail_restart(app, old_hwnd, "Couldn't find a stable restarted window.");
            needs_refresh = true;
            continue;
        }
        if job.phase == relaunch::RestartPhase::Recovering
            && let Some((hwnd, pid, class)) = find_restarted_window(&job, &HashSet::new())
        {
            tracker.mark_seen(hwnd, pid, class);
            if let Some(job) = lock(app).restarts.get_mut(&old_hwnd) {
                job.phase = relaunch::RestartPhase::Failed;
            }
            if job.cancelled {
                lock(app).restarts.remove(&old_hwnd);
            }
            crate::diagnostics::record(
                "restart-recovered-window",
                &format!("pid={pid} hwnd={hwnd}"),
            );
            needs_refresh = true;
            continue;
        }
        if job.phase == relaunch::RestartPhase::Relaunching {
            let pinned_hwnds: HashSet<Hwnd> = lock(app)
                .board
                .pins()
                .iter()
                .map(|p| p.saved.hwnd)
                .collect();
            if let Some((new_hwnd, new_pid, new_class)) = find_restarted_window(&job, &pinned_hwnds)
            {
                let now = Instant::now();
                let settled = {
                    let mut session = lock(app);
                    if let Some(live_job) = session.restarts.get_mut(&old_hwnd) {
                        match live_job.discovered {
                            Some((seen_hwnd, first_seen)) if seen_hwnd == new_hwnd => {
                                now.saturating_duration_since(first_seen)
                                    >= relaunch::RELAUNCH_SETTLE
                            }
                            _ => {
                                crate::diagnostics::record(
                                    "restart-window-found",
                                    &format!("pid={new_pid} hwnd={new_hwnd}"),
                                );
                                live_job.discovered = Some((new_hwnd, now));
                                false
                            }
                        }
                    } else {
                        false
                    }
                };
                if settled {
                    let result = {
                        let mut session = lock(app);
                        repin_restart(&mut session.board, new_hwnd, job.effect)
                    };
                    if let Err(e) = result {
                        fail_restart(app, old_hwnd, &e);
                    } else {
                        let mut session = lock(app);
                        session
                            .live
                            .record_pid(new_pid, relaunch::process_creation_time(new_pid));
                        session.restarts.remove(&old_hwnd);
                        tracker.mark_seen(new_hwnd, new_pid, new_class);
                        crate::diagnostics::record("restart-repinned", &format!("hwnd={new_hwnd}"));
                    }
                    needs_refresh = true;
                }
                continue;
            }
        }
        let action = {
            let mut session = lock(app);
            let Some(live_job) = session.restarts.get_mut(&old_hwnd) else {
                continue;
            };
            live_job.advance(alive, Instant::now())
        };
        match action {
            relaunch::TickAction::Wait => {}
            relaunch::TickAction::EndApp => {
                crate::diagnostics::record(
                    "restart-still-alive",
                    "ending app instance after grace",
                );
                let result = lock(app)
                    .restarts
                    .get_mut(&old_hwnd)
                    .map(|j| j.instance.end())
                    .unwrap_or(Ok(()));
                needs_refresh = true;
                match result {
                    Ok(()) => {
                        crate::diagnostics::record("restart-ended", "app instance exited");
                        if let Err(e) = launch_restart_job(app, old_hwnd) {
                            fail_restart(app, old_hwnd, &e);
                        }
                    }
                    Err(e) => fail_restart(app, old_hwnd, &e),
                }
            }
            relaunch::TickAction::ReadyToRelaunch => {
                crate::diagnostics::record("restart-closed", "app instance exited during grace");
                needs_refresh = true;
                if let Err(e) = launch_restart_job(app, old_hwnd) {
                    fail_restart(app, old_hwnd, &e);
                }
            }
            relaunch::TickAction::TimedOutRelaunch => {
                fail_restart(app, old_hwnd, "Couldn't find the restarted window.");
                needs_refresh = true;
            }
            relaunch::TickAction::TimedOutRecovery => {
                crate::diagnostics::record(
                    "restart-recovery-error",
                    "normal launcher did not show a main window",
                );
                if let Some(job) = lock(app).restarts.get_mut(&old_hwnd) {
                    job.phase = relaunch::RestartPhase::Failed;
                    job.error = Some("Couldn't reopen app.".into());
                }
                needs_refresh = true;
            }
        }
    }
    if needs_refresh {
        refresh(app);
    }
}

pub(crate) fn repin_restart(
    board: &mut Pins,
    hwnd: Hwnd,
    effect: crate::core::Effect,
) -> Result<()> {
    board.pin_with_effect(hwnd, effect)?;
    if let Err(e) = board.set_off_record(hwnd, true) {
        let _ = board.unpin(hwnd);
        return Err(e);
    }
    Ok(())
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
    let cand_pfn = relaunch::process_aumid(cand.pid)
        .as_deref()
        .and_then(relaunch::package_family_from_aumid)
        .map(ToString::to_string)
        .or_else(|| relaunch::package_family_from_exe(&exe));
    let rule = {
        let mut session = lock(app);
        if session.restarts.values().any(|job| {
            relaunch::app_matches_target(
                &job.exe,
                job.package_family.as_deref(),
                &exe,
                cand_pfn.as_deref(),
            )
        }) {
            return;
        }
        session.live.claim_if_pending(
            &exe,
            cand_pfn.as_deref(),
            cand.pid,
            relaunch::process_creation_time(cand.pid),
            Instant::now(),
        );
        session.board.settings.rule_for(&exe).cloned()
    };
    let Some(rule) = rule else {
        return;
    };
    tracker.mark_seen(cand.hwnd, cand.pid, cand.class_name);
    if let Err(e) = change(app, |b| b.pin_remembered(cand.hwnd, &rule)) {
        warn(app, &e);
    }
}

pub fn request_exit(app: &AppHandle, reason: &'static str, code: i32) {
    crate::diagnostics::expect_exit(reason);
    crate::diagnostics::begin_shutdown();
    // AppHandle::exit itself calls process::exit if its event proxy is gone.
    // Restore before requesting it, rather than depending solely on RunEvent.
    restore_on_exit(app);
    app.exit(code);
}

pub fn exit(app: &AppHandle) {
    restore_on_exit(app);
    let _ = app.global_shortcut().unregister_all();
    if app.try_state::<State>().is_some() {
        let watcher = lock(app).watcher.take();
        drop(watcher);
    }
}

/// Restore synchronously before Tao's WM_ENDSESSION calls process::exit.
/// Do not join threads or show dialogs while Windows is ending the session.
pub fn restore_on_exit(app: &AppHandle) {
    crate::diagnostics::begin_shutdown();
    if app.try_state::<State>().is_some() {
        let _operation = RESTART_OPERATIONS.lock().unwrap_or_else(|e| e.into_inner());
        let jobs = std::mem::take(&mut lock(app).restarts);
        for job in jobs
            .values()
            .filter(|j| j.phase != relaunch::RestartPhase::Failed)
        {
            match relaunch::recover_app(&job.exe, job.aumid.as_deref()) {
                Ok(pid) => crate::diagnostics::record(
                    "restart-exit-recovery-launched",
                    &format!("pid={pid}"),
                ),
                Err(e) => crate::diagnostics::record("restart-exit-recovery-error", &e),
            }
        }
        crate::diagnostics::record("restore-begin", "exit");
        if let Err(e) = lock(app).board.unpin_all() {
            crate::diagnostics::fatal(&e);
            crate::diagnostics::record("restore-incomplete", "journal retained for next launch");
        } else {
            crate::diagnostics::record("restore-complete", "journal drained");
        }
    }
}

pub fn session_end(app: &AppHandle) {
    crate::diagnostics::begin_shutdown();
    // Windows may deliver this inside a Win32 call made with Session locked.
    // Waiting for that same lock here would deadlock. Stop new mutations now,
    // restore immediately when possible and queue the normal cleanup otherwise.
    if let Some(state) = app.try_state::<State>() {
        let result = try_session_restore(&state, |session| session.board.unpin_all());
        match result {
            Some(Ok(())) => {
                crate::diagnostics::record("session-restore-complete", "journal drained")
            }
            Some(Err(_)) => crate::diagnostics::record(
                "session-restore-incomplete",
                "journal retained; retry on exit",
            ),
            None => crate::diagnostics::record(
                "session-restore-deferred",
                "reentrant or busy; retry on exit",
            ),
        }
    }
    crate::diagnostics::expect_exit("WM_ENDSESSION");
    // Unlike normal requests, this can be reentrant: the nonblocking attempt
    // above must not be followed by a blocking lock before queuing the exit.
    app.exit(0);
}

fn try_session_restore<T>(
    state: &Mutex<T>,
    restore: impl FnOnce(&mut T) -> Result<()>,
) -> Option<Result<()>> {
    use std::sync::TryLockError;
    match state.try_lock() {
        Ok(mut state) => Some(restore(&mut state)),
        Err(TryLockError::Poisoned(error)) => Some(restore(&mut error.into_inner())),
        Err(TryLockError::WouldBlock) => None,
    }
}

#[test]
fn session_shutdown_defers_reentrant_lock_and_retries_after_release() {
    let pins = Mutex::new(2);
    let active_operation = pins.lock().unwrap();
    assert!(try_session_restore(&pins, |_| panic!("must not enter a locked session")).is_none());
    drop(active_operation);
    assert_eq!(
        try_session_restore(&pins, |pins| {
            *pins = 0;
            Ok(())
        }),
        Some(Ok(()))
    );
    assert_eq!(*pins.lock().unwrap(), 0);
}

#[test]
fn session_shutdown_retains_restore_errors_and_recovers_poison() {
    let pins = Mutex::new(2);
    let _ = std::panic::catch_unwind(|| {
        let _guard = pins.lock().unwrap();
        panic!("fixture");
    });
    assert_eq!(
        try_session_restore(&pins, |_| Err("restore failed".into())),
        Some(Err("restore failed".into()))
    );
    assert_eq!(
        try_session_restore(&pins, |pins| {
            assert_eq!(*pins, 2);
            *pins = 0;
            Ok(())
        }),
        Some(Ok(()))
    );
}
