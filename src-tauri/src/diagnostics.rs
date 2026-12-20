//! Bounded local lifecycle journal. Never pass titles, content, paths or command lines.
//! Restart diagnostics may include numeric process IDs and HWNDs for lifecycle correlation.
use std::{
    backtrace::Backtrace,
    fs::{self, OpenOptions},
    io::{self, Write},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

const CAP: u64 = 1024 * 1024;
const RECORD_CAP: usize = 64 * 1024;
static LOG: OnceLock<Mutex<Journal>> = OnceLock::new();
static EXPECTED_EXIT: AtomicBool = AtomicBool::new(false);
static CLOSING: AtomicBool = AtomicBool::new(false);

pub fn begin_shutdown() {
    CLOSING.store(true, Ordering::Release);
}
pub fn is_closing() -> bool {
    CLOSING.load(Ordering::Acquire)
}

pub fn expect_exit(reason: &'static str) {
    EXPECTED_EXIT.store(true, Ordering::Release);
    record("clean-exit-request", reason);
}

#[cfg(not(feature = "store"))]
pub fn cancel_exit() {
    EXPECTED_EXIT.store(false, Ordering::Release);
    CLOSING.store(false, Ordering::Release);
}

pub fn event_loop_exit() {
    record(
        if EXPECTED_EXIT.load(Ordering::Acquire) {
            "event-loop-exit"
        } else {
            "unexpected-event-loop-exit"
        },
        "restoring before termination",
    );
}

struct Journal {
    path: PathBuf,
    cap: u64,
}

impl Journal {
    fn append(&mut self, text: &str) -> io::Result<()> {
        let mut end = text.len().min(RECORD_CAP).min(self.cap as usize);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let text = &text[..end];
        if fs::metadata(&self.path).is_ok_and(|m| m.len() + text.len() as u64 > self.cap) {
            let previous = self.path.with_file_name("pingleam.1.log");
            match fs::remove_file(&previous) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e),
            }
            fs::rename(&self.path, previous)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        file.write_all(text.as_bytes())?;
        file.flush()?;
        file.sync_data()
    }
}

pub fn init() {
    let directory = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("dev.windowtools.pingleam").join("logs"));
    // Debug smoke runs must never write the owner's log.
    #[cfg(debug_assertions)]
    let directory = std::env::var_os("WINDOW_PIN_TEST_DIR")
        .map(|p| PathBuf::from(p).join("logs"))
        .or(directory);
    if let Some(directory) = directory
        && fs::create_dir_all(&directory).is_ok()
    {
        let _ = LOG.set(Mutex::new(Journal {
            path: directory.join("pingleam.log"),
            cap: CAP,
        }));
    }
    // Do not depend on stderr: Windows GUI-subsystem applications may have no handle.
    // The hook runs before catch_unwind or the non-unwinding FFI boundary aborts.
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map(|p| format!("{}:{}:{}", basename(p.file()), p.line(), p.column()))
            .unwrap_or_else(|| "unknown".into());
        let message = panic_message(info.payload());
        let trace = private_backtrace(&Backtrace::force_capture().to_string());
        record(
            "panic",
            &format!("message={message} location={location}\n{trace}"),
        );
    }));
    record(
        "start",
        &format!(
            "version={} store={}",
            env!("CARGO_PKG_VERSION"),
            cfg!(feature = "store")
        ),
    );
}

fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or("unknown")
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    // Formatted payloads can contain a window title, URL, or filesystem path from
    // third-party errors. Keep literal panic messages; never persist dynamic data.
    if let Some(message) = payload.downcast_ref::<&str>() {
        message.replace(['\r', '\n'], " ")
    } else {
        "[formatted or non-string panic payload redacted]".into()
    }
}

fn private_backtrace(trace: &str) -> String {
    // Symbol names and source basenames suffice. Build paths can identify a user.
    trace
        .lines()
        .map(|line| {
            if let Some((_, path)) = line.trim().split_once("at ") {
                format!("             at {}", basename(path))
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn record(event: &str, detail: &str) {
    let Some(log) = LOG.get() else { return };
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let line = format!(
        "{}.{:03}Z pid={} {event} {detail}\n",
        elapsed.as_secs(),
        elapsed.subsec_millis(),
        std::process::id()
    );
    let _ = log.lock().unwrap_or_else(|e| e.into_inner()).append(&line);
}

/// Enclose application-owned callback bodies *inside* their FFI boundary.
/// This cannot catch access violations, stack overflow, or panic=abort.
pub fn callback<T>(
    name: &'static str,
    fallback: impl FnOnce() -> T,
    body: impl FnOnce() -> T,
) -> T {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(result) => result,
        Err(payload) => {
            record("callback-panic-contained", name);
            // A custom panic payload may itself panic when dropped.
            std::mem::forget(payload);
            fallback()
        }
    }
}

pub fn fatal(message: &str) {
    // Fatal errors can include settings paths or arbitrary dependency error data.
    // Persist a category; the existing dialog still contains the full error.
    let category = if message.contains("restore") || message.contains("restor") {
        "restore-failed"
    } else if message.contains("shortcut") || message.contains("hotkey") {
        "shortcut-failed"
    } else {
        "startup-or-runtime-failed (details redacted)"
    };
    record("fatal", category);
}

pub fn watch_webview(window: &tauri::WebviewWindow) {
    use webview2_com::ProcessFailedEventHandler;
    let label = window
        .label()
        .split('-')
        .next()
        .unwrap_or("unknown")
        .to_string();
    let dispatched = window.with_webview(move |view| unsafe {
        callback(
            "webview-process-handler-install",
            || (),
            || {
                let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
                    callback(
                        "webview-process-failed",
                        || Ok(()),
                        || {
                            let mut kind = Default::default();
                            if let Some(args) = args {
                                args.ProcessFailedKind(&mut kind)?;
                                record(
                                    "webview-process-failed",
                                    &format!("view={label} kind={}", kind.0),
                                );
                            }
                            Ok(())
                        },
                    )
                }));
                let result = view
                    .controller()
                    .CoreWebView2()
                    .and_then(|webview| webview.add_ProcessFailed(&handler, &mut 0));
                if let Err(error) = result {
                    record(
                        "webview-diagnostics-unavailable",
                        &format!("hresult={:#x}", error.code().0),
                    );
                }
            },
        );
    });
    if dispatched.is_err() {
        record(
            "webview-diagnostics-unavailable",
            "could not dispatch registration",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_two_bounded_files_and_preserves_newest_record() {
        let directory = std::env::temp_dir().join(format!("pingleam-log-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let mut journal = Journal {
            path: directory.join("pingleam.log"),
            cap: 64,
        };
        for i in 0..10 {
            journal
                .append(&format!("record {i}: {}\n", "x".repeat(30)))
                .unwrap();
        }
        assert!(
            fs::read_to_string(&journal.path)
                .unwrap()
                .contains("record 9")
        );
        assert!(
            fs::read_to_string(directory.join("pingleam.1.log"))
                .unwrap()
                .contains("record 8")
        );
        assert!(
            fs::read_dir(&directory)
                .unwrap()
                .all(|p| p.unwrap().metadata().unwrap().len() <= 64)
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn ffi_guard_contains_panic_and_next_callback_still_runs() {
        unsafe extern "system" fn fixture(fail: bool) -> i32 {
            callback(
                "test-fixture",
                || -1,
                || {
                    if fail {
                        panic!("fixture panic");
                    }
                    42
                },
            )
        }
        assert_eq!(unsafe { fixture(true) }, -1);
        assert_eq!(unsafe { fixture(false) }, 42);
    }

    #[test]
    fn dynamic_payload_and_source_directories_are_private() {
        let secret = String::from("Private window title and C:\\Users\\someone\\private.txt");
        assert!(!panic_message(&secret).contains("Private"));
        assert_eq!(panic_message(&"literal failure"), "literal failure");
        assert_eq!(
            private_backtrace(
                "  1: pingleam::function\n             at C:\\Users\\someone\\src\\main.rs:12:4"
            ),
            "  1: pingleam::function\n             at main.rs:12:4"
        );
    }
}
