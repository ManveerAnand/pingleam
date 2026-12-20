# Silent exit investigation — 2026-12-19

The cause of the owner's two December 19 disappearances is **not proven**. There is
no exit code, dump or diagnostic log from either occurrence. The retained restore
journal rules against a successful normal shutdown, but cannot distinguish an
abort, native fail-fast, force termination, or an interrupted cleanup.

This work is based on this worktree's `77cf11f` baseline (which includes the
reported release changes), on branch `ManveerAnand/quit-bug`. It does not replace
or run the owner's executable. No application smoke suite or visible desktop
automation was run; the owner's PID 38820 and installation were never touched.
Read-only process-name checks returned no `pingleam` process during this work;
that is an observation, not evidence of its exit time or cause.

## Candidates and evidence

| Rank | Candidate | Evidence and assessment |
|---|---|---|
| 1 | Panic crossing a non-unwinding Win32/COM callback, or a native fail-fast | The older December 18 dump has exception `0xC0000409`, parameter `7` (`FAST_FAIL_FATAL_APP_EXIT`), exception thread 47928, RIP `pingleam.exe+0x97e664`. A raw scan of that thread's saved stack contains PinGleam, EmbeddedBrowserWebView and COM addresses. This supports the abort/fail-fast family, **not a specific callback or a diagnosis of December 19**. The no-window release probe independently produces the same exception status for an unguarded `extern "system"` panic. Application-owned native callbacks previously had no containment. They now have it. Dependency-owned callbacks remain outside our guard. |
| 2 | Main-thread/event-loop panic, including native reentrancy | Tao 0.38 catches handler panics, stores their payload and later resumes unwinding. Its runner takes the event handler out while executing it and has an `expect` if a nested dispatch attempts to take that handler again (`runner.rs`, `call_event_handler`). Other dependency calls also contain assertions. No concrete failing trigger was reproduced. The application now logs panics before unwinding, guards its event handlers, and uses `run_return` inside a catch boundary followed by a final restoration attempt. |
| 3 | Reentrant `WM_ENDSESSION` / Restart Manager shutdown | Tao's Windows `event_loop.rs:2343` calls `loop_destroyed()` followed by `process::exit(0)` for confirmed session end, including Restart Manager. Normally LoopDestroyed becomes Tauri Exit and runs the previous cleanup. If its event handler is temporarily absent or a previous panic is stored, that cleanup callback can be suppressed before the direct exit. No evidence says the owner received this message. The new subclass logs confirmed/canceled session-end messages and flags, restores synchronously when the session lock is available, and consumes confirmed messages to avoid Tao's direct exit. A busy/reentrant lock defers to the normal queued exit handler instead of deadlocking. |
| 4 | Unexpected last-window destruction / WebView2 child failure | tauri-runtime-wry 2.14 emits ExitRequested with no code when the last native window is destroyed. The old code would restore on both ExitRequested and Exit, so this path alone does not explain the retained journal. Native CloseRequested already hides windows. The app now prevents no-code exit requests to keep its tray alive and logs native window destruction, unexpected Exit, and WebView2 ProcessFailed events on board, flyout, picker and update views. A WebView2 child failure does not itself intentionally terminate PinGleam. |
| Lower / unresolved | Stack overflow, OOM, access violation, native fail-fast without a Rust panic, external TerminateProcess | No corresponding December 19 dump or exit status is available. `catch_unwind` cannot handle these. They may leave only a start record and the crash-restore journal. There is no process-hiding, watchdog process, telemetry, native exception interception, or automatic restart in this change. |

Other paths checked:

- No application `process::exit` or `abort` call existed before this change. The
  updater is the dependency-controlled direct-exit path: its consent-driven
  installer path already restores pins first. It now logs the handoff and a
  returned installation error, and stops new pin changes under the same lock as
  restoration until install exits (resuming normal use if install returns).
  A quiet update **check** cannot install anything.
- Tauri AppHandle::exit has another direct process-exit fallback if its event
  proxy is unavailable. Normal controlled requests now restore before calling
  that API as well as at Exit and after run_return. A reentrant WM_ENDSESSION
  uses its nonblocking restoration attempt before queuing this request.
- The single-instance plugin only exits the newly launched second instance. Its
  callback forwards to the existing instance and shows the board; it does not kill
  the first process. The callback now has containment and a content-free marker.
- Explorer `TaskbarCreated` is already handled in tray-icon 0.27: the icon is
  re-added. Tao's matching branch updates taskbar state rather than exiting.
  Explorer restart alone does not explain a missing process.
- Display/DPI changes: panel fitting returns errors rather than unwrapping Win32
  results; the mirror's WM_DPICHANGED logic has no exit path. Its callback is now
  contained. No recursive resize/stack-overflow trigger was demonstrated.
- WinEvent watcher: `RefCell::borrow` was replaced with `try_borrow` to tolerate
  reentrant delivery. `GetMessageW` now explicitly distinguishes `>0`, `0`, and
  `-1`; previously `.as_bool()` treated `-1` as a valid message and could dispatch
  stale message data repeatedly. Message-loop termination is logged.
- Long-lived application mutexes: the main session and mirror tracking already
  recover poison; picker, panel and updater locks now do so too. Their state is
  valid Rust data after unwinding. This avoids a later poison unwrap causing a
  second panic. There was no observed poison chain from either owner incident.
- Mirror's sender unwrap is guarded by its lifetime: the option is removed only
  while stopping/dropping the mirror, when `update(&self)` cannot be called by the
  board. Most Win32 `unwrap`s found by the audit belong to isolated test fixtures.
- Settings subclass installation previously called SetWindowSubclass directly
  from the update-card worker. That API cannot subclass across threads; installation
  now runs on the window's UI thread. A failed install gets a diagnostic marker.
  The callback clones its owned Window before invoking reentrant application code.

## Older dump limits

`%LOCALAPPDATA%\CrashDumps\pingleam.exe.49812.dmp` was inspected read-only with a
small local Python parser for MINIDUMP_EXCEPTION_STREAM, THREAD_LIST and
MODULE_LIST. No cdb/WinDbg executable or minidump crate was installed; only
debugger support DLLs were found. The dump's CodeView ID is
`0b1f3ff2-150c-45fe-a389-b82e25f0113f`, age 1, image size `0xe3b000`, timestamp
`0x6b24df67`. No matching executable/CodeView record was found among the local
PinGleam build artifacts searched under `D:\cargo-target` and the main repository.
The recorded stack addresses are **not an unwound or symbolized stack**. In
particular, they do not prove WebView2 was at fault or establish an exact Rust
panic site. A matching image/PDB would be needed to go further.

## Local log

`%LOCALAPPDATA%\dev.windowtools.pingleam\logs\pingleam.log` is a text file with one
UTC Unix-seconds timestamp, PID, event name and safe detail per record. Panic
records continue with backtrace lines. `pingleam.1.log` is the previous file. Each
file is capped at approximately 1 MiB, with a maximum 64 KiB record; only these two
files are kept. Every record is opened/appended, flushed and synced synchronously,
including the panic hook before an FFI abort. No logging dependency was added.
Disk/access failures are best effort and do not stop pinning.

Logged events include start/version/build channel, requested clean exit and reason,
panic source basename/line/column/backtrace, fatal-error category, callback panic
containment, WebView2 ProcessFailed kind, session-end flags, restoration completion
or retained journal, native window destruction, prevented implicit exit, and
unexpected event-loop exit. The final normal-return path logs the process exit
code. The updater logs its pre-install restoration/handoff separately because its
successful installer invocation exits inside the updater plugin.

No window title, application text, source-app file content, icon, command line,
URL, full source path or saved window identity is written. Restart lifecycle events include numeric process IDs and HWNDs for correlation, never titles or executable paths. Formatted/non-string
panic payloads and arbitrary fatal-error text are redacted because they may contain
personal data; literal panic messages, source locations and backtraces remain.
Backtrace source paths are reduced to basenames. The normal error dialog still
shows its existing full error. Logs are local, with no upload/network/telemetry.
Debug smoke profiles redirect logs into `WINDOW_PIN_TEST_DIR\logs`.

To read the end of the log:

```powershell
Get-Content "$env:LOCALAPPDATA\dev.windowtools.pingleam\logs\pingleam.log" -Tail 100
```

After another disappearance, preserve both log files before repeated relaunches.
`panic` followed by `callback-panic-contained` means the callback recovered;
`session-end confirmed=true` identifies Windows session termination; an
`unexpected-event-loop-exit` identifies an Exit without a known clean request.
`restore-incomplete` means the journal was retained for the next launch. A log
ending without a terminal marker does not by itself identify force termination
versus an uncatchable native failure. No handler can guarantee restoration after
force-kill, OS termination during a busy reentrant session, power loss or a native
fail-fast; the existing durable restore journal remains the fallback.

## Verification

- `cargo fmt --check`, default and `store` clippy with
  `--locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: 86 passed, 8 ignored (81 binary, 4 smoke helpers,
  1 updater helper). `cargo test --locked --features store`: 80 passed, 8 ignored.
  New tests cover two-file rotation, privacy redaction, actual extern-system
  panic containment, busy/reentrant session deferral, poison recovery and restore
  errors. Existing unit tests use disposable hidden-desktop fixtures where needed.
- All UI JavaScript syntax checks and all six headless Playwright suites passed:
  panels, a11y, remember, shortcuts, update-card, flyout-shortcuts. Screenshot suites
  ran against a temporary UI copy; tracked screenshots were not rewritten.
- Release `diagnostic_probe.exe` has the Windows GUI subsystem and creates no
  windows, tray, hooks, app state, network or PinGleam instance. Its thread and
  guarded-FFI cases exited 0 and wrote durable panic logs; a main panic exited 101;
  its unguarded FFI panic exited 3221226505 (`0xC0000409`) after logging the panic.
  Default-hook main/thread probes with explicit stderr pipes produced 486/534
  stderr bytes respectively. Therefore valid redirected handles can capture
  ordinary panic output here; a detached/null handle remains a different case.
  Re-run with `python scripts/test-diagnostics.py
  D:\cargo-target\pingleam-quitfix\release\examples\diagnostic_probe.exe`.
- The actual PinGleam release executable is **built, not runtime-verified**:
  `D:\cargo-target\pingleam-quitfix\release\pingleam.exe`. The owner's installation
  was not replaced. No ignored child-process application smoke or visible/capture
  suite was run. Live WebView2 child-failure delivery, real logoff/Restart Manager,
  Explorer restart, and long-duration stability still need an owner-controlled run.

References checked against the locked dependency source and current documentation:
[Rust catch_unwind](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html),
[Rust Windows stderr](https://doc.rust-lang.org/std/io/struct.Stderr.html),
[Microsoft fast-fail](https://learn.microsoft.com/en-us/cpp/intrinsics/fastfail),
[SetWindowSubclass thread restriction](https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-setwindowsubclass).


## Restart live lifecycle (one-click revision)

The existing local journal now records `restart-requested`, `restart-pin-released`,
`restart-close-sent`, `restart-closed` or `restart-still-alive`/`restart-ended`,
`restart-launch-route`, `restart-launched` (numeric PID), `restart-window-found`,
and `restart-repinned`. Failures record `restart-error`; recovery records
`restart-recovery-route`, `restart-recovery-launched` and `restart-recovered-window`,
or `restart-recovery-error` when launching or finding its main window fails.
Controlled exit recovery has `restart-exit-recovery-launched` / `restart-exit-recovery-error`.
No restart records existed in the previous `f69d1ca` implementation: absence in
an old log cannot distinguish confirmation wait from launch failure. In the reported
run, the visible confirmation card identifies the intentional confirmation wait.
