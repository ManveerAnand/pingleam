use super::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[test]
fn live_restart_consent_saves_before_becoming_effective_and_is_idempotent() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    let mut board = make_board(&shared, Settings::default(), vec![]);
    let exe = r"C:\Apps\ChatGPT.exe";
    shared.borrow_mut().fail_save_settings = Some("disk full".into());
    assert_eq!(board.allow_live_restart(exe), Err("disk full".into()));
    assert!(!board.settings.allows_live_restart(exe));
    shared.borrow_mut().fail_save_settings = None;
    board.allow_live_restart(exe).unwrap();
    board.allow_live_restart("c:/apps/CHATGPT.exe").unwrap();
    assert_eq!(board.settings.live_apps, vec![exe]);
    assert_eq!(shared.borrow().saved_settings.len(), 1);
    board.save_hotkeys(board.settings.hotkeys.clone()).unwrap();
    assert!(
        shared
            .borrow()
            .saved_settings
            .last()
            .unwrap()
            .allows_live_restart(exe)
    );
}

const EX_TOPMOST: u32 = 0x0000_0008;
const EX_TRANSPARENT: u32 = 0x0000_0020;
const EX_LAYERED: u32 = 0x0008_0000;
const LWA_ALPHA: u32 = 0x0000_0002;

#[derive(Clone, Debug, PartialEq)]
struct FakeWindow {
    pid: u32,
    exe: String,
    class_name: String,
    ex_style: u32,
    topmost: bool,
    alpha: Option<u8>,
    color_key: u32,
    layer_flags: u32,
    fail_apply: Option<String>,
    fail_restore: Option<String>,
}

impl FakeWindow {
    fn plain(pid: u32, exe: &str, class_name: &str, ex_style: u32) -> Self {
        Self {
            pid,
            exe: exe.into(),
            class_name: class_name.into(),
            ex_style,
            topmost: ex_style & EX_TOPMOST != 0,
            alpha: None,
            color_key: 0,
            layer_flags: 0,
            fail_apply: None,
            fail_restore: None,
        }
    }

    fn layered(
        pid: u32,
        exe: &str,
        class_name: &str,
        ex_style: u32,
        alpha: u8,
        color_key: u32,
        layer_flags: u32,
    ) -> Self {
        let ex_style = ex_style | EX_LAYERED;
        Self {
            pid,
            exe: exe.into(),
            class_name: class_name.into(),
            ex_style,
            topmost: ex_style & EX_TOPMOST != 0,
            alpha: Some(alpha),
            color_key,
            layer_flags,
            fail_apply: None,
            fail_restore: None,
        }
    }
}

#[derive(Default)]
struct Shared {
    windows: HashMap<Hwnd, FakeWindow>,
    journal: Vec<Original>,
    saved_settings: Vec<Settings>,
    fail_save: Option<String>,
    fail_save_settings: Option<String>,
    log: Vec<String>,
}

#[derive(Clone, Default)]
struct FakeWindows(Rc<RefCell<Shared>>);

#[derive(Clone, Default)]
struct FakeJournal(Rc<RefCell<Shared>>);

fn make_board(
    shared: &Rc<RefCell<Shared>>,
    settings: Settings,
    saved: Vec<Original>,
) -> Board<FakeWindows, FakeJournal> {
    Board::new(
        FakeWindows(Rc::clone(shared)),
        FakeJournal(Rc::clone(shared)),
        settings,
        saved,
    )
}

impl Windows for FakeWindows {
    fn snapshot(&self, hwnd: Hwnd) -> Result<Original> {
        let mut s = self.0.borrow_mut();
        s.log.push(format!("snapshot:{hwnd}"));
        let w = s
            .windows
            .get(&hwnd)
            .ok_or_else(|| "Focus an app window first.".to_string())?;
        Ok(Original {
            hwnd,
            pid: w.pid,
            exe: w.exe.clone(),
            class_name: w.class_name.clone(),
            original_ex_style: w.ex_style,
            was_topmost: w.topmost,
            original_alpha: w.alpha,
            color_key: w.color_key,
            layer_flags: w.layer_flags,
        })
    }

    fn matches(&self, saved: &Original) -> bool {
        let s = self.0.borrow();
        s.windows
            .get(&saved.hwnd)
            .is_some_and(|w| w.pid == saved.pid && w.class_name == saved.class_name)
    }

    fn still_exists(&self, saved: &Original) -> bool {
        let s = self.0.borrow();
        s.windows
            .get(&saved.hwnd)
            .is_some_and(|w| w.pid == saved.pid)
    }

    fn apply(&self, saved: &Original, effect: Effect) -> Result<()> {
        let mut s = self.0.borrow_mut();
        s.log.push(format!(
            "apply:{}:{}:{}",
            saved.hwnd, effect.opacity, effect.click_through
        ));
        let w = s
            .windows
            .get_mut(&saved.hwnd)
            .ok_or_else(|| "Window closed.".to_string())?;
        if let Some(err) = &w.fail_apply {
            return Err(err.clone());
        }
        w.ex_style |= EX_LAYERED | EX_TOPMOST;
        if effect.click_through {
            w.ex_style |= EX_TRANSPARENT;
        } else {
            w.ex_style &= !EX_TRANSPARENT;
        }
        w.topmost = true;
        w.alpha = Some(((effect.opacity as u32 * 255 + 50) / 100) as u8);
        w.color_key = saved.color_key;
        w.layer_flags = saved.layer_flags | LWA_ALPHA;
        Ok(())
    }

    fn restore(&self, saved: &Original) -> Result<()> {
        let mut s = self.0.borrow_mut();
        s.log.push(format!("restore:{}", saved.hwnd));
        let w = s
            .windows
            .get_mut(&saved.hwnd)
            .ok_or_else(|| "Window closed.".to_string())?;
        if let Some(err) = &w.fail_restore {
            return Err(err.clone());
        }
        w.ex_style = saved.original_ex_style;
        w.topmost = saved.was_topmost;
        w.alpha = saved.original_alpha;
        w.color_key = saved.color_key;
        w.layer_flags = saved.layer_flags;
        Ok(())
    }
}

impl Journal for FakeJournal {
    fn save(&self, entries: &[&Original]) -> Result<()> {
        let mut s = self.0.borrow_mut();
        s.log.push(format!("save:{}", entries.len()));
        if let Some(err) = &s.fail_save {
            return Err(err.clone());
        }
        s.journal = entries.iter().map(|e| (*e).clone()).collect();
        Ok(())
    }

    fn save_settings(&self, settings: &Settings) -> Result<()> {
        let mut s = self.0.borrow_mut();
        s.log
            .push(format!("save_settings:{}", settings.remembered.len()));
        if let Some(err) = &s.fail_save_settings {
            return Err(err.clone());
        }
        s.saved_settings.push(settings.clone());
        Ok(())
    }
}

#[test]
fn pin_persists_before_apply_and_unpin_restores_exact_state() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        101,
        FakeWindow::plain(42, "notepad.exe", "Notepad", 0x0000_0110),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();

    {
        let s = shared.borrow();
        assert_eq!(s.log, vec!["snapshot:101", "save:1", "apply:101:80:false"]);
        assert_eq!(s.journal.len(), 1);
        assert_eq!(s.journal[0].original_ex_style, 0x0000_0110);
        let w = &s.windows[&101];
        assert!(w.topmost);
        assert_eq!(w.ex_style, 0x0000_0110 | EX_TOPMOST | EX_LAYERED);
        assert_eq!(w.alpha, Some(204));
    }

    board.unpin(101).unwrap();
    let s = shared.borrow();
    assert!(s.journal.is_empty());
    let w = &s.windows[&101];
    assert!(!w.topmost);
    assert_eq!(w.ex_style, 0x0000_0110);
    assert_eq!(w.alpha, None);
}

#[test]
fn opacity_during_touch_keeps_the_source_editable_and_remembers_click_through() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(42, "notepad.exe", "Notepad", 0));
    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.toggle(101).unwrap();
    board.pins[0].editing = true;
    board.step(101, false).unwrap();
    assert_eq!(shared.borrow().windows[&101].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(shared.borrow().windows[&101].alpha, Some(191));
    assert!(board.pins()[0].effect.click_through);
    board.set_off_record(101, false).unwrap();
    assert_ne!(shared.borrow().windows[&101].ex_style & EX_TRANSPARENT, 0);
}

#[test]
fn crash_restore_restores_matching_windows_and_clears_journal() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    // Window was left topmost, layered, and click-through when the previous process crashed.
    shared.borrow_mut().windows.insert(
        201,
        FakeWindow {
            pid: 900,
            exe: "notepad.exe".into(),
            class_name: "Notepad".into(),
            ex_style: 0x0000_0110 | EX_TOPMOST | EX_LAYERED | EX_TRANSPARENT,
            topmost: true,
            alpha: Some(128),
            color_key: 0,
            layer_flags: LWA_ALPHA,
            fail_apply: None,
            fail_restore: None,
        },
    );

    let saved = vec![Original {
        hwnd: 201,
        pid: 900,
        exe: "notepad.exe".into(),
        class_name: "Notepad".into(),
        original_ex_style: 0x0000_0110,
        was_topmost: false,
        original_alpha: None,
        color_key: 0,
        layer_flags: 0,
    }];
    shared.borrow_mut().journal = saved.clone();

    let mut board = make_board(&shared, Settings::default(), saved);
    board.unpin_all().unwrap();

    assert!(board.pins().is_empty());
    let s = shared.borrow();
    assert!(s.journal.is_empty());
    let w = &s.windows[&201];
    assert_eq!(w.ex_style, 0x0000_0110);
    assert!(!w.topmost);
    assert_eq!(w.alpha, None);
}

#[test]
fn hwnd_reuse_with_different_pid_or_class_is_skipped() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    // HWND 301 reused by another PID with same class.
    shared.borrow_mut().windows.insert(
        301,
        FakeWindow::plain(2000, "notepad.exe", "Notepad", 0x0000_0200),
    );
    // HWND 302 reused by same PID with a different window class.
    shared.borrow_mut().windows.insert(
        302,
        FakeWindow::plain(1000, "app.exe", "OtherClass", 0x0000_0300),
    );

    let saved = vec![
        Original {
            hwnd: 301,
            pid: 1000,
            exe: "notepad.exe".into(),
            class_name: "Notepad".into(),
            original_ex_style: 0x0000_0110,
            was_topmost: false,
            original_alpha: None,
            color_key: 0,
            layer_flags: 0,
        },
        Original {
            hwnd: 302,
            pid: 1000,
            exe: "app.exe".into(),
            class_name: "OriginalClass".into(),
            original_ex_style: 0x0000_0100,
            was_topmost: false,
            original_alpha: None,
            color_key: 0,
            layer_flags: 0,
        },
    ];

    let mut board = make_board(&shared, Settings::default(), saved);
    board.unpin_all().unwrap();

    assert!(board.pins().is_empty());
    let s = shared.borrow();
    assert!(s.journal.is_empty());
    assert!(!s.log.iter().any(|entry| entry.starts_with("restore:")));
    // Reused windows remain untouched.
    assert_eq!(s.windows[&301].ex_style, 0x0000_0200);
    assert_eq!(s.windows[&302].ex_style, 0x0000_0300);
}

#[test]
fn restore_originally_layered_window_preserves_alpha_and_topmost() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    let original_style = 0x0000_0100 | EX_TOPMOST | EX_LAYERED;
    shared.borrow_mut().windows.insert(
        401,
        FakeWindow::layered(
            77,
            "overlay.exe",
            "HudWindow",
            original_style,
            180,
            0x00FF00,
            3,
        ),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(401).unwrap();
    board.opacity(401, 50).unwrap();
    board.toggle(401).unwrap();

    {
        let s = shared.borrow();
        let w = &s.windows[&401];
        assert_eq!(w.alpha, Some(128));
        assert_eq!(w.ex_style & EX_TRANSPARENT, EX_TRANSPARENT);
        assert_eq!(s.journal[0].original_alpha, Some(180));
        assert_eq!(s.journal[0].color_key, 0x00FF00);
        assert_eq!(s.journal[0].layer_flags, 3);
        assert!(s.journal[0].was_topmost);
    }

    board.unpin(401).unwrap();
    let s = shared.borrow();
    let w = &s.windows[&401];
    assert_eq!(w.ex_style, original_style);
    assert!(w.topmost);
    assert_eq!(w.alpha, Some(180));
    assert_eq!(w.color_key, 0x00FF00);
    assert_eq!(w.layer_flags, 3);
}

#[test]
fn unpin_all_from_click_through_state_restores_all_and_handles_partial_error() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(501, FakeWindow::plain(10, "a.exe", "A", 0x100));
    shared
        .borrow_mut()
        .windows
        .insert(502, FakeWindow::plain(20, "b.exe", "B", 0x200));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(501).unwrap();
    board.pin(502).unwrap();
    board.toggle(501).unwrap();
    board.toggle(502).unwrap();

    // Target resolution falls back to last pinned when click-through prevents focusing either.
    assert_eq!(board.target(9999).unwrap(), 502);
    assert_eq!(board.target(501).unwrap(), 501);

    // Even if window 502 fails restore, window 501 is still restored out of click-through.
    shared
        .borrow_mut()
        .windows
        .get_mut(&502)
        .unwrap()
        .fail_restore = Some("access denied".into());
    let err = board.unpin_all().unwrap_err();
    assert!(err.contains("access denied"));

    assert_eq!(board.pins().len(), 1);
    assert_eq!(board.pins()[0].saved.hwnd, 502);
    {
        let s = shared.borrow();
        assert_eq!(s.windows[&501].ex_style, 0x100);
        assert!(!s.windows[&501].topmost);
        assert_eq!(s.journal.len(), 1);
        assert_eq!(s.journal[0].hwnd, 502);
    }

    // Retry unpin_all once access is restored.
    shared
        .borrow_mut()
        .windows
        .get_mut(&502)
        .unwrap()
        .fail_restore = None;
    board.unpin_all().unwrap();
    assert!(board.pins().is_empty());
    let s = shared.borrow();
    assert_eq!(s.windows[&502].ex_style, 0x200);
    assert!(!s.windows[&502].topmost);
    assert!(s.journal.is_empty());
}

#[test]
fn opacity_step_clamps_to_min_and_max() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(601, FakeWindow::plain(1, "a.exe", "A", 0x100));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(601).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 80);

    board.step(601, false).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 75);
    board.step(601, true).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 80);

    board.opacity(601, 1).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 15);
    board.step(601, false).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 15);

    board.opacity(601, 250).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 100);
    board.step(601, true).unwrap();
    assert_eq!(board.pins()[0].effect.opacity, 100);
}

#[test]
fn closed_window_pruned_and_failures_roll_back() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(701, FakeWindow::plain(1, "a.exe", "A", 0x100));
    shared.borrow_mut().windows.insert(
        702,
        FakeWindow {
            fail_apply: Some("elevated target".into()),
            ..FakeWindow::plain(2, "admin.exe", "Admin", 0x100)
        },
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);

    // Apply failure rolls back journal and invokes restore.
    let err = board.pin(702).unwrap_err();
    assert_eq!(err, "elevated target");
    assert!(board.pins().is_empty());
    assert!(shared.borrow().journal.is_empty());
    assert!(shared.borrow().log.contains(&"restore:702".to_string()));

    // Save failure during pin aborts before apply.
    shared.borrow_mut().log.clear();
    shared.borrow_mut().fail_save = Some("disk full".into());
    assert_eq!(board.pin(701).unwrap_err(), "disk full");
    assert!(board.pins().is_empty());
    assert!(!shared.borrow().log.iter().any(|l| l.starts_with("apply:")));
    shared.borrow_mut().fail_save = None;

    // Closed window is pruned and removed from journal.
    board.pin(701).unwrap();
    shared.borrow_mut().windows.remove(&701);
    assert!(board.prune().unwrap());
    assert!(board.pins().is_empty());
    assert!(shared.borrow().journal.is_empty());
}

#[test]
fn older_hotkey_settings_keep_custom_bindings_and_default_picker() {
    let mut json = serde_json::to_value(Settings::default()).unwrap();
    json["hotkeys"].as_object_mut().unwrap().remove("picker");
    json["hotkeys"].as_object_mut().unwrap().remove("peek");
    json["hotkeys"]["pin"] = "Ctrl+Alt+F7".into();
    let settings: Settings = serde_json::from_value(json).unwrap();
    assert_eq!(settings.hotkeys.pin, "Ctrl+Alt+F7");
    assert_eq!(settings.hotkeys.picker, "Ctrl+Alt+Shift+W");
    assert_eq!(settings.hotkeys.peek, "Ctrl+Alt+Shift+Space");
}

#[test]
fn peek_fades_all_pins_and_restores_each_exact_state() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(10, "a.exe", "A", 0x0000_0110));
    shared
        .borrow_mut()
        .windows
        .insert(102, FakeWindow::plain(20, "b.exe", "B", 0x0000_0200));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.pin(102).unwrap();
    board.opacity(102, 45).unwrap();
    board.toggle(102).unwrap();

    assert!(!board.is_peeking());
    assert!(board.start_peek().unwrap());
    assert!(board.is_peeking());

    {
        let s = shared.borrow();
        // Both pins drop to ~10% (alpha 26) and become click-through while peeking.
        assert_eq!(s.windows[&101].alpha, Some(26));
        assert_ne!(s.windows[&101].ex_style & EX_TRANSPARENT, 0);
        assert_eq!(s.windows[&102].alpha, Some(26));
        assert_ne!(s.windows[&102].ex_style & EX_TRANSPARENT, 0);
        // Journal retains real pre-pin styles, never peek values.
        assert_eq!(s.journal[0].original_ex_style, 0x0000_0110);
        assert_eq!(s.journal[0].original_alpha, None);
        assert_eq!(s.journal[1].original_ex_style, 0x0000_0200);
        assert_eq!(s.journal[1].original_alpha, None);
    }
    // Saved user effects on pins are untouched while peeking.
    assert_eq!(
        board.pins()[0].effect,
        Effect {
            opacity: 80,
            click_through: false
        }
    );
    assert_eq!(
        board.pins()[1].effect,
        Effect {
            opacity: 45,
            click_through: true
        }
    );

    assert!(board.end_peek().unwrap());
    assert!(!board.is_peeking());
    let s = shared.borrow();
    assert_eq!(s.windows[&101].alpha, Some(204));
    assert_eq!(s.windows[&101].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(s.windows[&102].alpha, Some(115));
    assert_ne!(s.windows[&102].ex_style & EX_TRANSPARENT, 0);
}

#[test]
fn peek_double_press_and_duplicate_release_do_not_corrupt_state() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(10, "a.exe", "A", 0x100));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.opacity(101, 70).unwrap();
    shared.borrow_mut().log.clear();

    assert!(board.start_peek().unwrap());
    // Second press while already peeking is a no-op and never overwrites saved state.
    assert!(!board.start_peek().unwrap());
    assert_eq!(shared.borrow().log, vec!["apply:101:10:true"]);
    assert_eq!(board.pins()[0].effect.opacity, 70);
    assert!(!board.pins()[0].effect.click_through);

    assert!(board.end_peek().unwrap());
    // Duplicate release (e.g., both ShortcutState::Released and watchdog) is a no-op.
    assert!(!board.end_peek().unwrap());
    assert_eq!(
        shared.borrow().log,
        vec!["apply:101:10:true", "apply:101:70:false"]
    );
    assert_eq!(shared.borrow().windows[&101].alpha, Some(179));
    assert_eq!(shared.borrow().windows[&101].ex_style & EX_TRANSPARENT, 0);
}

#[test]
fn peek_handles_pin_added_removed_and_closed_mid_peek() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(10, "a.exe", "A", 0x100));
    shared
        .borrow_mut()
        .windows
        .insert(102, FakeWindow::plain(20, "b.exe", "B", 0x200));
    shared
        .borrow_mut()
        .windows
        .insert(103, FakeWindow::plain(30, "c.exe", "C", 0x300));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.pin(102).unwrap();
    board.toggle(102).unwrap();

    board.start_peek().unwrap();
    // Pin added mid-peek enters peeked visual state while retaining normal saved effect.
    board.pin(103).unwrap();
    assert_eq!(shared.borrow().windows[&103].alpha, Some(26));
    assert_ne!(shared.borrow().windows[&103].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(board.pins()[2].effect.opacity, 80);
    assert!(!board.pins()[2].effect.click_through);

    // Pin removed mid-peek restores its exact pre-pin state immediately.
    board.unpin(102).unwrap();
    assert_eq!(shared.borrow().windows[&102].ex_style, 0x200);
    assert_eq!(shared.borrow().windows[&102].alpha, None);
    assert!(!shared.borrow().windows[&102].topmost);

    // Window closed externally mid-peek does not break end_peek.
    shared.borrow_mut().windows.remove(&101);
    board.end_peek().unwrap();

    // Unpinned 102 stayed untouched; newly added 103 restored to its normal pinned state.
    let s = shared.borrow();
    assert_eq!(s.windows[&102].ex_style, 0x200);
    assert_eq!(s.windows[&102].alpha, None);
    assert_eq!(s.windows[&103].alpha, Some(204));
    assert_eq!(s.windows[&103].ex_style & EX_TRANSPARENT, 0);
    drop(s);

    assert!(board.prune().unwrap());
    assert_eq!(board.pins().len(), 1);
    assert_eq!(board.pins()[0].saved.hwnd, 103);
}

#[test]
fn peek_crash_recovery_restores_original_styles_not_peek_values() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    let layered_style = 0x100 | EX_TOPMOST | EX_LAYERED;
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(10, "a.exe", "A", 0x110));
    shared.borrow_mut().windows.insert(
        102,
        FakeWindow::layered(20, "hud.exe", "Hud", layered_style, 180, 0x00FF00, 3),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.pin(102).unwrap();
    board.start_peek().unwrap();
    assert_eq!(shared.borrow().windows[&101].alpha, Some(26));
    assert_eq!(shared.borrow().windows[&102].alpha, Some(26));

    // Simulate process crash mid-peek: drop board without end_peek or unpin_all.
    drop(board);
    let journal_snapshot = shared.borrow().journal.clone();
    let mut recovered = make_board(&shared, Settings::default(), journal_snapshot);
    recovered.unpin_all().unwrap();

    let s = shared.borrow();
    assert!(s.journal.is_empty());
    assert_eq!(s.windows[&101].ex_style, 0x110);
    assert_eq!(s.windows[&101].alpha, None);
    assert!(!s.windows[&101].topmost);
    assert_eq!(s.windows[&102].ex_style, layered_style);
    assert_eq!(s.windows[&102].alpha, Some(180));
    assert!(s.windows[&102].topmost);
}

#[test]
fn peek_unpin_all_partial_error_and_touch_editing_behave_safely() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared
        .borrow_mut()
        .windows
        .insert(101, FakeWindow::plain(10, "a.exe", "A", 0x100));
    shared
        .borrow_mut()
        .windows
        .insert(102, FakeWindow::plain(20, "b.exe", "B", 0x200));

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(101).unwrap();
    board.pin(102).unwrap();
    board.toggle(101).unwrap();
    board.pins[0].editing = true;

    board.start_peek().unwrap();
    assert_ne!(shared.borrow().windows[&101].ex_style & EX_TRANSPARENT, 0);
    board.end_peek().unwrap();
    // Editing pin keeps click-through suspended on the real source after peek ends.
    assert_eq!(shared.borrow().windows[&101].ex_style & EX_TRANSPARENT, 0);
    assert!(board.pins()[0].effect.click_through);

    // Partial failure on one pin during end_peek must not strand other pins at 10%.
    board.pins[0].editing = false;
    board.start_peek().unwrap();
    shared
        .borrow_mut()
        .windows
        .get_mut(&101)
        .unwrap()
        .fail_apply = Some("denied".into());
    assert!(board.end_peek().is_err());
    assert!(!board.is_peeking());
    assert_eq!(shared.borrow().windows[&102].alpha, Some(204));
    assert_eq!(shared.borrow().windows[&102].ex_style & EX_TRANSPARENT, 0);

    // Unpin all mid-peek clears peek state and restores every pin.
    shared
        .borrow_mut()
        .windows
        .get_mut(&101)
        .unwrap()
        .fail_apply = None;
    board.start_peek().unwrap();
    board.unpin_all().unwrap();
    assert!(!board.is_peeking());
    assert!(board.pins().is_empty());
    assert_eq!(shared.borrow().windows[&101].ex_style, 0x100);
    assert_eq!(shared.borrow().windows[&102].ex_style, 0x200);
}

#[test]
fn settings_validation_rejects_bad_ranges() {
    assert!(Settings::default().validate().is_ok());

    for bad in [
        Settings {
            min_opacity: 0,
            ..Default::default()
        },
        Settings {
            max_opacity: 101,
            ..Default::default()
        },
        Settings {
            step: 0,
            ..Default::default()
        },
        Settings {
            default_opacity: 10,
            ..Default::default()
        },
        Settings {
            min_opacity: 90,
            max_opacity: 50,
            ..Default::default()
        },
    ] {
        assert!(bad.validate().is_err());
    }
}

#[test]
fn remember_rules_save_sync_dedupe_remove_and_rollback_on_save_error() {
    // Legacy settings.json without "remembered" deserializes cleanly.
    let mut json = serde_json::to_value(Settings::default()).unwrap();
    json.as_object_mut().unwrap().remove("remembered");
    let loaded: Settings = serde_json::from_value(json).unwrap();
    assert!(loaded.remembered.is_empty());

    // exe_matches supports full path (case-insensitive) and bare filename rules.
    assert!(exe_matches(
        r"C:\Windows\System32\Notepad.exe",
        r"c:\windows\system32\notepad.exe"
    ));
    assert!(exe_matches(
        "notepad.exe",
        r"C:\Windows\System32\Notepad.exe"
    ));
    assert!(!exe_matches(r"C:\AppA\tool.exe", r"C:\AppB\tool.exe"));
    assert!(!exe_matches("", r"C:\Windows\notepad.exe"));
    assert_eq!(exe_display_name(r"C:\Apps\SumatraPDF.exe"), "SumatraPDF");

    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        801,
        FakeWindow::plain(10, r"C:\Windows\System32\notepad.exe", "Notepad", 0x100),
    );
    shared.borrow_mut().windows.insert(
        802,
        FakeWindow::plain(11, r"c:\windows\system32\NOTEPAD.EXE", "Notepad", 0x100),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(801).unwrap();
    board.opacity(801, 65).unwrap();
    board.toggle(801).unwrap();
    board.set_remember(801, true).unwrap();

    assert_eq!(board.settings.remembered.len(), 1);
    assert_eq!(
        board.settings.remembered[0],
        RememberRule {
            exe: r"C:\Windows\System32\notepad.exe".into(),
            opacity: 65,
            click_through: true,
            off_record: false,
            chromium: false,
            aumid: None,
        }
    );

    // Changing opacity/click-through on a remembered app syncs the single rule in place.
    board.opacity(801, 72).unwrap();
    assert_eq!(board.settings.remembered.len(), 1);
    assert_eq!(board.settings.remembered[0].opacity, 72);

    // Remembering a second window of the same exe replaces in place (one rule per exe).
    board.pin(802).unwrap();
    board.opacity(802, 55).unwrap();
    board.set_remember(802, true).unwrap();
    assert_eq!(board.settings.remembered.len(), 1);
    assert_eq!(board.settings.remembered[0].opacity, 55);
    assert!(!board.settings.remembered[0].click_through);

    // Failed settings save rolls back in-memory rules.
    shared.borrow_mut().fail_save_settings = Some("disk full".into());
    assert_eq!(board.set_remember(802, false).unwrap_err(), "disk full");
    assert_eq!(board.settings.remembered.len(), 1);
    shared.borrow_mut().fail_save_settings = None;

    // Turning Remember off removes the rule and persists.
    board.set_remember(801, false).unwrap();
    assert!(board.settings.remembered.is_empty());

    // Re-add and remove via forget_app (used by dimmed rows when closed).
    board.set_remember(801, true).unwrap();
    assert_eq!(board.settings.remembered.len(), 1);
    board.forget_app("notepad.exe").unwrap();
    assert!(board.settings.remembered.is_empty());

    // Chromium MSIX app persists chromium=true and aumid, and preserves aumid across syncs.
    shared.borrow_mut().windows.insert(
        803,
        FakeWindow::plain(
            88,
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe",
            "Chrome_WidgetWin_1",
            0x100,
        ),
    );
    board.pin(803).unwrap();
    board
        .set_remember_with_aumid(803, true, Some("OpenAI.Codex_2p2nqsd0c76g0!App".into()))
        .unwrap();
    let rule = board
        .settings
        .rule_for(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe",
        )
        .unwrap();
    assert!(rule.chromium);
    assert_eq!(
        rule.aumid.as_deref(),
        Some("OpenAI.Codex_2p2nqsd0c76g0!App")
    );
    board.opacity(803, 62).unwrap();
    let synced = board
        .settings
        .rule_for(
            r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1215.2850.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe",
        )
        .unwrap();
    assert_eq!(synced.opacity, 62);
    assert!(synced.chromium);
    assert_eq!(
        synced.aumid.as_deref(),
        Some("OpenAI.Codex_2p2nqsd0c76g0!App")
    );
}

#[test]
fn pin_remembered_applies_saved_effect_and_never_pins_twice() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        901,
        FakeWindow::plain(55, r"C:\Apps\Obsidian.exe", "Chrome_WidgetWin_1", 0x100),
    );
    let rule = RememberRule {
        exe: r"C:\Apps\Obsidian.exe".into(),
        opacity: 60,
        click_through: true,
        off_record: false,
        chromium: true,
        aumid: None,
    };

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin_remembered(901, &rule).unwrap();
    {
        let s = shared.borrow();
        let w = &s.windows[&901];
        assert!(w.topmost);
        assert_eq!(w.ex_style, 0x100 | EX_TOPMOST | EX_LAYERED | EX_TRANSPARENT);
        assert_eq!(w.alpha, Some(153));
        assert_eq!(s.journal.len(), 1);
    }

    // Calling pin_remembered a second time for the same HWND is a no-op.
    let log_len = shared.borrow().log.len();
    board.pin_remembered(901, &rule).unwrap();
    assert_eq!(board.pins().len(), 1);
    assert_eq!(shared.borrow().log.len(), log_len);

    board.unpin(901).unwrap();
    assert_eq!(shared.borrow().windows[&901].ex_style, 0x100);
    assert_eq!(shared.borrow().windows[&901].alpha, None);
}

#[test]
fn peek_and_remember_interact_without_leaking_peek_values() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        951,
        FakeWindow::plain(10, r"C:\Apps\Notes.exe", "Notes", 0x100),
    );
    shared.borrow_mut().windows.insert(
        952,
        FakeWindow::plain(20, r"C:\Apps\Editor.exe", "Editor", 0x200),
    );
    shared.borrow_mut().windows.insert(
        953,
        FakeWindow::plain(30, r"C:\Apps\Calc.exe", "Calc", 0x300),
    );

    let notes_rule = RememberRule {
        exe: r"C:\Apps\Notes.exe".into(),
        opacity: 65,
        click_through: false,
        off_record: false,
        chromium: false,
        aumid: None,
    };
    let calc_rule = RememberRule {
        exe: r"C:\Apps\Calc.exe".into(),
        opacity: 55,
        click_through: true,
        off_record: false,
        chromium: false,
        aumid: None,
    };
    let settings = Settings {
        remembered: vec![notes_rule.clone(), calc_rule.clone()],
        ..Default::default()
    };

    let mut board = make_board(&shared, settings, vec![]);
    // Auto-pin a remembered window before Peek and manually pin another.
    board.pin_remembered(951, &notes_rule).unwrap();
    board.pin(952).unwrap();
    board.opacity(952, 70).unwrap();
    shared.borrow_mut().log.clear();

    // Start Peek: auto-pinned remembered window also fades to ~10% + click-through,
    // and remembered rules are NOT overwritten or persisted with peek values.
    assert!(board.start_peek().unwrap());
    assert_eq!(shared.borrow().windows[&951].alpha, Some(26));
    assert_ne!(shared.borrow().windows[&951].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(shared.borrow().windows[&952].alpha, Some(26));
    assert_ne!(shared.borrow().windows[&952].ex_style & EX_TRANSPARENT, 0);
    assert!(!shared.borrow().log.iter().any(|l| l == "save_settings"));
    assert_eq!(board.settings.rule_for(&notes_rule.exe), Some(&notes_rule));

    // Remembering a window mid-peek saves its real effect (70% / false), never peek values.
    board.set_remember(952, true).unwrap();
    assert_eq!(
        board.settings.rule_for(r"C:\Apps\Editor.exe"),
        Some(&RememberRule {
            exe: r"C:\Apps\Editor.exe".into(),
            opacity: 70,
            click_through: false,
            off_record: false,
            chromium: false,
            aumid: None,
        })
    );

    // Auto-pinning a newly opened remembered window mid-peek applies peek visually
    // while keeping its saved remembered effect for when Peek ends.
    board.pin_remembered(953, &calc_rule).unwrap();
    assert_eq!(shared.borrow().windows[&953].alpha, Some(26));
    assert_ne!(shared.borrow().windows[&953].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(board.settings.rule_for(&calc_rule.exe), Some(&calc_rule));

    // End Peek: every window (including the one auto-pinned mid-peek) returns to its saved state.
    assert!(board.end_peek().unwrap());
    let s = shared.borrow();
    assert_eq!(s.windows[&951].alpha, Some(166)); // 65%
    assert_eq!(s.windows[&951].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(s.windows[&952].alpha, Some(179)); // 70%
    assert_eq!(s.windows[&952].ex_style & EX_TRANSPARENT, 0);
    assert_eq!(s.windows[&953].alpha, Some(140)); // 55%
    assert_ne!(s.windows[&953].ex_style & EX_TRANSPARENT, 0);
    // Double-check no rule ever stored peek opacity.
    assert!(
        board
            .settings
            .remembered
            .iter()
            .all(|r| r.opacity != PEEK_OPACITY)
    );
}

#[test]
fn prune_restores_still_existing_window_instead_of_dropping_silently() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        801,
        FakeWindow::plain(500, "orca.exe", "Chrome_WidgetWin_1", 0x0000_0100),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(801).unwrap();
    board.opacity(801, 88).unwrap();
    assert_eq!(shared.borrow().windows[&801].alpha, Some(224));
    assert!(shared.borrow().windows[&801].topmost);

    // Simulate matches() failing (class changed) while the same-PID window still exists.
    shared
        .borrow_mut()
        .windows
        .get_mut(&801)
        .unwrap()
        .class_name = "Chrome_WidgetWin_2".into();

    // First: if restore fails during prune, keep the pin in board + journal so Unpin all can recover it.
    shared
        .borrow_mut()
        .windows
        .get_mut(&801)
        .unwrap()
        .fail_restore = Some("temporary error".into());
    let err = board.prune().unwrap_err();
    assert!(err.contains("temporary error"));
    assert_eq!(board.pins().len(), 1);
    assert_eq!(shared.borrow().journal.len(), 1);
    assert!(shared.borrow().windows[&801].topmost);

    // Once restore can succeed, prune restores original ex-style/alpha/topmost, clears journal, and signals change.
    shared
        .borrow_mut()
        .windows
        .get_mut(&801)
        .unwrap()
        .fail_restore = None;
    assert!(board.prune().unwrap());
    assert!(board.pins().is_empty());
    let s = shared.borrow();
    assert!(s.journal.is_empty());
    assert!(s.log.contains(&"restore:801".to_string()));
    assert_eq!(s.windows[&801].ex_style, 0x0000_0100);
    assert!(!s.windows[&801].topmost);
    assert_eq!(s.windows[&801].alpha, None);
}

#[test]
fn unpin_all_and_apply_restore_mismatched_live_window_without_stranding_it() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    shared.borrow_mut().windows.insert(
        802,
        FakeWindow::plain(600, "orca.exe", "Chrome_WidgetWin_1", 0x0000_0100),
    );
    shared.borrow_mut().windows.insert(
        803,
        FakeWindow::plain(601, "orca.exe", "Chrome_WidgetWin_1", 0x0000_0200),
    );

    let mut board = make_board(&shared, Settings::default(), vec![]);
    board.pin(802).unwrap();
    board.opacity(802, 88).unwrap();
    board.pin(803).unwrap();
    board.opacity(803, 75).unwrap();

    // Window 802: matches() fails while same-PID window still exists -> unpin_all restores it.
    shared
        .borrow_mut()
        .windows
        .get_mut(&802)
        .unwrap()
        .class_name = "Chrome_WidgetWin_2".into();
    // Window 803: matches() fails while same-PID window still exists -> opacity() prunes & restores it.
    shared
        .borrow_mut()
        .windows
        .get_mut(&803)
        .unwrap()
        .class_name = "Chrome_WidgetWin_2".into();

    let err = board.opacity(803, 50).unwrap_err();
    assert_eq!(err, "Window closed.");
    assert!(board.pins().is_empty());
    {
        let s = shared.borrow();
        assert!(s.journal.is_empty());
        assert_eq!(s.windows[&802].ex_style, 0x0000_0100);
        assert!(!s.windows[&802].topmost);
        assert_eq!(s.windows[&802].alpha, None);
        assert_eq!(s.windows[&803].ex_style, 0x0000_0200);
        assert!(!s.windows[&803].topmost);
        assert_eq!(s.windows[&803].alpha, None);
    }

    // Re-pin 802 and verify direct unpin_all also restores a mismatched live window.
    board.pin(802).unwrap();
    board.opacity(802, 88).unwrap();
    shared
        .borrow_mut()
        .windows
        .get_mut(&802)
        .unwrap()
        .class_name = "Chrome_WidgetWin_3".into();
    board.unpin_all().unwrap();
    assert!(board.pins().is_empty());
    let s = shared.borrow();
    assert!(s.journal.is_empty());
    assert_eq!(s.windows[&802].ex_style, 0x0000_0100);
    assert!(!s.windows[&802].topmost);
    assert_eq!(s.windows[&802].alpha, None);
}
