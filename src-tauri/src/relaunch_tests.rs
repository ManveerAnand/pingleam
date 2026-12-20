//! No PinGleam process or shortcuts: only disposable fixtures and core mirror windows.
use super::*;
use crate::core::{Board, Original, Settings};

#[test]
fn off_record_restart_decision_uses_class_live_attribution_and_consent() {
    assert_eq!(
        off_record_action("Chrome_WidgetWin_1", false, true),
        OffRecordAction::Restart
    );
    assert_eq!(
        off_record_action("Chrome_WidgetWin_0", false, false),
        OffRecordAction::Confirm
    );
    for consented in [false, true] {
        assert_eq!(
            off_record_action("Chrome_WidgetWin_1", true, consented),
            OffRecordAction::Mirror
        );
        assert_eq!(
            off_record_action("Notepad", false, consented),
            OffRecordAction::Mirror
        );
        assert_eq!(
            off_record_action("Chrome_WidgetWin", false, consented),
            OffRecordAction::Mirror
        );
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateDesktopW(
        name: *const u16,
        device: *const u16,
        mode: *const c_void,
        flags: u32,
        access: u32,
        security: *const c_void,
    ) -> *mut c_void;
    fn SetThreadDesktop(desktop: *mut c_void) -> i32;
    fn CloseDesktop(desktop: *mut c_void) -> i32;
}

fn wait(label: &str, mut ready: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(10);
    while !ready() {
        assert!(Instant::now() < until, "Timed out: {label}");
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

struct OwnedProcess(u32, u64);
impl Drop for OwnedProcess {
    fn drop(&mut self) {
        // Every PID in this guard came from this test's CreateProcessW.
        let _ = terminate_process(self.0, Some(self.1));
    }
}

fn launch(exe: &str, desktop: &str, args: &[String], live: bool) -> OwnedProcess {
    let plan = plan_launch(exe, None, None, args, live).unwrap();
    let pid = execute_launch_on_desktop(&plan, Some(desktop)).unwrap();
    OwnedProcess(pid, process_creation_time(pid).unwrap())
}

fn number(path: &Path) -> u32 {
    std::fs::read_to_string(path).unwrap().parse().unwrap()
}

#[test]
fn instance_membership_rejects_other_instances_and_reused_parent_pids() {
    let root = ProcessInstance {
        pid: 1,
        parent: 0,
        created: 100,
    };
    let child = ProcessInstance {
        pid: 2,
        parent: 1,
        created: 110,
    };
    let grandchild = ProcessInstance {
        pid: 3,
        parent: 2,
        created: 120,
    };
    let other = ProcessInstance {
        pid: 4,
        parent: 0,
        created: 130,
    };
    let stale = ProcessInstance {
        pid: 5,
        parent: 1,
        created: 90,
    };
    let mut members = vec![root];
    extend_instance(&mut members, &[grandchild, other, child, root, stale]);
    assert_eq!(members, vec![root, child, grandchild]);
    let reused = ProcessInstance {
        created: 200,
        ..root
    };
    let late = ProcessInstance {
        pid: 6,
        parent: 1,
        created: 210,
    };
    extend_instance(&mut members, &[reused, late]);
    assert!(!members.contains(&late));
}

#[test]
fn recovery_uses_normal_alias_without_flag_and_can_fall_back_to_activation() {
    let exe = r"C:\Program Files\WindowsApps\Fixture_1_x64__pub\app\fixture.exe";
    let alias = r"C:\Users\fixture\AppData\Local\Microsoft\WindowsApps\fixture.exe";
    assert_eq!(
        plan_recovery(exe, Some("Fixture_pub!App"), Some(alias)).unwrap(),
        LaunchPlan::Process {
            executable: alias.into(),
            command_line: quote_win_arg(alias)
        }
    );
    assert_eq!(
        plan_recovery(exe, Some("Fixture_pub!App"), None).unwrap(),
        LaunchPlan::ActivateAumid {
            aumid: "Fixture_pub!App".into(),
            arguments: String::new()
        }
    );
    assert!(plan_recovery(exe, None, None).is_err());
    let mut tracker = LiveTracker::default();
    let now = Instant::now();
    tracker.record_pending_launch(exe.into(), Some("Fixture_pub".into()), now);
    tracker.cancel_pending_launch(exe, Some("Fixture_pub"));
    assert!(!tracker.claim_if_pending(exe, Some("Fixture_pub"), 123, Some(456), now));
}

#[test]
#[ignore = "owned private-desktop fixture; set PINGLEAM_RESTART_FIXTURE to built restart_fixture.exe"]
fn tray_instance_restart_and_recovery_on_private_desktop() {
    let fixture =
        PathBuf::from(std::env::var_os("PINGLEAM_RESTART_FIXTURE").expect("fixture path"));
    let dir = std::env::temp_dir().join(format!("pingleam-oneclick-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("restart_fixture.exe");
    std::fs::copy(fixture, &exe).unwrap();
    let name = format!("PinGleamRestart-{}", std::process::id());
    let wide = wide_nul(&name);
    // Excludes DESKTOP_SWITCHDESKTOP: this handle cannot show the private desktop.
    let desk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            0x000F_00CF,
            std::ptr::null(),
        )
    };
    assert!(!desk.is_null());
    let raw = desk as usize;
    let test_dir = dir.clone();
    let result = std::thread::spawn(move || {
        assert_ne!(unsafe { SetThreadDesktop(raw as *mut c_void) }, 0);
        let path = format!("WinSta0\\{name}");
        let exe = exe.to_string_lossy().into_owned();
        let state = test_dir.join("state");
        let source = launch(&exe, &path, &[], false);
        wait("source ready", || state.join("window").exists() && state.join("child").exists());
        let source_child_pid = number(&state.join("child"));
        let source_child = OwnedProcess(source_child_pid, process_creation_time(source_child_pid).unwrap());
        let old_hwnd: Hwnd = std::fs::read_to_string(state.join("window")).unwrap().parse().unwrap();
        let other_state = test_dir.join("other-state");
        let other = launch(&exe, &path, &["--state".into(), other_state.to_string_lossy().into_owned()], false);
        wait("independent instance ready", || other_state.join("child").exists());
        let other_child_pid = number(&other_state.join("child"));
        let _other_child = OwnedProcess(other_child_pid, process_creation_time(other_child_pid).unwrap());
        let instance = AppInstance::capture(source.0, &exe).unwrap();
        assert_eq!(instance.members.len(), 2);
        let effect = Effect { opacity: 73, click_through: true };
        let mut board = Board::new(crate::win::Desktop, crate::store::Store(test_dir.clone()),
            Settings::default(), Vec::<Original>::new());
        board.pin_with_effect(old_hwnd, effect).unwrap();
        board.set_off_record(old_hwnd, true).unwrap();
        assert_eq!(off_record_action("Chrome_WidgetWin_1", false,
            board.settings.allows_live_restart(&exe)), OffRecordAction::Confirm);
        board.allow_live_restart(&exe).unwrap();
        let reloaded = crate::store::Store(test_dir.clone()).settings().unwrap();
        assert_eq!(off_record_action("Chrome_WidgetWin_1", false,
            reloaded.allows_live_restart(&exe)), OffRecordAction::Restart);
        let mut job = RestartJob { old_hwnd, pid: source.0, creation_time: Some(source.1),
            instance, title: "Fixture".into(), exe: exe.clone(), icon: String::new(),
            aumid: None, package_family: None, effect, remembered: false,
            phase: RestartPhase::Closing, phase_changed_at: Instant::now(),
            existing_hwnds: crate::remember::enumerate_top_level().into_iter().filter(|h| *h != old_hwnd).collect(),
            discovered: None, error: None, cancelled: false };
        // Production releases the source before WM_CLOSE so pruning and restarting cannot fight.
        board.unpin(old_hwnd).unwrap();
        assert!(job.instance.request_close() > 0);
        wait("close hides original", || !unsafe { IsWindowVisible(HWND(old_hwnd as *mut c_void)) }.as_bool());
        board.prune().unwrap();
        assert!(board.pins().is_empty());
        assert!(job.instance.is_alive());
        assert!(!state.join("tray-host-closed").exists(), "WM_CLOSE must skip hidden tray helpers");
        let recovery = recover_app_on_desktop(&exe, None, Some(&path)).unwrap();
        wait("app-owned recovery", || state.join("recovered").exists()
            && unsafe { IsWindowVisible(HWND(old_hwnd as *mut c_void)) }.as_bool());
        assert!(is_process_alive(source.0, Some(source.1)));
        wait("single-instance launcher exited", || !is_process_alive(recovery, None));
        // DefWindowProc's system-close path (the window X) should also reach WM_CLOSE.
        unsafe { PostMessageW(Some(HWND(old_hwnd as *mut c_void)), WM_SYSCOMMAND,
            WPARAM(SC_CLOSE as usize), LPARAM(0)).unwrap(); }
        wait("original hidden again", || !unsafe { IsWindowVisible(HWND(old_hwnd as *mut c_void)) }.as_bool());
        assert!(!state.join("tray-host-closed").exists(), "window X must preserve tray helpers too");
        std::thread::sleep(CLOSE_GRACE);
        assert_eq!(job.advance(true, Instant::now()), TickAction::EndApp);
        job.instance.end().unwrap();
        assert!(!is_process_alive(source.0, Some(source.1)));
        assert!(!is_process_alive(source_child.0, Some(source_child.1)));
        assert!(is_process_alive(other.0, Some(other.1)));
        assert_eq!(job.advance(false, Instant::now()), TickAction::ReadyToRelaunch);
        let restarted = launch(&exe, &path, &[], true);
        wait("new child ready", || number(&state.join("child")) != source_child_pid);
        let new_child_pid = number(&state.join("child"));
        let _new_child = OwnedProcess(new_child_pid, process_creation_time(new_child_pid).unwrap());
        wait("new main window", || crate::shell::find_restarted_window(&job, &HashSet::new()).is_some());
        let (new_hwnd, new_pid, _) = crate::shell::find_restarted_window(&job, &HashSet::new()).unwrap();
        assert_eq!(new_pid, restarted.0);
        std::thread::sleep(RELAUNCH_SETTLE);
        crate::shell::repin_restart(&mut board, new_hwnd, effect).unwrap();
        assert_eq!(board.pins()[0].effect, effect);
        assert!(board.pins()[0].off_record());
        assert!(state.join("live-flag").exists());
        let mut live = LiveTracker::default();
        live.record_pid(restarted.0, Some(restarted.1));
        assert_eq!(off_record_action("Chrome_WidgetWin_1",
            live.is_live(restarted.0, Some(restarted.1)), true), OffRecordAction::Mirror);
        // New-launch failures have no stale pin; surviving originals can always be shown again.
        assert!(execute_launch(&LaunchPlan::Process { executable: "Z:\\missing-oneclick.exe".into(),
            command_line: "Z:\\missing-oneclick.exe".into() }).is_err());
        board.unpin_all().unwrap();
        println!("PASS: close-to-tray, source recovery, whole instance ended, unrelated instance alive, flag delivered, new main re-pinned at 73% with click-through and Off-record");
    }).join();
    assert_ne!(unsafe { CloseDesktop(desk) }, 0);
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
    std::fs::remove_dir_all(dir).unwrap();
}
