use super::{app_name, lock, menu, refresh};
use std::{
    hash::{BuildHasher, RandomState},
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{
    AppHandle, Manager,
    menu::{Menu, MenuItem},
};
use tauri_plugin_updater::UpdaterExt;

pub(crate) mod card;

const INTERVAL: Duration = Duration::from_secs(12 * 60 * 60);
const JITTER_SECONDS: u64 = 15 * 60;
const FEEDBACK: Duration = Duration::from_secs(10);

fn interval(sample: u64) -> Duration {
    INTERVAL - Duration::from_secs(JITTER_SECONDS)
        + Duration::from_secs(sample % (2 * JITTER_SECONDS + 1))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Idle,
    Background,
    Manual,
    Feedback { until: Instant, success: bool },
    Ready,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Idle | Self::Background => "Check for updates",
            Self::Manual => "Checking for updates…",
            Self::Feedback { success: true, .. } => "Up to date",
            Self::Feedback { success: false, .. } => "Couldn’t check for updates",
            Self::Ready => "Update and restart",
        }
    }
}

struct Schedule {
    next: Instant,
    status: Status,
}

impl Schedule {
    fn new(now: Instant) -> Self {
        Self {
            next: now,
            status: Status::Idle,
        }
    }

    // Called under one lock for the launch, background tick and menu paths.
    // A click during a quiet check only requests feedback from that same check.
    fn begin(&mut self, now: Instant, manual: bool) -> bool {
        match self.status {
            Status::Idle if manual || now >= self.next => {
                self.status = if manual {
                    Status::Manual
                } else {
                    Status::Background
                };
                return true;
            }
            Status::Background if manual => self.status = Status::Manual,
            Status::Feedback { until, .. } if now >= until => self.status = Status::Idle,
            _ => {}
        }
        false
    }

    fn finish(&mut self, now: Instant, sample: u64, result: tauri_plugin_updater::Result<bool>) {
        self.next = now + interval(sample);
        self.status = match result {
            Ok(true) => Status::Ready,
            _ if self.status == Status::Manual => Status::Feedback {
                until: now + FEEDBACK,
                success: result.is_ok(),
            },
            _ => Status::Idle,
        };
    }
}

type Scheduler = Mutex<Schedule>;

fn enabled(debug: bool, disabled: bool, config: Option<&serde_json::Value>) -> bool {
    !debug
        && !disabled
        && config.is_some_and(|value| {
            value["active"] != false
                && value["endpoints"]
                    .as_array()
                    .is_some_and(|urls| !urls.is_empty())
        })
}

pub(super) fn setup(app: &AppHandle) {
    let disabled = std::env::var("PINGLEAM_DISABLE_UPDATER").as_deref() == Ok("1");
    if !enabled(
        cfg!(debug_assertions),
        disabled,
        app.config().plugins.0.get("updater"),
    ) {
        return;
    }
    if app
        .plugin(tauri_plugin_updater::Builder::new().build())
        .is_ok()
    {
        app.manage(Scheduler::new(Schedule::new(Instant::now())));
    }
}

pub(super) fn append_item(app: &AppHandle, menu: &Menu<tauri::Wry>) -> tauri::Result<()> {
    if let Some(schedule) = app.try_state::<Scheduler>() {
        let status = schedule.lock().unwrap_or_else(|e| e.into_inner()).status;
        if status == Status::Ready {
            return card::append_items(app, menu);
        }
        let enabled = !matches!(status, Status::Manual | Status::Feedback { .. });
        menu.append(&MenuItem::with_id(
            app,
            "check-updates",
            status.label(),
            enabled,
            None::<&str>,
        )?)?;
    }
    Ok(())
}

// Never route network results through the modal warning or pin-error paths.
fn display(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id("main") else {
            return;
        };
        let status = handle
            .state::<Scheduler>()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .status;
        let name = app_name(&handle);
        let tooltip = match status {
            Status::Idle | Status::Background => name.to_string(),
            Status::Ready => format!("{name} · {}", card::tray_label(&handle)),
            _ => format!("{name} · {}", status.label()),
        };
        let _ = tray.set_tooltip(Some(tooltip));
        let rows = lock(&handle).rows();
        let _ = menu(&handle, &rows).and_then(|m| tray.set_menu(Some(m)));
    });
}

pub(super) fn check(app: &AppHandle, manual: bool) {
    let Some(schedule) = app.try_state::<Scheduler>() else {
        return;
    };
    let mut state = schedule.lock().unwrap_or_else(|e| e.into_inner());
    let previous = state.status;
    let start = state.begin(Instant::now(), manual);
    let changed = previous != state.status;
    drop(state);
    if changed && (manual || !start) {
        display(app);
    }
    if start {
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let result = fetch(&handle).await;
            let now = Instant::now();
            let schedule = handle.state::<Scheduler>();
            let mut state = schedule.lock().unwrap_or_else(|e| e.into_inner());
            state.finish(now, RandomState::new().hash_one(now), result);
            let visible = state.status != Status::Idle;
            drop(state);
            if visible {
                display(&handle);
            }
        });
    }
}

async fn fetch(app: &AppHandle) -> tauri_plugin_updater::Result<bool> {
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(60))
        .build()?;
    let Some(update) = updater.check().await? else {
        return Ok(false);
    };
    Ok(card::offer(app, update))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn disabled_or_unconfigured_builds_have_no_scheduler() {
        let config = json!({"endpoints": ["https://example.invalid/latest.json"]});
        assert!(enabled(false, false, Some(&config)));
        assert!(!enabled(true, false, Some(&config)));
        assert!(!enabled(false, true, Some(&config)));
        assert!(!enabled(false, false, None));
        assert!(!enabled(false, false, Some(&json!({"endpoints": []}))));
        assert!(!enabled(
            false,
            false,
            Some(&json!({"active": false, "endpoints": ["x"]}))
        ));
    }

    #[test]
    fn launch_then_jittered_checks_without_catch_up_bursts() {
        let now = Instant::now();
        let mut s = Schedule::new(now);
        assert!(s.begin(now, false));
        assert_eq!(s.status.label(), "Check for updates");
        assert!(!s.begin(now + INTERVAL, false));
        s.finish(now + INTERVAL, 0, Ok(false));
        assert_eq!(s.status, Status::Idle);
        assert_eq!(s.next, now + INTERVAL * 2 - Duration::from_secs(900));
        assert!(!s.begin(s.next - Duration::from_secs(1), false));
        let wake = s.next + INTERVAL * 3;
        assert!(s.begin(wake, false));
        s.finish(wake, 1800, Err(std::io::Error::other("offline").into()));
        assert_eq!(s.next, wake + INTERVAL + Duration::from_secs(900));
        assert_eq!(s.status, Status::Idle);
        assert!(!s.begin(wake, false));
        assert!(s.begin(s.next, false));
    }

    #[test]
    fn click_joins_background_check_and_feedback_expires() {
        let now = Instant::now();
        let mut s = Schedule::new(now);
        assert!(s.begin(now, false));
        assert!(!s.begin(now, true));
        assert_eq!(s.status, Status::Manual);
        assert!(!s.begin(now, true));
        s.finish(now, 900, Ok(false));
        assert_eq!(s.status.label(), "Up to date");
        assert!(!s.begin(now + FEEDBACK, false));
        assert_eq!(s.status, Status::Idle);
        assert!(s.begin(now + FEEDBACK, true));
        s.finish(
            now + FEEDBACK,
            1,
            Err(std::io::Error::other("offline").into()),
        );
        assert_eq!(s.status.label(), "Couldn’t check for updates");
        assert!(!s.begin(now + FEEDBACK * 2, false));
        assert_eq!(s.status, Status::Idle);
    }

    #[test]
    fn offered_version_stays_in_tray_without_repeated_downloads() {
        let now = Instant::now();
        let mut s = Schedule::new(now);
        assert!(s.begin(now, true));
        s.finish(now, u64::MAX, Ok(true));
        assert!(!s.begin(now + INTERVAL * 2, false));
        assert!(!s.begin(now + INTERVAL * 2, true));
        assert_eq!(s.status.label(), "Update and restart");
    }
}
