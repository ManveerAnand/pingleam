//! No Tauri app, windows, hooks, tray, pinning, or network. Exercises the actual
//! logger with the same GUI subsystem as the shipping executable.
#![windows_subsystem = "windows"]
#[allow(dead_code)]
#[path = "../src/diagnostics.rs"]
mod diagnostics;

fn main() {
    // Only this disposable probe can deliberately fail; suppress crash UI.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetErrorMode(mode: u32) -> u32;
    }
    unsafe {
        SetErrorMode(0x0002);
    }
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("default-thread") {
        let _ = std::thread::spawn(|| panic!("default worker panic")).join();
        return;
    }
    if mode.as_deref() == Some("default-main") {
        panic!("default main panic");
    }
    diagnostics::init();
    match mode.as_deref() {
        Some("thread") => {
            let result = std::thread::spawn(|| panic!("diagnostic worker panic")).join();
            assert!(result.is_err());
            diagnostics::record("probe-survived", "worker panic");
        }
        Some("ffi") => {
            unsafe extern "system" fn callback() -> i32 {
                diagnostics::callback("probe-ffi", || -1, || panic!("diagnostic FFI panic"))
            }
            assert_eq!(unsafe { callback() }, -1);
            diagnostics::record("probe-survived", "FFI panic contained");
        }
        Some("main") => panic!("diagnostic main panic"),
        Some("unguarded-ffi") => {
            unsafe extern "system" fn callback() {
                panic!("diagnostic unguarded FFI panic");
            }
            unsafe {
                callback();
            }
        }
        _ => diagnostics::record("probe-survived", "normal return"),
    }
}
