use super::{display, lock, refresh};
use crate::{panel, picker, win};
use serde::Serialize;
use std::{fs, path::PathBuf, sync::Mutex, time::Duration};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    Window,
    menu::{Menu, MenuItem},
};
use tauri_plugin_updater::Update;
use windows::Win32::UI::WindowsAndMessaging::*;

const WIDTH: f64 = 340.;
const HEIGHT: u32 = 168;
const MAX_NOTE_LINES: usize = 3;

#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[serde(rename_all = "lowercase", tag = "phase")]
enum Phase {
    Ready,
    Downloading { percent: Option<u8> },
    Restarting,
    Error { message: String },
}

struct Offer {
    update: Update,
    marker: PathBuf,
    state: Mutex<Card>,
}

#[derive(Clone, Serialize)]
pub struct Card {
    version: String,
    notes: String,
    #[serde(flatten)]
    phase: Phase,
    #[serde(skip)]
    loaded: bool,
    #[serde(skip)]
    pending: bool,
    #[serde(skip)]
    visible: bool,
}

impl Card {
    fn new(version: String, raw_notes: &str, last: Option<&str>) -> Self {
        let seen = last.map(str::trim) == Some(version.as_str());
        Self {
            pending: !seen,
            version,
            notes: format_notes(raw_notes),
            phase: Phase::Ready,
            loaded: false,
            visible: false,
        }
    }

    fn should_show(&self, picking: bool) -> bool {
        self.pending && self.loaded && !picking
    }

    fn busy(&self) -> bool {
        matches!(self.phase, Phase::Downloading { .. } | Phase::Restarting)
    }

    fn tray_label(&self) -> String {
        match self.phase {
            Phase::Downloading { .. } => "Downloading update…".into(),
            Phase::Restarting => "Restarting…".into(),
            _ => format!("Update and restart ({})", self.version),
        }
    }
}

fn download_percent(received: u64, total: Option<u64>) -> Option<u8> {
    total
        .filter(|n| *n > 0)
        .map(|n| (received.saturating_mul(100) / n).min(100) as u8)
}

fn is_horizontal_rule(line: &str) -> bool {
    let trimmed = line.trim();
    let mut chars = trimmed.chars().filter(|c| !c.is_whitespace());
    let Some(first) = chars.next() else {
        return false;
    };
    matches!(first, '-' | '*' | '_') && chars.clone().all(|c| c == first) && chars.count() >= 2
}

fn is_reference_def(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('[') else {
        return false;
    };
    let Some((label, after)) = rest.split_once("]:") else {
        return false;
    };
    !label.is_empty() && after.trim_start().starts_with("http")
}

fn strip_list_prefix(mut line: &str) -> &str {
    loop {
        line = line.trim_start();
        if let Some(rest) = line.strip_prefix('>') {
            line = rest;
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| line.strip_prefix("+ "))
        {
            line = rest.trim_start();
            for box_prefix in ["[ ] ", "[x] ", "[X] "] {
                if let Some(after) = line.strip_prefix(box_prefix) {
                    line = after;
                    break;
                }
            }
            continue;
        }
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        if digits > 0 {
            let after = &line[digits..];
            if let Some(rest) = after
                .strip_prefix(". ")
                .or_else(|| after.strip_prefix(") "))
            {
                line = rest;
                continue;
            }
        }
        return line;
    }
}

fn strip_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let is_image = bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[';
        if bytes[i] == b'[' || is_image {
            let start = if is_image { i + 2 } else { i + 1 };
            if let Some(close_bracket) = input[start..].find(']') {
                let bracket_end = start + close_bracket;
                if input[bracket_end + 1..].starts_with('(')
                    && let Some(close_paren) = input[bracket_end + 2..].find(')')
                {
                    let label = &input[start..bracket_end];
                    out.push_str(label);
                    i = bracket_end + 2 + close_paren + 1;
                    continue;
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn strip_inline_markdown(input: &str) -> String {
    let unlinked = strip_links(input);
    let mut out = String::with_capacity(unlinked.len());
    let chars: Vec<char> = unlinked.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            let next = chars[i + 1];
            if matches!(
                next,
                '\\' | '`'
                    | '*'
                    | '_'
                    | '{'
                    | '}'
                    | '['
                    | ']'
                    | '('
                    | ')'
                    | '#'
                    | '+'
                    | '-'
                    | '.'
                    | '!'
                    | '~'
            ) {
                out.push(next);
                i += 2;
                continue;
            }
        }
        if c == '`' {
            i += 1;
            continue;
        }
        if (c == '*' || c == '_' || c == '~') && i + 1 < chars.len() && chars[i + 1] == c {
            i += 2;
            continue;
        }
        if c == '*' {
            i += 1;
            continue;
        }
        if c == '_' {
            let prev_alnum = i > 0 && chars[i - 1].is_alphanumeric();
            let next_alnum = i + 1 < chars.len() && chars[i + 1].is_alphanumeric();
            if !(prev_alnum && next_alnum) {
                i += 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn format_notes(raw: &str) -> String {
    let mut body_lines = Vec::new();
    let mut heading_lines = Vec::new();
    let mut in_fence = false;

    for raw_line in raw.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence
            || trimmed.is_empty()
            || trimmed.starts_with("<!--")
            || is_horizontal_rule(trimmed)
            || is_reference_def(trimmed)
        {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('#') {
            let text = strip_inline_markdown(rest.trim_start_matches('#').trim());
            if !text.is_empty() && heading_lines.len() < MAX_NOTE_LINES {
                heading_lines.push(text);
            }
            continue;
        }
        let cleaned = strip_inline_markdown(strip_list_prefix(trimmed));
        if !cleaned.is_empty() {
            body_lines.push(cleaned);
            if body_lines.len() == MAX_NOTE_LINES {
                break;
            }
        }
    }

    let chosen = if body_lines.is_empty() {
        heading_lines
    } else {
        body_lines
    };
    chosen.join("\n")
}

pub(super) fn offer(app: &AppHandle, update: Update) -> bool {
    let Ok(dir) = app.path().app_config_dir() else {
        return false;
    };
    let marker = dir.join("update-shown");
    let card = Card::new(
        update.version.clone(),
        update.body.as_deref().unwrap_or_default(),
        fs::read_to_string(&marker).ok().as_deref(),
    );
    app.manage(Offer {
        update,
        marker,
        state: Mutex::new(card),
    });
    // WebView2 creation can deadlock inside a synchronous menu/IPC callback.
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(window) = WebviewWindowBuilder::new(
            &app,
            "update",
            WebviewUrl::App("index.html?view=update".into()),
        )
        .title("PinGleam update")
        .inner_size(WIDTH, HEIGHT as f64)
        .decorations(false)
        .shadow(true)
        .transparent(true)
        .resizable(false)
        .visible(false)
        .focused(false)
        .focusable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .build() else {
            return;
        };
        let _ = panel::watch_settings(&window);
        crate::diagnostics::watch_webview(&window);
    });
    true
}

pub(super) fn tray_label(app: &AppHandle) -> String {
    app.try_state::<Offer>()
        .map(|offer| {
            offer
                .state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .tray_label()
        })
        .unwrap_or_else(|| "Update and restart".into())
}

pub(super) fn append_items(app: &AppHandle, menu: &Menu<tauri::Wry>) -> tauri::Result<()> {
    let Some(offer) = app.try_state::<Offer>() else {
        return Ok(());
    };
    let card = offer
        .state
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    menu.append(&MenuItem::with_id(
        app,
        "update",
        card.tray_label(),
        !card.busy(),
        None::<&str>,
    )?)?;
    if card.visible && !card.busy() {
        menu.append(&MenuItem::with_id(
            app,
            "update-later",
            "Later",
            true,
            None::<&str>,
        )?)?;
    }
    Ok(())
}

pub(crate) fn place(window: &Window) -> tauri::Result<bool> {
    let app = window.app_handle();
    let rect = app
        .tray_by_id("main")
        .and_then(|tray| tray.rect().ok().flatten())
        .unwrap_or_default();
    let point = rect.position.to_physical::<f64>(1.);
    let anchor = if rect.size.to_physical::<u32>(1.).width > 0 {
        point
    } else if let Some(monitor) = window.primary_monitor()? {
        let area = monitor.work_area();
        PhysicalPosition::new(
            (area.position.x + area.size.width as i32 - 1) as f64,
            (area.position.y + area.size.height as i32 - 1) as f64,
        )
    } else {
        return Ok(false);
    };
    let content = panel::update_height(app, HEIGHT);
    panel::place_tray_panel(window, rect, anchor, WIDTH, content)?;
    Ok(true)
}

fn show(window: &WebviewWindow) -> tauri::Result<bool> {
    let app = window.app_handle();
    let hwnd = window.hwnd()?;
    win::corners(hwnd, true);
    // Fail closed. Never reveal a card without verified OS capture exclusion.
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as i32);
        let mut affinity = 0;
        if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_NOACTIVATE.0 == 0
            || SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).is_err()
            || GetWindowDisplayAffinity(hwnd, &mut affinity).is_err()
            || affinity != WDA_EXCLUDEFROMCAPTURE.0
        {
            return Ok(false);
        }
    }
    if !place(&window.as_ref().window())? || picker::active(app) {
        return Ok(false);
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let mut affinity = 0;
        if GetWindowDisplayAffinity(hwnd, &mut affinity).is_err()
            || affinity != WDA_EXCLUDEFROMCAPTURE.0
        {
            let _ = ShowWindow(hwnd, SW_HIDE);
            return Ok(false);
        }
    }
    let _ = window.emit("update-show", ());
    Ok(true)
}

pub(crate) fn resume(app: &AppHandle) {
    let Some(window) = app.get_webview_window("update") else {
        return;
    };
    let _ = app.run_on_main_thread(move || {
        let app = window.app_handle();
        let Some(offer) = app.try_state::<Offer>() else {
            return;
        };
        let card = offer
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if !card.should_show(picker::active(app)) {
            return;
        }
        let _ = window.emit("update-state", &card);
        if show(&window).unwrap_or(false) {
            let mut state = offer.state.lock().unwrap_or_else(|e| e.into_inner());
            state.pending = false;
            state.visible = true;
            drop(state);
            let _ = fs::write(&offer.marker, &card.version);
            display(app);
        }
    });
}

pub(crate) fn suspend(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("update") {
        let _ = window.hide();
        let Some(offer) = app.try_state::<Offer>() else {
            return;
        };
        let mut card = offer.state.lock().unwrap_or_else(|e| e.into_inner());
        card.pending |= card.visible && card.busy();
        card.visible = false;
        drop(card);
        display(app);
    }
}

#[tauri::command]
pub async fn update_action(window: WebviewWindow, command: String) -> Option<Card> {
    if window.label() != "update" {
        return None;
    }
    let app = window.app_handle();
    let offer = app.try_state::<Offer>()?;
    match command.as_str() {
        "init" => Some(
            offer
                .state
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone(),
        ),
        "loaded" => {
            let card = {
                let mut state = offer.state.lock().unwrap_or_else(|e| e.into_inner());
                state.loaded = true;
                state.clone()
            };
            resume(app);
            Some(card)
        }
        "install" | "later" => {
            action(app, command == "install");
            Some(
                offer
                    .state
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone(),
            )
        }
        _ => None,
    }
}

pub(crate) fn action(app: &AppHandle, install: bool) {
    let Some(offer) = app.try_state::<Offer>() else {
        return;
    };
    let mut card = offer.state.lock().unwrap_or_else(|e| e.into_inner());
    if card.busy() {
        return;
    }
    if !install {
        let version = card.version.clone();
        card.pending = false;
        card.visible = false;
        drop(card);
        let _ = fs::write(&offer.marker, version);
        if let Some(window) = app.get_webview_window("update") {
            let _ = window.hide();
        }
        display(app);
        return;
    }
    card.phase = Phase::Downloading { percent: Some(0) };
    card.pending = !card.visible;
    let payload = card.clone();
    drop(card);
    let _ = app.emit_to("update", "update-state", payload);
    resume(app);
    display(app);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let offer = app.state::<Offer>();
        let set = |phase: Phase| {
            let mut card = offer.state.lock().unwrap_or_else(|e| e.into_inner());
            if card.phase == phase && phase != (Phase::Downloading { percent: Some(0) }) {
                return;
            }
            card.phase = phase;
            let payload = card.clone();
            drop(card);
            let _ = app.emit_to("update", "update-state", payload);
        };
        set(Phase::Downloading { percent: Some(0) });
        let mut received = 0u64;
        // download verifies the installer signature AND its signed version before returning.
        let bytes = offer
            .update
            .download(
                |chunk, total| {
                    received = received.saturating_add(chunk as u64);
                    set(Phase::Downloading {
                        percent: download_percent(received, total),
                    });
                },
                || {},
            )
            .await;
        let error_message = match bytes {
            Ok(bytes) => {
                set(Phase::Restarting);
                display(&app);
                // Allow the WebView to paint before NSIS takes over and exits the process.
                let handle = app.clone();
                let update = offer.update.clone();
                tauri::async_runtime::spawn_blocking(move || -> &'static str {
                    std::thread::sleep(Duration::from_millis(500));
                    // NSIS bypasses RunEvent::Exit. Restore all pins and clear restore.json
                    // before handing off to the installer; never install over an unrestored pin.
                    let restored = {
                        let mut session = lock(&handle);
                        crate::diagnostics::begin_shutdown();
                        session.board.unpin_all()
                    };
                    refresh(&handle);
                    if restored.is_err() {
                        crate::diagnostics::cancel_exit();
                        return "Couldn’t restore pinned windows.";
                    }
                    // Successful Windows installation launches NSIS (/UPDATE /R) and exits the process.
                    crate::diagnostics::record(
                        "update-install-handoff",
                        "pins restored; invoking installer",
                    );
                    crate::diagnostics::expect_exit("update-install");
                    // The successful Windows path never returns. Block repinning
                    // until it exits; if installation fails, resume normal use.
                    let _ = update.install(bytes);
                    crate::diagnostics::cancel_exit();
                    crate::diagnostics::record(
                        "update-install-failed",
                        "installer returned unexpectedly",
                    );
                    "Couldn’t install the update."
                })
                .await
                .unwrap_or("Couldn’t install the update.")
            }
            Err(_) => "Couldn’t download the update.",
        };
        set(Phase::Error {
            message: error_message.into(),
        });
        display(&app);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_per_version_and_wait_for_picker() {
        let mut first = Card::new("0.1.1".into(), "", None);
        assert!(!first.should_show(false));
        first.loaded = true;
        assert!(!first.should_show(true));
        assert!(first.should_show(false));
        first.pending = false;
        assert!(!first.should_show(false));

        let mut restarted = Card::new("0.1.1".into(), "", Some("0.1.1\n"));
        restarted.loaded = true;
        assert!(!restarted.should_show(false));
        assert_eq!(restarted.tray_label(), "Update and restart (0.1.1)");

        let mut newer = Card::new("0.1.2".into(), "", Some(&first.version));
        newer.loaded = true;
        assert!(newer.should_show(false));
    }

    #[test]
    fn strips_markdown_and_caps_release_notes_to_three_lines() {
        let raw = "\
## [0.1.1] - 2026-12-18

### Added
- **Quiet updates:** check every 12 hours via [GitHub Releases](https://example.invalid/r).
- Added `update_card` with *Orchid* glass and ~~system toasts~~ capture exclusion.
- [x] Restores pinned_windows before restarting\\!
- Fourth bullet should not appear.
";
        assert_eq!(
            format_notes(raw),
            "Quiet updates: check every 12 hours via GitHub Releases.\n\
             Added update_card with Orchid glass and system toasts capture exclusion.\n\
             Restores pinned_windows before restarting!"
        );

        let only_headings = "# PinGleam 0.1.2\n## Bug fixes\n";
        assert_eq!(format_notes(only_headings), "PinGleam 0.1.2\nBug fixes");

        let fenced = "```sh\nignored\n```\n---\n> 1. One _short_ line\n![alt](img.png)\n[ref]: https://example.invalid\n";
        assert_eq!(format_notes(fenced), "One short line\nalt");

        assert_eq!(format_notes("   \n---\n"), "");
    }

    #[test]
    fn progress_percent_clamps_and_handles_unknown_total() {
        assert_eq!(download_percent(0, Some(100)), Some(0));
        assert_eq!(download_percent(40, Some(100)), Some(40));
        assert_eq!(download_percent(150, Some(100)), Some(100));
        assert_eq!(download_percent(40, Some(0)), None);
        assert_eq!(download_percent(40, None), None);
    }
}
