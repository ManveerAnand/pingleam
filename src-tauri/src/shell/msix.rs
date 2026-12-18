use super::{Result, refresh, warn};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};
use windows::{
    ApplicationModel::{StartupTask, StartupTaskState as State},
    Storage::ApplicationData,
    core::h,
};

// Keep the journal and its atomic replacement in the same package-local folder.
pub(super) fn local_state() -> Result<PathBuf> {
    ApplicationData::Current()
        .and_then(|data| data.LocalFolder())
        .and_then(|folder| folder.Path())
        .map(|path| path.to_os_string().into())
        .map_err(|e| format!("Cannot open PinGleam package data: {e}"))
}

pub(super) fn load_startup_task(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let task = async { StartupTask::GetAsync(h!("PinGleamStartup"))?.await };
        match task.await {
            Ok(task) => {
                app.manage(task);
                refresh(&app);
            }
            Err(e) => eprintln!("Cannot access Start with Windows: {e}"),
        }
    });
}

fn menu_state(state: State) -> (bool, bool) {
    // Task Manager and policy take precedence over an in-app choice.
    let editable = matches!(state, State::Disabled | State::Enabled);
    let checked = matches!(state, State::Enabled | State::EnabledByPolicy);
    (editable, checked)
}

pub(super) fn startup_status(app: &AppHandle) -> (bool, bool) {
    app.try_state::<StartupTask>()
        .and_then(|task| task.State().ok())
        .map(menu_state)
        .unwrap_or_default()
}

pub(super) fn toggle_autostart(app: &AppHandle) -> Result<()> {
    // Begin the request on the menu thread, but never block its message pump.
    let task = app.state::<StartupTask>();
    let request = task.State().and_then(|state| match state {
        State::Disabled => task.RequestEnableAsync().map(Some),
        State::Enabled => task.Disable().map(|()| None),
        _ => Ok(None),
    });
    match request {
        Ok(Some(operation)) => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let result = operation.await;
                refresh(&app);
                if let Err(e) = result {
                    warn(&app, &e.to_string());
                }
            });
            Ok(())
        }
        result => {
            refresh(app);
            result.map(|_| ()).map_err(|e| e.to_string())
        }
    }
}

#[test]
fn respects_startup_controls_in_windows() {
    assert_eq!(menu_state(State::Disabled), (true, false));
    assert_eq!(menu_state(State::Enabled), (true, true));
    assert_eq!(menu_state(State::DisabledByUser), (false, false));
    assert_eq!(menu_state(State::DisabledByPolicy), (false, false));
    assert_eq!(menu_state(State::EnabledByPolicy), (false, true));
}
