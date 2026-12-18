use super::*;
use crate::{
    core::{Recovery, Settings},
    store::Store,
    win::Desktop,
};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};

fn entry(hwnd: Hwnd) -> Original {
    Original {
        hwnd,
        pid: std::process::id(),
        class_name: "Static".into(),
        exe: "fixture.exe".into(),
        original_ex_style: 0,
        was_topmost: false,
        original_alpha: None,
        color_key: 0,
        layer_flags: 0,
    }
}

fn moved(hwnd: Hwnd) -> Recovery {
    Recovery {
        saved: entry(hwnd),
        placement: Some(Placement {
            screen: [-1928, -8, 8, 1048],
            normal: [-1740, 135, -800, 815],
            min: [-1, -1],
            max: [-8, -8],
            maximized: true,
        }),
    }
}

#[test]
fn parking_clears_taskbars_and_monitors_in_every_direction() {
    for (desktop, window) in [
        ([0, 0, 1920, 1080], [200, 50, 1100, 600]),
        ([-3840, -920, 2560, 1440], [-3750, -850, -2210, 1100]),
        ([-1280, -2160, 7680, 2880], [-220, -230, 1800, 1480]),
        ([0, 0, 3840, 2160], [-8, -8, 3848, 2168]),
        ([-32000, -1000, 32000, 1200], [31100, 100, 31900, 700]),
    ] {
        let (d, r) = (rect(desktop), rect(window));
        let (x, y) = parking(r, d).unwrap();
        let parked = rect([x, y, x + r.right - r.left, y + r.bottom - r.top]);
        assert!(outside(parked, d));
        assert!(outside(
            rect([x, y, parked.right + 500, parked.bottom + 500]),
            d
        ));
        assert!(i16::try_from(parked.left).is_ok() && i16::try_from(parked.right - 1).is_ok());
    }
    assert!(
        parking(
            rect([0, 0, 1000, 600]),
            rect([-32768, -32768, 32768, 32768])
        )
        .is_err()
    );
    assert!(parking(rect([0, 0, 1000, 600]), RECT::default()).is_err());
}

#[test]
fn scaled_source_resize_and_signed_wheel_coordinates_share_a_transform() {
    let anchor = rect([-1400, -800, 100, 100]); // 150% display
    let initial = rect([2000, -900, 3000, -300]); // 100% display
    assert_eq!(destination(anchor, initial, initial), anchor);
    let resized = rect([2000, -900, 2800, -400]);
    let target = destination(anchor, initial, resized);
    assert_eq!(edges(target), [-1400, -800, -200, -50]);
    assert_eq!(
        mapped_point(target, resized, POINT { x: -800, y: -425 }),
        Some(POINT { x: 2400, y: -650 })
    );
    assert!(mapped_point(target, resized, POINT { x: -200, y: -400 }).is_none());
}

#[test]
fn only_interactive_hosts_offer_a_caption_drag() {
    let style = WS_EX_LAYERED.0 | WS_EX_NOACTIVATE.0;
    assert_eq!(hit_test(style), LRESULT(HTCAPTION as isize));
    assert_eq!(
        hit_test(style | WS_EX_TRANSPARENT.0),
        LRESULT(HTTRANSPARENT as isize)
    );
}

#[test]
fn drag_and_dpi_change_rebase_resizes_on_the_last_parked_frame() {
    let host = rect([20, 40, 620, 340]);
    let source = rect([4000, 40, 4400, 240]);
    let mut anchor = Anchor::new(host, source);
    let resized = rect([4000, 40, 4500, 340]);
    assert_eq!(edges(anchor.target(host, resized)), [20, 40, 770, 490]);
    let dragged = rect([-800, -70, -50, 380]);
    assert_eq!(anchor.target(dragged, resized), dragged);
    // During one pump interval the host moves to a 100% display and the
    // source shrinks. The new DPI must apply to the resize exactly once.
    let transferred = rect([-700, -900, -200, -600]);
    let target = anchor.target(transferred, source);
    assert_eq!(edges(target), [-700, -900, -300, -700]);
    assert_eq!(anchor.target(target, resized), transferred);
}

#[test]
fn moving_a_rounded_frame_preserves_the_scale() {
    let host = rect([0, 0, 151, 151]);
    let source = rect([4000, 0, 4100, 100]);
    let mut anchor = Anchor::new(host, source);
    let small = anchor.target(host, rect([4000, 0, 4050, 50]));
    assert_eq!(edges(small), [0, 0, 76, 76]);
    let moved = rect([10, 30, 86, 106]);
    assert_eq!(edges(anchor.target(moved, source)), [10, 30, 161, 181]);
}

#[test]
fn moving_a_maximized_pin_replaces_its_old_workspace_restore_bounds() {
    let mut p = moved(1).placement.unwrap();
    p.follow(rect(p.screen), (0, 0));
    assert_eq!(Some(p), moved(1).placement);
    p.follow(rect([-900, 130, -100, 580]), (48, 32));
    assert_eq!(p.screen, [-900, 130, -100, 580]);
    assert_eq!(p.normal, [-948, 98, -148, 548]);
    assert!(!p.maximized);
    assert_eq!(p.max, [-1, -1]);
}

#[test]
fn journal_reads_old_rows_and_round_trips_mixed_placements() {
    let old = r#"[{"hwnd":42,"pid":99,"className":"Edit","exe":"app","originalExStyle":4,"wasTopmost":false,"originalAlpha":null}]"#;
    let mut rows: Vec<Recovery> = serde_json::from_str(old).unwrap();
    assert_eq!(rows[0].placement, None);
    assert_eq!(rows[0].saved.layer_flags, 0);
    rows.push(moved(43));
    let json = serde_json::to_value(&rows).unwrap();
    assert!(json[0].get("placement").is_none());
    assert_eq!(json[1]["placement"]["normal"][0], -1740);
    assert_eq!(serde_json::from_value::<Vec<Recovery>>(json).unwrap(), rows);
}

#[derive(Default)]
struct Fake {
    restored: Cell<Option<Placement>>,
    attempts: Cell<u32>,
    styles: Cell<u32>,
    refuse: Cell<bool>,
}

impl Windows for Fake {
    fn snapshot(&self, _: Hwnd) -> Result<Original> {
        unreachable!()
    }
    fn matches(&self, s: &Original) -> bool {
        s.hwnd != 99
    }
    fn apply(&self, _: &Original, _: Effect) -> Result<()> {
        Ok(())
    }
    fn restore(&self, _: &Original) -> Result<()> {
        self.styles.set(self.styles.get() + 1);
        Ok(())
    }
    fn restore_placement(&self, _: &Original, p: &Placement) -> Result<()> {
        self.restored.set(Some(*p));
        self.attempts.set(self.attempts.get() + 1);
        if self.refuse.get() {
            Err("window rejected move".into())
        } else {
            Ok(())
        }
    }
}

#[test]
fn recovery_skips_replaced_windows_and_keeps_failed_moves_retryable() {
    let dir = std::env::temp_dir().join(format!("pingleam-off-record-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut board = Board::new(
        Fake::default(),
        Store(dir.clone()),
        Settings::default(),
        vec![moved(1), moved(99), entry(3).into()],
    );
    board.persist().unwrap();
    assert_eq!(board.journal.load().unwrap().len(), 3);
    assert!(!board.pins()[0].off_record());
    board.windows.refuse.set(true);
    assert!(board.unpin_all().is_err());
    assert_eq!(board.windows.restored.get(), moved(1).placement);
    assert_eq!(board.windows.attempts.get(), 1);
    assert_eq!(board.windows.styles.get(), 2);
    assert_eq!(board.journal.load().unwrap(), vec![moved(1)]);
    board.windows.refuse.set(false);
    board.unpin_all().unwrap();
    assert_eq!(board.windows.attempts.get(), 2);
    assert!(board.journal.load().unwrap().is_empty());
    std::fs::remove_file(dir.join("restore.json")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[derive(Default)]
struct Memory(Cell<bool>);
impl Journal for Memory {
    fn save(&self, _: &[&Original]) -> Result<()> {
        Ok(())
    }
    fn save_pins(&self, pins: &[Pin]) -> Result<()> {
        self.0.set(pins.iter().any(|p| p.placement.is_some()));
        Ok(())
    }
}

fn fake_mirror() -> Mirror {
    Mirror {
        tx: None,
        worker: None,
        hwnd: 0,
        tracking: Tracking::new(&entry(1), moved(1).placement.unwrap(), None),
    }
}

#[test]
fn off_unpin_and_quit_use_live_bounds_even_before_a_checkpoint() {
    for operation in ["off", "unpin", "quit"] {
        let mut board = Board::new(
            Fake::default(),
            Memory::default(),
            Settings::default(),
            vec![moved(1)],
        );
        let mirror = fake_mirror();
        let target = rect([-1350, 145, -870, 405]);
        mirror.tracking.record(target, (0, 0));
        board.pins[0].mirror = Some(mirror);
        match operation {
            "off" => board.set_off_record(1, false),
            "unpin" => board.unpin(1),
            _ => board.unpin_all(),
        }
        .unwrap();
        let p = board.windows.restored.get().unwrap();
        assert_eq!(p.screen, edges(target));
        assert_eq!(p.normal, p.screen);
        assert!(!p.maximized);
    }
}

#[test]
fn failed_restore_saves_a_final_move_for_retry_after_restart() {
    let dir = std::env::temp_dir().join(format!("pingleam-restore-move-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    for off in [false, true] {
        let mut board = Board::new(
            Fake::default(),
            Store(dir.clone()),
            Settings::default(),
            vec![moved(1)],
        );
        board.persist().unwrap();
        let mirror = fake_mirror();
        let target = rect([-820, 80, -440, 330]);
        mirror.tracking.record(target, (0, 0));
        board.pins[0].mirror = Some(mirror);
        board.windows.refuse.set(true);
        let result = if off {
            board.set_off_record(1, false)
        } else {
            board.unpin(1)
        };
        assert!(result.is_err());
        assert_eq!(
            board.journal.load().unwrap()[0].placement.unwrap().screen,
            edges(target)
        );
    }
    std::fs::remove_file(dir.join("restore.json")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn crash_recovery_uses_the_last_checkpoint_and_retries_a_failed_write() {
    let dir = std::env::temp_dir().join(format!("pingleam-drag-{}", std::process::id()));
    let mut board = Board::new(
        Fake::default(),
        Store(dir.clone()),
        Settings::default(),
        vec![moved(1)],
    );
    let mirror = fake_mirror();
    let target = rect([-1120, 160, -600, 520]);
    mirror.tracking.record(target, (0, 40));
    board.pins[0].mirror = Some(mirror);
    // No directory yet. Retrying must not need another move.
    assert!(board.checkpoint(false).is_err());
    std::fs::create_dir(&dir).unwrap();
    board.checkpoint(false).unwrap();
    let saved = board.journal.load().unwrap();
    drop(board);
    let mut recovered = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        saved,
    );
    recovered.unpin_all().unwrap();
    let p = recovered.windows.restored.get().unwrap();
    assert_eq!(p.screen, edges(target));
    assert_eq!(p.normal, [-1120, 120, -600, 480]);
    std::fs::remove_file(dir.join("restore.json")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn no_move_without_durable_placement_and_startup_error_rolls_back() {
    struct FailingJournal;
    impl Journal for FailingJournal {
        fn save(&self, _: &[&Original]) -> Result<()> {
            Err("disk full".into())
        }
        fn save_pins(&self, _: &[Pin]) -> Result<()> {
            Err("disk full".into())
        }
    }
    let placement = moved(1).placement.unwrap();
    let mut board = Board::new(
        Fake::default(),
        FailingJournal,
        Settings::default(),
        vec![entry(1)],
    );
    assert_eq!(
        board
            .begin_mirror(0, placement, |_, _| panic!(
                "source moved before journal write"
            ))
            .unwrap_err(),
        "disk full"
    );
    assert_eq!(board.pins()[0].placement, None);
    assert_eq!(board.windows.attempts.get(), 0);

    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![entry(1)],
    );
    let err = board
        .begin_mirror(0, placement, |_, pin| {
            assert_eq!(pin.placement, Some(placement));
            Err("affinity rejected".into())
        })
        .unwrap_err();
    assert_eq!(err, "affinity rejected");
    assert_eq!(board.windows.attempts.get(), 1);
    assert!(!board.journal.0.get());
    assert_eq!(board.pins()[0].placement, None);
    assert!(!board.pins()[0].off_record());
}

#[test]
fn click_through_and_opacity_reach_the_host_and_survive_switching_off() {
    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![entry(1)],
    );
    // A channel in place of the native host exercises the real effect routing
    // without displaying a window or interacting with any desktop.
    let (tx, rx) = mpsc::channel();
    let (sent, received) = mpsc::channel();
    board.toggle(1).unwrap();
    board
        .begin_mirror(0, moved(1).placement.unwrap(), |_, pin| {
            assert!(pin.effect.click_through);
            Ok(Mirror {
                tx: Some(tx),
                worker: Some(thread::spawn(move || {
                    for effect in rx {
                        sent.send(effect).unwrap();
                    }
                    Ok(())
                })),
                hwnd: 0,
                tracking: Tracking::new(&pin.saved, pin.placement.unwrap(), None),
            })
        })
        .unwrap();
    assert!(board.pins()[0].off_record());
    board.opacity(1, 53).unwrap();
    board.toggle(1).unwrap();
    board.toggle(1).unwrap();
    board.set_off_record(1, false).unwrap();
    for click_through in [true, false, true] {
        assert_eq!(
            received.recv().unwrap(),
            Effect {
                opacity: 53,
                click_through
            }
        );
    }
    let pin = &board.pins()[0];
    assert!(!pin.off_record());
    assert_eq!(
        pin.effect,
        Effect {
            opacity: 53,
            click_through: true
        }
    );
    assert!(board.touch_source(1).is_err());
}

#[test]
fn failed_host_clears_off_record_and_keeps_recovery_placement() {
    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![moved(1)],
    );
    board.pins[0].mirror = Some(fake_mirror());
    assert!(board.prune().unwrap_err().contains("Off-record stopped"));
    assert!(!board.pins()[0].off_record());
    assert_eq!(board.pins()[0].placement, moved(1).placement);
    assert!(!board.prune().unwrap());
}

#[test]
fn off_restores_placement_once_and_keeps_the_pin() {
    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![moved(1)],
    );
    board.windows.refuse.set(true);
    assert!(board.set_off_record(1, false).is_err());
    assert!(board.pins()[0].placement.is_some());
    board.windows.refuse.set(false);
    board.set_off_record(1, false).unwrap();
    assert!(!board.journal.0.get());
    assert!(board.pins()[0].placement.is_none());
    board.unpin(1).unwrap();
    assert_eq!(board.windows.attempts.get(), 2);
    assert_eq!(board.windows.styles.get(), 1);
}

// The ignored test uses only disposable windows created by this test thread.
// Desktop normally (correctly) rejects PinGleam's own windows.
struct Fixture(HWND);
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

impl Fixture {
    fn popup(fill: u32) -> Self {
        unsafe {
            let h = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                w!("STATIC"),
                w!("PinGleam mirror fixture"),
                WS_POPUP | WINDOW_STYLE(fill),
                64,
                64,
                320,
                240,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                64,
                64,
                320,
                240,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
            .unwrap();
            Self(h)
        }
    }
}

impl Windows for Fixture {
    fn matches(&self, s: &Original) -> bool {
        self.0 == handle(s.hwnd) && unsafe { IsWindow(Some(self.0)) }.as_bool()
    }
    fn snapshot(&self, id: Hwnd) -> Result<Original> {
        assert_eq!(handle(id), self.0);
        Ok(Original {
            original_ex_style: unsafe { GetWindowLongW(self.0, GWL_EXSTYLE) } as u32,
            was_topmost: true,
            ..entry(id)
        })
    }
    fn apply(&self, s: &Original, effect: Effect) -> Result<()> {
        Desktop.apply(s, effect)
    }
    fn restore(&self, s: &Original) -> Result<()> {
        Desktop.restore(s)
    }
}

// Read only a tiny patch at the fixture center. Never save desktop pixels.
fn sample() -> u32 {
    let start = Instant::now();
    unsafe {
        while start.elapsed() < Duration::from_millis(350) {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
            thread::sleep(Duration::from_millis(10));
        }
        DwmFlush().unwrap();
        let screen = GetDC(None);
        let dc = CreateCompatibleDC(Some(screen));
        let bitmap = CreateCompatibleBitmap(screen, 16, 16);
        let old = SelectObject(dc, bitmap.into());
        let copy = BitBlt(
            dc,
            0,
            0,
            16,
            16,
            Some(screen),
            216,
            176,
            SRCCOPY | CAPTUREBLT,
        );
        let pixels: Vec<_> = (0..16).map(|i| GetPixel(dc, i, i).0).collect();
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        copy.unwrap();
        assert!(pixels.iter().all(|&v| v != u32::MAX && v == pixels[0]));
        pixels[0]
    }
}

#[test]
#[ignore = "creates visible fixtures and captures their desktop region, run only on an idle desktop"]
fn mirror_capture() {
    let _dpi = Physical::enter().unwrap();
    let _backdrop = Fixture::popup(6); // SS_WHITERECT
    let white = sample();
    let source = Fixture::popup(4); // SS_BLACKRECT
    let id = source.0.0 as usize;
    let mut board = Board::new(
        source,
        Memory::default(),
        Settings::default(),
        Vec::<Original>::new(),
    );
    board.pin(id).unwrap();
    board.opacity(id, 100).unwrap();
    let black = sample();
    assert_ne!(white, black);
    let original = bounds(handle(id)).unwrap();
    board.set_off_record(id, true).unwrap();
    assert!(board.journal.0.get());
    assert_eq!(sample(), white);
    let host = handle(board.pins()[0].mirror.as_ref().unwrap().hwnd);
    protected(host).unwrap();
    assert_eq!(bounds(host).unwrap(), original);
    assert!(outside(bounds(handle(id)).unwrap(), desktop()));

    // Control: a second, deliberately unprotected destination proves that the
    // parked thumbnail renders AND tracks an off-screen repaint.
    {
        let pin = &board.pins()[0];
        let control = Host::new(
            Tracking::new(&pin.saved, pin.placement.unwrap(), None),
            original,
        )
        .unwrap();
        unsafe {
            SetWindowDisplayAffinity(control.hwnd, WDA_NONE).unwrap();
        }
        control.draw(original, board.pins()[0].effect).unwrap();
        assert_eq!(sample(), black);
        let patch = Fixture(unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WINDOW_STYLE(6),
                80,
                60,
                160,
                120,
                Some(handle(id)),
                None,
                None,
                None,
            )
            .unwrap()
        });
        assert_eq!(sample(), white);
        drop(patch);
        assert_eq!(sample(), black);
    }
    assert_eq!(sample(), white);
    let hit = || unsafe { SendMessageW(host, WM_NCHITTEST, None, Some(LPARAM((176 << 16) | 216))) };
    assert_eq!(hit(), LRESULT(HTCAPTION as isize));
    unsafe {
        SetWindowPos(
            host,
            None,
            79,
            89,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
    }
    board.toggle(id).unwrap();
    unsafe {
        SetWindowPos(
            handle(id),
            None,
            0,
            0,
            384,
            288,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .unwrap();
    }
    assert_eq!(sample(), white);
    let resized = bounds(host).unwrap();
    assert_eq!((resized.left, resized.top), (79, 89));
    assert_eq!(hit(), LRESULT(HTTRANSPARENT as isize));
    assert_eq!(
        (resized.right - resized.left, resized.bottom - resized.top),
        (384, 288)
    );
    assert_ne!(
        unsafe { GetWindowLongW(host, GWL_EXSTYLE) } as u32 & WS_EX_TRANSPARENT.0,
        0
    );
    board.toggle(id).unwrap();
    board.set_off_record(id, false).unwrap();
    assert!(!board.journal.0.get());
    assert_eq!(bounds(handle(id)).unwrap(), resized);
    assert_eq!(sample(), black);
    board.unpin_all().unwrap();
}
