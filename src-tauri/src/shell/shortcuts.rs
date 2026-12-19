//! Global shortcuts stay reserved while recording. Windows consumes registered
//! combinations, so forward those presses to the recorder instead of firing actions.
use super::{action, end_peek_mode, lock, start_peek_mode, warn};
use crate::{
    core::{Hotkeys, Result, Settings},
    win,
};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, Window};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutEvent, ShortcutState,
};

type Bindings = Vec<(Shortcut, &'static str)>;

pub(super) struct Shortcuts {
    active: Bindings,
    recording: Option<Instant>,
}

fn parse(raw: &str) -> Result<Shortcut> {
    // The plugin calls the Windows modifier Super.
    let normalized = raw
        .split('+')
        .map(|s| match s.trim() {
            key if key.eq_ignore_ascii_case("win") => "Super",
            key if key.eq_ignore_ascii_case("del") => "Delete",
            key => key,
        })
        .collect::<Vec<_>>()
        .join("+");
    let key: Shortcut = normalized
        .parse()
        .map_err(|_| "Choose a key with Ctrl, Alt or Win")?;
    // The Windows backend maps these pairs to the same virtual key.
    let key = match key.key {
        Code::NumpadEnter => Shortcut::new(Some(key.mods), Code::Enter),
        Code::MediaPause => Shortcut::new(Some(key.mods), Code::Pause),
        Code::NumpadEqual => return Err("Choose another key".into()), // plugin maps this to E
        _ => key,
    };
    let ctrl = key.mods.contains(Modifiers::CONTROL);
    let alt = key.mods.contains(Modifiers::ALT);
    let win = key.mods.contains(Modifiers::SUPER);
    if !(ctrl || alt || win) {
        return Err("Add Ctrl, Alt or Win".into());
    }
    if (win && key.key == Code::KeyL)
        || (ctrl && alt && key.key == Code::Delete)
        || (alt && matches!(key.key, Code::F4 | Code::Tab | Code::Escape))
        || (ctrl && key.key == Code::Escape)
    {
        return Err("Reserved by Windows".into());
    }
    Ok(key)
}

fn bindings(keys: &Hotkeys) -> Result<Bindings> {
    if keys.unpin_all.trim().is_empty() {
        return Err("Unpin all needs a shortcut".into());
    }
    // Reserve the escape hatch first. Do not enable pinning without it.
    let mut active = Bindings::new();
    for (raw, name) in [
        (&keys.unpin_all, "all"),
        (&keys.pin, "hotpin"),
        (&keys.unpin, "unpin"),
        (&keys.increase, "up"),
        (&keys.decrease, "down"),
        (&keys.toggle, "toggle"),
        (&keys.picker, "pick"),
        (&keys.peek, "peek"),
    ] {
        if raw.is_empty() {
            continue;
        }
        let key = parse(raw)?;
        if active.iter().any(|(other, _)| *other == key) {
            return Err("Already used by another shortcut".into());
        }
        active.push((key, name));
    }
    Ok(active)
}

fn dispatch(app: &AppHandle, key: &Shortcut, event: ShortcutEvent) {
    crate::diagnostics::callback("global-shortcut", || (), || dispatch_inner(app, key, event));
}

fn dispatch_inner(app: &AppHandle, key: &Shortcut, event: ShortcutEvent) {
    let (name, recording) = {
        let session = lock(app);
        let Some(&(_, name)) = session.shortcuts.active.iter().find(|(k, _)| k == key) else {
            return;
        };
        (name, session.shortcuts.recording.is_some())
    };
    let result = match event.state {
        ShortcutState::Pressed if recording => {
            let _ = app.emit_to("main", "shortcut-recorded", key.to_string());
            return;
        }
        ShortcutState::Pressed if name == "peek" => start_peek_mode(app, win::code_to_vk(key.key)),
        ShortcutState::Pressed => action(app, name, None),
        ShortcutState::Released if name == "peek" => {
            #[cfg(debug_assertions)]
            if win::smoke_peek_hold() {
                return;
            }
            end_peek_mode(app, None)
        }
        _ => return,
    };
    if let Err(e) = result {
        warn(app, &e);
    }
}

// Keep the previous bindings until every new registration and the atomic save
// succeed. A reset can swap actions without ever releasing a shared key.
fn transition(
    old: &Bindings,
    next: &Bindings,
    mut register: impl FnMut(Shortcut) -> Result<()>,
    mut unregister: impl FnMut(Shortcut),
    commit: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let mut staged = Vec::new();
    let result = next
        .iter()
        .try_for_each(|&(key, _)| {
            if !old.iter().any(|(k, _)| *k == key) {
                register(key)?;
                staged.push(key);
            }
            Ok(())
        })
        .and_then(|()| commit());
    if result.is_err() {
        for key in staged {
            unregister(key);
        }
    } else {
        for &(key, _) in old {
            if !next.iter().any(|(k, _)| *k == key) {
                unregister(key);
            }
        }
    }
    result
}

fn update(
    app: &AppHandle,
    old: &Bindings,
    next: &Bindings,
    commit: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let manager = app.global_shortcut();
    transition(
        old,
        next,
        |key| {
            manager.on_shortcut(key, dispatch).map_err(|err| {
                if err.to_string().contains("already registered") {
                    "In use by another app".into()
                } else {
                    "Cannot register this shortcut".into()
                }
            })
        },
        |key| {
            if let Err(err) = manager.unregister(key) {
                warn(app, &err.to_string());
            }
        },
        commit,
    )
}

pub(super) fn install(app: &AppHandle, keys: &Hotkeys) -> Result<Shortcuts> {
    let active = bindings(keys)?;
    update(app, &Vec::new(), &active, || Ok(()))
        .map_err(|e| format!("Cannot register shortcuts. {e}. Check settings.json."))?;
    Ok(Shortcuts {
        active,
        recording: None,
    })
}

#[tauri::command]
pub fn get_hotkeys(app: AppHandle) -> serde_json::Value {
    let keys = &lock(&app).board.settings.hotkeys;
    serde_json::json!({
        "pin": keys.pin, "unpin": keys.unpin, "opacityUp": keys.increase,
        "opacityDown": keys.decrease, "clickThrough": keys.toggle,
        "unpinAll": keys.unpin_all, "picker": keys.picker, "peek": keys.peek,
        "defaults": Settings::default().hotkeys
    })
}

// Synchronous commands and the smoke hook run on the main thread. Never hold
// the session mutex across a call to the global shortcut manager.
fn apply(app: AppHandle, keys: Hotkeys) -> Result<serde_json::Value> {
    let next = bindings(&keys)?;
    let old = lock(&app).shortcuts.active.clone();
    update(&app, &old, &next, || {
        let mut session = lock(&app);
        session.board.save_hotkeys(keys)?;
        session.shortcuts.active.clone_from(&next);
        Ok(())
    })?;
    let payload = get_hotkeys(app.clone());
    let _ = app.emit("hotkeys-changed", &payload);
    Ok(payload)
}

#[tauri::command]
pub fn set_hotkey(
    app: AppHandle,
    action: String,
    accelerator: Option<String>,
) -> Result<serde_json::Value> {
    let mut keys = lock(&app).board.settings.hotkeys.clone();
    let field = match action.as_str() {
        "pin" => &mut keys.pin,
        "unpin" => &mut keys.unpin,
        "increase" | "opacityUp" => &mut keys.increase,
        "decrease" | "opacityDown" => &mut keys.decrease,
        "toggle" | "clickThrough" => &mut keys.toggle,
        "unpinAll" => &mut keys.unpin_all,
        "picker" => &mut keys.picker,
        "peek" => &mut keys.peek,
        _ => return Err("Unknown shortcut".into()),
    };
    // An already-registered key arrives from the plugin using its own
    // spelling (e.g. shift+control+alt+KeyP). Preserve the displayed value.
    if let Some(raw) = &accelerator
        && let Ok(key) = parse(field)
        && parse(raw)? == key
    {
        return Ok(get_hotkeys(app));
    }
    *field = accelerator.unwrap_or_default();
    apply(app, keys)
}

#[tauri::command]
pub fn reset_hotkeys(app: AppHandle) -> Result<serde_json::Value> {
    apply(app, Settings::default().hotkeys)
}

#[tauri::command]
pub fn pause_hotkeys(window: Window) -> Result<()> {
    if window.label() != "main"
        || !window
            .hwnd()
            .is_ok_and(|hwnd| hwnd.0 as usize == win::foreground())
    {
        return Err("Focus the board to record".into());
    }
    lock(window.app_handle()).shortcuts.recording = Some(Instant::now());
    Ok(())
}

#[tauri::command]
pub fn resume_hotkeys(app: AppHandle) {
    lock(&app).shortcuts.recording = None;
}

pub fn cancel_recorder(app: &AppHandle) {
    if app.try_state::<super::State>().is_some() && lock(app).shortcuts.recording.take().is_some() {
        let _ = app.emit_to("main", "recorder-ended", ());
    }
}

// Also recover from a lost WebView blur or an unresponsive renderer.
pub(super) fn check_recorder(app: &AppHandle, main_id: usize) {
    let mut session = lock(app);
    if let Some(start) = session.shortcuts.recording
        && (start.elapsed() >= Duration::from_secs(60)
            || win::foreground() != main_id
            || !win::visible(main_id))
    {
        session.shortcuts.recording = None;
        drop(session);
        let _ = app.emit_to("main", "recorder-ended", ());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_modifiers_reserved_keys_and_aliases() {
        for bad in [
            "",
            "P",
            "Shift+P",
            "Ctrl",
            "Ctrl+Shift",
            "Alt+Q+W",
            "Win+L",
            "Super+KeyL",
            "Ctrl+Alt+Del",
            "alt+control+Delete",
            "Alt+F4",
            "Alt+Tab",
            "Ctrl+Esc",
            "Ctrl+Shift+Escape",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert_eq!(parse("Win+Shift+9"), parse("shift+super+Digit9"));
        for good in [
            "Ctrl+K",
            "Alt+F8",
            "Win+Shift+9",
            "Ctrl+Alt+Shift+Backspace",
        ] {
            assert!(parse(good).is_ok(), "{good}");
        }
    }

    #[test]
    fn duplicates_and_empty_escape_hatch_are_rejected() {
        let mut keys = Settings::default().hotkeys;
        keys.pin = "Shift+Control+Alt+KeyU".into();
        assert!(bindings(&keys).is_err());
        keys.pin.clear();
        let active = bindings(&keys).unwrap();
        assert_eq!(active.len(), 7);
        assert_eq!(active[0].1, "all");
        keys.unpin_all.clear();
        assert!(bindings(&keys).is_err());
    }

    #[test]
    fn disabled_and_custom_keys_roundtrip_with_legacy_defaults() {
        let mut json = serde_json::to_value(Settings::default()).unwrap();
        let keys = json["hotkeys"].as_object_mut().unwrap();
        keys.remove("peek");
        keys.remove("picker");
        keys.insert("pin".into(), "Win+Shift+9".into());
        keys.insert("toggle".into(), "".into());
        let loaded: Settings = serde_json::from_value(json).unwrap();
        let roundtrip: Settings =
            serde_json::from_str(&serde_json::to_string(&loaded).unwrap()).unwrap();
        assert_eq!(roundtrip.hotkeys.pin, "Win+Shift+9");
        assert!(roundtrip.hotkeys.toggle.is_empty());
        assert_eq!(roundtrip.hotkeys.picker, Settings::default().hotkeys.picker);
        assert_eq!(roundtrip.hotkeys.peek, Settings::default().hotkeys.peek);
        assert_eq!(bindings(&roundtrip.hotkeys).unwrap().len(), 7);
    }

    #[test]
    fn rejected_registration_or_save_keeps_old_bindings_live() {
        use std::{cell::RefCell, collections::HashSet};
        let mut keys = Settings::default().hotkeys;
        let old = bindings(&keys).unwrap();
        keys.unpin_all = "Ctrl+F8".into();
        keys.pin = "Ctrl+F9".into();
        let next = bindings(&keys).unwrap();
        let original: HashSet<_> = old.iter().map(|b| b.0).collect();
        for busy in [true, false] {
            let live = RefCell::new(original.clone());
            let result = transition(
                &old,
                &next,
                |key| {
                    if busy && key == parse("Ctrl+F9").unwrap() {
                        return Err("In use by another app".into());
                    }
                    assert!(live.borrow_mut().insert(key));
                    Ok(())
                },
                |key| {
                    assert!(live.borrow_mut().remove(&key));
                },
                || {
                    assert!(!busy);
                    Err("disk full".into())
                },
            );
            assert!(result.is_err());
            assert_eq!(live.into_inner(), original);
        }
    }
}
