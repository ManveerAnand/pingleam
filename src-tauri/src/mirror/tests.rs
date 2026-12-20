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
fn hit_test_covers_all_edges_corners_interior_dpi_maximized_and_click_through() {
    assert_eq!(resize_border(0), 8);
    assert_eq!(resize_border(96), 8);
    assert_eq!(resize_border(120), 10);
    assert_eq!(resize_border(144), 12);
    assert_eq!(resize_border(192), 16);

    let style = WS_EX_LAYERED.0 | WS_EX_TOOLWINDOW.0;
    for r in [
        rect([100, 100, 700, 500]),
        rect([-1920, -1080, -1120, -480]),
    ] {
        let b = resize_border(144); // 12 px at 150% DPI
        let cx = (r.left + r.right) / 2;
        let cy = (r.top + r.bottom) / 2;
        let cases = [
            (
                POINT {
                    x: r.left,
                    y: r.top,
                },
                HTTOPLEFT,
            ),
            (
                POINT {
                    x: r.left + b - 1,
                    y: r.top + b - 1,
                },
                HTTOPLEFT,
            ),
            (
                POINT {
                    x: r.right - 1,
                    y: r.top,
                },
                HTTOPRIGHT,
            ),
            (
                POINT {
                    x: r.left,
                    y: r.bottom - 1,
                },
                HTBOTTOMLEFT,
            ),
            (
                POINT {
                    x: r.right - 1,
                    y: r.bottom - 1,
                },
                HTBOTTOMRIGHT,
            ),
            (POINT { x: r.left, y: cy }, HTLEFT),
            (
                POINT {
                    x: r.left + b - 1,
                    y: cy,
                },
                HTLEFT,
            ),
            (
                POINT {
                    x: r.left + b,
                    y: cy,
                },
                HTCAPTION,
            ),
            (
                POINT {
                    x: r.right - 1,
                    y: cy,
                },
                HTRIGHT,
            ),
            (
                POINT {
                    x: r.right - b,
                    y: cy,
                },
                HTRIGHT,
            ),
            (
                POINT {
                    x: r.right - b - 1,
                    y: cy,
                },
                HTCAPTION,
            ),
            (POINT { x: cx, y: r.top }, HTTOP),
            (
                POINT {
                    x: cx,
                    y: r.top + b - 1,
                },
                HTTOP,
            ),
            (
                POINT {
                    x: cx,
                    y: r.top + b,
                },
                HTCAPTION,
            ),
            (
                POINT {
                    x: cx,
                    y: r.bottom - 1,
                },
                HTBOTTOM,
            ),
            (
                POINT {
                    x: cx,
                    y: r.bottom - b,
                },
                HTBOTTOM,
            ),
            (
                POINT {
                    x: cx,
                    y: r.bottom - b - 1,
                },
                HTCAPTION,
            ),
            (POINT { x: cx, y: cy }, HTCAPTION),
        ];
        for (pt, expected) in cases {
            let expected_client = if expected == HTCAPTION {
                HTCLIENT
            } else {
                expected
            };
            assert_eq!(
                hit_test(style, r, pt, b, false, false, Some(HTCLIENT as isize), 32),
                LRESULT(expected_client as isize),
                "client rect={r:?} pt={pt:?}"
            );
            assert_eq!(
                hit_test(style, r, pt, b, false, false, Some(HTCAPTION as isize), 32),
                LRESULT(expected as isize),
                "caption rect={r:?} pt={pt:?}"
            );
            // Alt+drag turns interior into HTCAPTION while preserving outer resize borders.
            assert_eq!(
                hit_test(style, r, pt, b, false, true, Some(HTCLIENT as isize), 32),
                LRESULT(expected as isize),
                "alt-drag rect={r:?} pt={pt:?}"
            );
            // Maximized mirrors skip edge resizing: caption drags/restores, client stays clickable.
            assert_eq!(
                hit_test(style, r, pt, b, true, false, Some(HTCAPTION as isize), 32),
                LRESULT(HTCAPTION as isize),
                "maximized caption rect={r:?} pt={pt:?}"
            );
            assert_eq!(
                hit_test(style, r, pt, b, true, false, Some(HTCLIENT as isize), 32),
                LRESULT(HTCLIENT as isize),
                "maximized client rect={r:?} pt={pt:?}"
            );
            // Click-through always passes input through everywhere.
            assert_eq!(
                hit_test(
                    style | WS_EX_TRANSPARENT.0,
                    r,
                    pt,
                    b,
                    false,
                    false,
                    Some(HTCLIENT as isize),
                    32
                ),
                LRESULT(HTTRANSPARENT as isize),
                "click-through rect={r:?} pt={pt:?}"
            );
            assert_eq!(
                hit_test(
                    style | WS_EX_TRANSPARENT.0,
                    r,
                    pt,
                    b,
                    true,
                    false,
                    Some(HTCAPTION as isize),
                    32
                ),
                LRESULT(HTTRANSPARENT as isize),
                "click-through maximized rect={r:?} pt={pt:?}"
            );
        }
        // Hung-app fallback (source_ht = None): top fallback strip stays draggable, body stays client.
        assert_eq!(
            hit_test(
                style,
                r,
                POINT {
                    x: cx,
                    y: r.top + b + 4,
                },
                b,
                false,
                false,
                None,
                caption_fallback_height(144)
            ),
            LRESULT(HTCAPTION as isize)
        );
        assert_eq!(
            hit_test(
                style,
                r,
                POINT { x: cx, y: cy },
                b,
                false,
                false,
                None,
                caption_fallback_height(144)
            ),
            LRESULT(HTCLIENT as isize)
        );
    }

    // Tiny window must leave a valid non-overlapping interior.
    let tiny = rect([10, 10, 20, 20]);
    assert_eq!(
        hit_test(
            style,
            tiny,
            POINT { x: 15, y: 15 },
            8,
            false,
            false,
            Some(HTCLIENT as isize),
            32
        ),
        LRESULT(HTCLIENT as isize)
    );
    assert_eq!(
        hit_test(
            style,
            tiny,
            POINT { x: 10, y: 15 },
            8,
            false,
            false,
            Some(HTCLIENT as isize),
            32
        ),
        LRESULT(HTLEFT as isize)
    );
}

#[test]
fn coordinate_mapping_accounts_for_thumbnail_rect_extended_frame_dpi_and_drag_clamp() {
    // DWM thumbnail renders DWMWA_EXTENDED_FRAME_BOUNDS (excluding the invisible 9px border).
    let win_rect = rect([2592, 100, 3112, 480]); // 520x380
    let ext_frame = rect([2601, 100, 3103, 471]); // 502x371
    assert_eq!(source_visible_rect(win_rect, Some(ext_frame)), ext_frame);
    // Stale pre-park DWM bounds outside GetWindowRect must fall back to GetWindowRect.
    let stale_pre_park = rect([109, 100, 611, 471]);
    assert_eq!(
        source_visible_rect(win_rect, Some(stale_pre_park)),
        win_rect
    );
    assert_eq!(source_visible_rect(win_rect, None), win_rect);

    // Thumbnail rect smaller than host rect (e.g., mid-resize or clamped source).
    let host_rect = rect([-1000, -500, -200, 100]); // 800x600 on negative-origin monitor
    let thumb_screen = thumbnail_screen_rect(host_rect, [0, 0, 600, 400]);
    assert_eq!(edges(thumb_screen), [-1000, -500, -400, -100]);
    // Fallback when thumbnail rect is empty.
    assert_eq!(thumbnail_screen_rect(host_rect, [0, 0, 0, 0]), host_rect);

    // Mixed DPI mapping (600x400 thumbnail @ 150% -> 400x267 source @ 100%)
    let src_lo = rect([2600, 200, 3000, 467]);
    assert_eq!(
        mapped_point(thumb_screen, src_lo, POINT { x: -700, y: -300 }),
        Some(POINT { x: 2800, y: 333 })
    );
    // Outside thumbnail returns None for normal clicks, but clamps cleanly during active drags.
    assert_eq!(
        mapped_point(thumb_screen, src_lo, POINT { x: -300, y: -50 }),
        None
    );
    assert_eq!(
        mapped_point_clamped(thumb_screen, src_lo, POINT { x: -300, y: -50 }),
        Some(POINT { x: 2999, y: 466 })
    );
    assert_eq!(
        mapped_point_clamped(thumb_screen, src_lo, POINT { x: -1200, y: -700 }),
        Some(POINT { x: 2600, y: 200 })
    );

    // Legacy DPI-unaware target client scaling (150% physical 900x600 -> 96-DPI logical 600x400).
    assert_eq!(
        scale_client_point(POINT { x: 150, y: 300 }, (900, 600), (600, 400)),
        POINT { x: 100, y: 200 }
    );
    // Per-monitor V2 1:1 fast path leaves coordinates untouched (including negative drag coords).
    assert_eq!(
        scale_client_point(POINT { x: -12, y: 45 }, (600, 400), (600, 400)),
        POINT { x: -12, y: 45 }
    );
}

#[test]
fn focus_activation_and_move_throttling_rules() {
    assert_eq!(mouse_activate_result(true, true), MA_NOACTIVATE as isize);
    assert_eq!(mouse_activate_result(false, true), MA_NOACTIVATE as isize);
    assert_eq!(mouse_activate_result(false, false), MA_ACTIVATE as isize);

    assert!(is_window_chrome_button(HTMINBUTTON as isize));
    assert!(is_window_chrome_button(HTMAXBUTTON as isize));
    assert!(is_window_chrome_button(HTCLOSE as isize));
    assert!(!is_window_chrome_button(HTCLIENT as isize));
    assert!(!is_window_chrome_button(HTCAPTION as isize));

    let t0 = Instant::now();
    let p1 = POINT { x: 10, y: 20 };
    let p2 = POINT { x: 15, y: 25 };
    assert!(should_forward_move(None, t0, p1, false));
    // Identical position is always coalesced.
    assert!(!should_forward_move(
        Some((t0, p1)),
        t0 + Duration::from_millis(50),
        p1,
        true
    ));
    // Hover throttles to 16ms; drag throttles to 8ms.
    assert!(!should_forward_move(
        Some((t0, p1)),
        t0 + Duration::from_millis(10),
        p2,
        false
    ));
    assert!(should_forward_move(
        Some((t0, p1)),
        t0 + Duration::from_millis(10),
        p2,
        true
    ));
    assert!(should_forward_move(
        Some((t0, p1)),
        t0 + Duration::from_millis(16),
        p2,
        false
    ));
}

#[test]
fn host_resize_and_dpi_mapping_keep_thumbnail_one_to_one() {
    // 1:1 DPI case: host and parked source share physical scale.
    let host = rect([100, 100, 700, 500]); // 600x400
    let source = rect([2000, 100, 2600, 500]); // 600x400
    let mut anchor = Anchor::new(host, source);
    let bigger_host = rect([100, 100, 1100, 750]); // 1000x650
    assert_eq!(
        anchor.reconcile(bigger_host, source, true),
        SyncAction::ResizeSource { size: (1000, 650) }
    );
    // Before source finishes resizing, thumbnail stays 1:1 with actual source (no stretch).
    assert_eq!(anchor.thumbnail_size(source), (600, 400));
    let bigger_source = rect([2000, 100, 3000, 750]);
    assert_eq!(anchor.thumbnail_size(bigger_source), (1000, 650));
    anchor.finish_host_resize(bigger_host, bigger_source);
    assert_eq!(
        anchor.reconcile(bigger_host, bigger_source, false),
        SyncAction::None
    );
    // Dragging out and back to the starting size before WM_EXITSIZEMOVE still settles source to host.
    let stale_larger_source = rect([2000, 100, 3200, 850]);
    assert_eq!(
        anchor.reconcile(bigger_host, stale_larger_source, true),
        SyncAction::ResizeSource { size: (1000, 650) }
    );

    // Mixed DPI case: host on 150% (900x600), parked source on 100% (600x400).
    let host_hi = rect([50, 50, 950, 650]);
    let source_lo = rect([3000, 50, 3600, 450]);
    let mut mixed = Anchor::new(host_hi, source_lo);
    let resized_hi = rect([50, 50, 1250, 800]); // 1200x750
    assert_eq!(
        mixed.reconcile(resized_hi, source_lo, true),
        SyncAction::ResizeSource { size: (800, 500) }
    );
    let resized_lo = rect([3000, 50, 3800, 550]); // 800x500
    assert_eq!(mixed.thumbnail_size(resized_lo), (1200, 750));
    mixed.finish_host_resize(resized_hi, resized_lo);
    assert_eq!(
        mixed.reconcile(resized_hi, resized_lo, false),
        SyncAction::None
    );
}

#[test]
fn parked_resize_keeps_source_outside_desktop_and_within_wheel_coords() {
    let d = rect([0, 0, 1920, 1080]);
    // Right-parked window grows in place without moving.
    let right_parked = rect([1952, 100, 2552, 500]);
    let grown = parked_resize_rect(right_parked, (1920, 1040), d).unwrap();
    assert_eq!(edges(grown), [1952, 100, 3872, 1140]);
    assert!(outside(grown, d));

    // Left-parked window growing wider would cross onto the desktop; must relocate atomically.
    let left_parked = rect([-632, 100, -32, 500]);
    let relocated = parked_resize_rect(left_parked, (1200, 800), d).unwrap();
    assert!(outside(relocated, d));
    assert_eq!(rect_size(relocated), (1200, 800));
}

#[test]
fn drag_and_dpi_change_rebase_resizes_on_the_last_parked_frame() {
    let host = rect([20, 40, 620, 340]);
    let source = rect([4000, 40, 4400, 240]);
    let mut anchor = Anchor::new(host, source);
    let resized = rect([4000, 40, 4500, 340]);
    assert_eq!(
        anchor.reconcile(host, resized, false),
        SyncAction::ResizeHost {
            target: rect([20, 40, 770, 490]),
        }
    );
    let dragged = rect([-800, -70, -50, 380]);
    assert_eq!(anchor.reconcile(dragged, resized, false), SyncAction::None);
    // WM_DPICHANGED moves the host to a 100% display, rebasing the ratio to 1:1.
    let transferred = rect([-700, -900, -200, -600]);
    anchor.rebase_dpi(transferred, resized);
    assert_eq!(
        anchor.reconcile(transferred, source, false),
        SyncAction::ResizeHost {
            target: rect([-700, -900, -300, -700]),
        }
    );
    assert_eq!(
        anchor.reconcile(rect([-700, -900, -300, -700]), resized, false),
        SyncAction::ResizeHost {
            target: transferred,
        }
    );
}

#[test]
fn moving_a_rounded_frame_preserves_the_scale() {
    let host = rect([0, 0, 151, 151]);
    let source = rect([4000, 0, 4100, 100]);
    let mut anchor = Anchor::new(host, source);
    assert_eq!(
        anchor.reconcile(host, rect([4000, 0, 4050, 50]), false),
        SyncAction::ResizeHost {
            target: rect([0, 0, 76, 76]),
        }
    );
    let moved = rect([10, 30, 86, 106]);
    assert_eq!(
        anchor.reconcile(moved, source, false),
        SyncAction::ResizeHost {
            target: rect([10, 30, 161, 181]),
        }
    );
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
    hidden: Cell<bool>,
    gone: Cell<bool>,
    vanish_on_move: Cell<bool>,
    refuse_styles: Cell<bool>,
}

impl Windows for Fake {
    fn snapshot(&self, _: Hwnd) -> Result<Original> {
        unreachable!()
    }
    fn matches(&self, s: &Original) -> bool {
        s.hwnd != 99 && !self.gone.get()
    }
    fn is_hidden(&self, s: &Original) -> bool {
        self.matches(s) && self.hidden.get()
    }
    fn apply(&self, _: &Original, _: Effect) -> Result<()> {
        Ok(())
    }
    fn restore(&self, _: &Original) -> Result<()> {
        self.styles.set(self.styles.get() + 1);
        if self.refuse_styles.get() || self.gone.get() {
            Err("window rejected style repair".into())
        } else {
            Ok(())
        }
    }
    fn restore_placement(&self, _: &Original, p: &Placement) -> Result<()> {
        self.restored.set(Some(*p));
        self.attempts.set(self.attempts.get() + 1);
        if self.vanish_on_move.get() {
            self.gone.set(true);
        }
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
    fn is_hidden(&self, s: &Original) -> bool {
        self.matches(s)
            && unsafe { !IsWindowVisible(self.0).as_bool() && !IsIconic(self.0).as_bool() }
    }
    fn snapshot(&self, id: Hwnd) -> Result<Original> {
        assert_eq!(handle(id), self.0);
        let original_ex_style = unsafe { GetWindowLongW(self.0, GWL_EXSTYLE) } as u32;
        let (original_alpha, color_key, layer_flags) = if original_ex_style & WS_EX_LAYERED.0 != 0 {
            let mut key = COLORREF(0);
            let mut alpha = 0u8;
            let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            if unsafe {
                GetLayeredWindowAttributes(
                    self.0,
                    Some(&mut key),
                    Some(&mut alpha),
                    Some(&mut flags),
                )
            }
            .is_ok()
            {
                (
                    (flags.0 & LWA_ALPHA.0 != 0).then_some(alpha),
                    key.0,
                    flags.0,
                )
            } else {
                (None, 0, 0)
            }
        } else {
            (None, 0, 0)
        };
        Ok(Original {
            original_ex_style,
            was_topmost: original_ex_style & WS_EX_TOPMOST.0 != 0,
            original_alpha,
            color_key,
            layer_flags,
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
            bounds(handle(id)).unwrap(),
        )
        .unwrap();
        unsafe {
            SetWindowDisplayAffinity(control.hwnd, WDA_NONE).unwrap();
        }
        control
            .draw(original, rect_size(original), board.pins()[0].effect, true)
            .unwrap();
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
    assert_eq!(hit(), LRESULT(HTCLIENT as isize));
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

#[test]
fn board_target_matches_focused_mirror_host() {
    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![entry(1), entry(2)],
    );
    let (tx, rx) = mpsc::channel::<Effect>();
    let worker = thread::spawn(move || {
        while rx.recv().is_ok() {}
        Ok(())
    });
    board.pins[0].mirror = Some(Mirror {
        tx: Some(tx),
        worker: Some(worker),
        hwnd: 777,
        tracking: Tracking::new(&entry(1), moved(1).placement.unwrap(), None),
    });
    assert_eq!(board.target(777).unwrap(), 1);
    assert_eq!(board.target(999).unwrap(), 2);
}

#[test]
fn hidden_desktop_mirror_resize_maximize_and_minimize() {
    exercise_hidden_mirror(false);
}

#[test]
fn hidden_desktop_minimize_during_parked_resize_preserves_restore_bounds() {
    exercise_hidden_mirror(true);
}

// Minimize the fixture before the mirror thread's synchronous SetWindowPos
// returns. This exercises the race without relying on timing or user input.
unsafe extern "system" fn minimize_on_resize(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
    let result = unsafe { DefSubclassProc(hwnd, msg, w, l) };
    if msg == WM_WINDOWPOSCHANGED && bounds(hwnd).map(rect_size) == Ok((640, 420)) {
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(minimize_on_resize), id);
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        }
    }
    result
}

fn exercise_hidden_mirror(minimize_during_resize: bool) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateDesktopW(
            lpsz_desktop: *const u16,
            lpsz_device: *const u16,
            p_devmode: *const c_void,
            dw_flags: u32,
            dw_desired_access: u32,
            lpsa: *const c_void,
        ) -> *mut c_void;
        fn CloseDesktop(h_desktop: *mut c_void) -> i32;
    }

    // Desktop rights without DESKTOP_SWITCHDESKTOP (0x0100): never shown.
    const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;

    let name = format!(
        "PinGleamMirrorUnit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let hdesk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            HIDDEN_DESKTOP_ACCESS,
            std::ptr::null(),
        )
    };
    assert!(!hdesk.is_null(), "CreateDesktopW failed: {:?}", unsafe {
        GetLastError()
    });
    let raw_desk = hdesk as usize;

    let result = thread::Builder::new()
        .name("mirror-hidden-desktop".into())
        .spawn(move || {
            let ok = unsafe { SetThreadDesktop(raw_desk as *mut c_void) };
            assert!(ok != 0, "SetThreadDesktop failed: {:?}", unsafe {
                GetLastError()
            });
            let _dpi = Physical::enter().unwrap();

            fn pump() {
                unsafe {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&msg);
                    }
                }
                thread::sleep(Duration::from_millis(15));
            }
            fn wait(label: &str, mut cond: impl FnMut() -> bool) {
                let start = Instant::now();
                while !cond() {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "timed out waiting for {label}"
                    );
                    pump();
                }
            }

            let source = Fixture(unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW,
                    w!("STATIC"),
                    w!("PinGleam hidden mirror fixture"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                    120,
                    110,
                    440,
                    300,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            });
            let src = source.0;
            let id = src.0 as usize;
            let mut board = Board::new(
                source,
                Memory::default(),
                Settings::default(),
                Vec::<Original>::new(),
            );
            board.pin(id).unwrap();
            let initial_rect = bounds(src).unwrap();
            board.set_off_record(id, true).unwrap();
            assert!(board.pins()[0].off_record());

            let mirror = board.pins()[0].mirror.as_ref().unwrap();
            let host = handle(mirror.hwnd);
            let tracking = mirror.tracking.clone();
            protected(host).unwrap();
            assert_eq!(bounds(host).unwrap(), initial_rect);
            assert!(outside(bounds(src).unwrap(), desktop()));

            // 1. Hit-test edges, corners, interior and click-through.
            let hr = bounds(host).unwrap();
            let pack =
                |x: i32, y: i32| LPARAM(((y as u16 as usize) << 16 | (x as u16 as usize)) as isize);
            let nchit = |x: i32, y: i32| unsafe {
                SendMessageW(host, WM_NCHITTEST, None, Some(pack(x, y)))
            };
            assert_eq!(nchit(hr.left + 1, hr.top + 1), LRESULT(HTTOPLEFT as isize));
            assert_eq!(
                nchit(hr.right - 2, hr.top + 1),
                LRESULT(HTTOPRIGHT as isize)
            );
            assert_eq!(
                nchit(hr.left + 1, hr.bottom - 2),
                LRESULT(HTBOTTOMLEFT as isize)
            );
            assert_eq!(
                nchit(hr.right - 2, hr.bottom - 2),
                LRESULT(HTBOTTOMRIGHT as isize)
            );
            assert_eq!(
                nchit(hr.left + 1, (hr.top + hr.bottom) / 2),
                LRESULT(HTLEFT as isize)
            );
            assert_eq!(
                nchit(hr.right - 2, (hr.top + hr.bottom) / 2),
                LRESULT(HTRIGHT as isize)
            );
            assert_eq!(
                nchit((hr.left + hr.right) / 2, hr.top + 1),
                LRESULT(HTTOP as isize)
            );
            assert_eq!(
                nchit((hr.left + hr.right) / 2, hr.bottom - 2),
                LRESULT(HTBOTTOM as isize)
            );
            assert_eq!(
                nchit((hr.left + hr.right) / 2, (hr.top + hr.bottom) / 2),
                LRESULT(HTCLIENT as isize)
            );
            board.toggle(id).unwrap();
            wait("click-through on host", || {
                nchit(hr.left + 1, hr.top + 1) == LRESULT(HTTRANSPARENT as isize)
            });
            board.toggle(id).unwrap();
            wait("click-through off host", || {
                nchit(hr.left + 1, hr.top + 1) == LRESULT(HTTOPLEFT as isize)
            });

            // 2. Resize host -> source follows 1:1, stays off-screen, thumbnail is 1:1.
            let resized_rect = rect([150, 130, 790, 550]); // 640 x 420
            if minimize_during_resize {
                use windows::Win32::UI::Shell::SetWindowSubclass;
                assert!(
                    unsafe { SetWindowSubclass(src, Some(minimize_on_resize), 1, 0) }.as_bool()
                );
            }
            unsafe {
                SetWindowPos(
                    host,
                    None,
                    resized_rect.left,
                    resized_rect.top,
                    640,
                    420,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
                .unwrap();
            }
            if minimize_during_resize {
                wait(
                    "source minimized during resize and host hidden",
                    || unsafe { IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool() },
                );
                assert_eq!(tracking.latest().screen, edges(resized_rect));
                board.prune().unwrap();
                assert_eq!(
                    board.pins()[0].placement.unwrap().screen,
                    edges(resized_rect)
                );
                unsafe {
                    let _ = ShowWindow(src, SW_RESTORE);
                }
                wait("host visible after interrupted resize", || unsafe {
                    !IsIconic(src).as_bool() && IsWindowVisible(host).as_bool()
                });
                protected(host).unwrap();
                assert_eq!(bounds(host).unwrap(), resized_rect);
                assert_eq!(rect_size(bounds(src).unwrap()), (640, 420));
                assert_eq!(tracking.thumbnail_rect(), [0, 0, 640, 420]);
                board.set_off_record(id, false).unwrap();
                assert_eq!(bounds(src).unwrap(), resized_rect);
                board.unpin_all().unwrap();
                return;
            }
            wait("source follows host resize 1:1", || {
                bounds(src).ok().map(rect_size) == Some((640, 420))
                    && tracking.thumbnail_rect() == [0, 0, 640, 420]
            });
            assert!(outside(bounds(src).unwrap(), desktop()));
            assert_eq!(bounds(host).unwrap(), resized_rect);

            // 3. Maximize host -> source follows 1:1, thumbnail 1:1, edges hit-test as caption.
            unsafe {
                let _ = ShowWindow(host, SW_MAXIMIZE);
            }
            wait("host maximized", || unsafe { IsZoomed(host).as_bool() });
            let max_rect = bounds(host).unwrap();
            let (max_w, max_h) = rect_size(max_rect);
            assert!(
                max_w > 640 && max_h > 420,
                "expected larger maximized rect, got {max_rect:?}"
            );
            wait("source follows maximized host 1:1", || {
                bounds(src).ok().map(rect_size) == Some((max_w, max_h))
                    && tracking.thumbnail_rect() == [0, 0, max_w, max_h]
            });
            assert!(outside(bounds(src).unwrap(), desktop()));
            assert_eq!(
                nchit(max_rect.left + 1, max_rect.top + 1),
                LRESULT(HTCLIENT as isize)
            );
            assert_eq!(
                nchit(
                    (max_rect.left + max_rect.right) / 2,
                    (max_rect.top + max_rect.bottom) / 2
                ),
                LRESULT(HTCLIENT as isize)
            );

            // 4. Restore host from maximize -> returns to 640x420 and source follows 1:1.
            unsafe {
                let _ = ShowWindow(host, SW_RESTORE);
            }
            wait("host unmaximized and source back to 640x420", || {
                !unsafe { IsZoomed(host).as_bool() }
                    && bounds(host).ok() == Some(resized_rect)
                    && bounds(src).ok().map(rect_size) == Some((640, 420))
                    && tracking.thumbnail_rect() == [0, 0, 640, 420]
            });
            assert!(outside(bounds(src).unwrap(), desktop()));

            // 5. Minimize source -> host hidden, Off-record stays active through prune.
            unsafe {
                let _ = ShowWindow(src, SW_MINIMIZE);
            }
            wait("host hides when source minimized", || unsafe {
                IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool()
            });
            assert!(board.pins()[0].off_record());
            assert!(board.prune().is_ok());
            assert!(board.pins()[0].off_record());

            // 6. Restore source -> host reappears at exact same rect, still excluded, source still parked.
            unsafe {
                let _ = ShowWindow(src, SW_RESTORE);
            }
            wait("host reappears when source restored", || unsafe {
                !IsIconic(src).as_bool() && IsWindowVisible(host).as_bool()
            });
            protected(host).unwrap();
            assert!(outside(bounds(src).unwrap(), desktop()));
            assert_eq!(bounds(host).unwrap(), resized_rect);
            assert_eq!(bounds(src).ok().map(rect_size), Some((640, 420)));
            assert_eq!(tracking.thumbnail_rect(), [0, 0, 640, 420]);

            // 7. Minimize mirror via SC_MINIMIZE -> host hidden AND source minimized; restore source -> host returns.
            unsafe {
                let _ = SendMessageW(
                    host,
                    WM_SYSCOMMAND,
                    Some(WPARAM(SC_MINIMIZE as usize)),
                    None,
                );
            }
            wait(
                "mirror SC_MINIMIZE hides host and minimizes source",
                || unsafe { IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool() },
            );
            assert!(board.pins()[0].off_record());
            unsafe {
                let _ = ShowWindow(src, SW_RESTORE);
            }
            wait(
                "host reappears after mirror-initiated minimize",
                || unsafe { !IsIconic(src).as_bool() && IsWindowVisible(host).as_bool() },
            );
            protected(host).unwrap();
            assert_eq!(bounds(host).unwrap(), resized_rect);

            // 8. Minimize mirror directly via ShowWindow(SW_MINIMIZE) -> also hides host and minimizes source.
            unsafe {
                let _ = ShowWindow(host, SW_MINIMIZE);
            }
            wait(
                "mirror SW_MINIMIZE hides host and minimizes source",
                || unsafe { IsIconic(src).as_bool() && !IsWindowVisible(host).as_bool() },
            );
            unsafe {
                let _ = ShowWindow(src, SW_RESTORE);
            }
            wait("host reappears after direct SW_MINIMIZE", || unsafe {
                !IsIconic(src).as_bool()
                    && !IsIconic(host).as_bool()
                    && IsWindowVisible(host).as_bool()
            });
            protected(host).unwrap();
            assert_eq!(bounds(host).unwrap(), resized_rect);

            // 9. Turn Off-record OFF -> source restored to the host's exact current rect.
            board.set_off_record(id, false).unwrap();
            assert!(!board.pins()[0].off_record());
            assert_eq!(bounds(src).unwrap(), resized_rect);

            board.unpin_all().unwrap();
        })
        .unwrap()
        .join();

    unsafe {
        let _ = CloseDesktop(hdesk);
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn hidden_desktop_peek_real_window_and_off_record_mirror() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateDesktopW(
            lpsz_desktop: *const u16,
            lpsz_device: *const u16,
            p_devmode: *const c_void,
            dw_flags: u32,
            dw_desired_access: u32,
            lpsa: *const c_void,
        ) -> *mut c_void;
        fn CloseDesktop(h_desktop: *mut c_void) -> i32;
    }

    struct MultiFixtures(Vec<Fixture>);
    impl Windows for MultiFixtures {
        fn matches(&self, s: &Original) -> bool {
            let h = handle(s.hwnd);
            self.0.iter().any(|f| f.0 == h) && unsafe { IsWindow(Some(h)) }.as_bool()
        }
        fn snapshot(&self, id: Hwnd) -> Result<Original> {
            let h = handle(id);
            assert!(self.0.iter().any(|f| f.0 == h));
            let original_ex_style = unsafe { GetWindowLongW(h, GWL_EXSTYLE) } as u32;
            Ok(Original {
                original_ex_style,
                was_topmost: original_ex_style & WS_EX_TOPMOST.0 != 0,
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

    const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;
    let name = format!(
        "PinGleamPeekUnit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let hdesk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            HIDDEN_DESKTOP_ACCESS,
            std::ptr::null(),
        )
    };
    assert!(!hdesk.is_null(), "CreateDesktopW failed: {:?}", unsafe {
        GetLastError()
    });
    let raw_desk = hdesk as usize;

    let result = thread::Builder::new()
        .name("peek-hidden-desktop".into())
        .spawn(move || {
            let ok = unsafe { SetThreadDesktop(raw_desk as *mut c_void) };
            assert!(ok != 0, "SetThreadDesktop failed: {:?}", unsafe {
                GetLastError()
            });
            let _dpi = Physical::enter().unwrap();

            fn style_of(h: HWND) -> u32 {
                unsafe { GetWindowLongW(h, GWL_EXSTYLE) as u32 }
            }
            fn alpha_of(h: HWND) -> Option<u8> {
                let mut value = 0;
                unsafe {
                    GetLayeredWindowAttributes(h, None, Some(&mut value), None)
                        .ok()
                        .map(|_| value)
                }
            }
            fn wait(label: &str, mut cond: impl FnMut() -> bool) {
                let start = Instant::now();
                while !cond() {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "timed out waiting for {label}"
                    );
                    unsafe {
                        let mut msg = MSG::default();
                        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                            DispatchMessageW(&msg);
                        }
                    }
                    thread::sleep(Duration::from_millis(15));
                }
            }

            let make = |x, title| unsafe {
                Fixture(
                    CreateWindowExW(
                        WS_EX_APPWINDOW,
                        w!("STATIC"),
                        title,
                        WS_OVERLAPPEDWINDOW | WS_VISIBLE | WINDOW_STYLE(0x100),
                        x,
                        100,
                        360,
                        240,
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
                )
            };
            let f1 = make(80, w!("PinGleam peek real fixture"));
            let f2 = make(480, w!("PinGleam peek mirror fixture"));
            let h1 = f1.0;
            let h2 = f2.0;
            let orig1 = style_of(h1);
            let orig2 = style_of(h2);
            let id1 = h1.0 as usize;
            let id2 = h2.0 as usize;

            let dir = std::env::temp_dir().join(format!(
                "pingleam-peek-unit-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let store = Store(dir.clone());

            let mut board = Board::new(
                MultiFixtures(vec![f1, f2]),
                store,
                Settings::default(),
                Vec::<Original>::new(),
            );
            board.pin(id1).unwrap();
            board.pin(id2).unwrap();
            board.opacity(id2, 65).unwrap();
            board.set_off_record(id2, true).unwrap();

            let mirror = board.pins()[1].mirror.as_ref().unwrap();
            let host = handle(mirror.hwnd);
            let tracking = mirror.tracking.clone();
            protected(host).unwrap();
            wait("mirror initial opacity 166", || {
                tracking.thumbnail_opacity() == 166 && style_of(host) & WS_EX_TRANSPARENT.0 == 0
            });

            // Start peek -> real window drops to alpha 26 + click-through, mirror drops to 26 + click-through + stays excluded.
            assert!(board.start_peek().unwrap());
            assert_eq!(alpha_of(h1), Some(26));
            assert_ne!(style_of(h1) & WS_EX_TRANSPARENT.0, 0);
            assert_ne!(style_of(h1) & WS_EX_TOPMOST.0, 0);
            wait("mirror host peeked", || {
                tracking.thumbnail_opacity() == 26 && style_of(host) & WS_EX_TRANSPARENT.0 != 0
            });
            protected(host).unwrap();
            let hr = bounds(host).unwrap();
            let center = LPARAM(
                ((((hr.top + hr.bottom) / 2) as u16 as usize) << 16
                    | (((hr.left + hr.right) / 2) as u16 as usize)) as isize,
            );
            assert_eq!(
                unsafe { SendMessageW(host, WM_NCHITTEST, None, Some(center)) },
                LRESULT(HTTRANSPARENT as isize)
            );

            // End peek -> both return to exact previous opacity & click-through, mirror stays excluded.
            assert!(board.end_peek().unwrap());
            assert_eq!(alpha_of(h1), Some(204));
            assert_eq!(style_of(h1) & WS_EX_TRANSPARENT.0, 0);
            wait("mirror host restored after peek", || {
                tracking.thumbnail_opacity() == 166 && style_of(host) & WS_EX_TRANSPARENT.0 == 0
            });
            protected(host).unwrap();

            // Simulate crash mid-peek: leave h1 at 10% + click-through and h2 parked, then recover from disk journal.
            assert!(board.start_peek().unwrap());
            assert_eq!(alpha_of(h1), Some(26));
            let fixtures = board.windows;
            let saved = Store(dir.clone()).load().unwrap();
            let mut recovered =
                Board::new(fixtures, Store(dir.clone()), Settings::default(), saved);
            recovered.unpin_all().unwrap();
            assert_eq!(style_of(h1), orig1);
            assert_eq!(style_of(h2), orig2);
            assert!(Store(dir.clone()).load().unwrap().is_empty());
            let _ = std::fs::remove_dir_all(&dir);
        })
        .unwrap()
        .join();

    unsafe {
        let _ = CloseDesktop(hdesk);
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn hidden_desktop_off_record_mirror_click_type_and_scroll_keeps_source_parked() {
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};

    const BTN_ID: usize = 401;
    const EDIT_ID: usize = 402;
    const EM_GETSEL: u32 = 0x00B0;
    const EM_GETFIRSTVISIBLELINE: u32 = 0x00CE;
    const MK_LBUTTON_FLAG: usize = 0x0001;

    static BUTTON_CLICKS: AtomicUsize = AtomicUsize::new(0);
    static TRACKING_PARKED: AtomicBool = AtomicBool::new(false);
    static SOURCE_ENTERED_DESKTOP: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn notepad_fixture_proc(
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> LRESULT {
        if msg == WM_COMMAND && (w.0 & 0xFFFF) == BTN_ID {
            BUTTON_CLICKS.fetch_add(1, Ordering::SeqCst);
        }
        unsafe { DefWindowProcW(hwnd, msg, w, l) }
    }

    unsafe extern "system" fn parked_guard_subclass(
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        let res = unsafe { DefSubclassProc(hwnd, msg, w, l) };
        if msg == WM_WINDOWPOSCHANGED
            && TRACKING_PARKED.load(Ordering::SeqCst)
            && !unsafe { IsIconic(hwnd) }.as_bool()
            && let Ok(r) = bounds(hwnd)
            && !outside(r, desktop())
        {
            SOURCE_ENTERED_DESKTOP.store(true, Ordering::SeqCst);
        }
        res
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateDesktopW(
            lpsz_desktop: *const u16,
            lpsz_device: *const u16,
            p_devmode: *const c_void,
            dw_flags: u32,
            dw_desired_access: u32,
            lpsa: *const c_void,
        ) -> *mut c_void;
        fn CloseDesktop(h_desktop: *mut c_void) -> i32;
    }

    const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;
    let name = format!(
        "PinGleamInputUnit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let hdesk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            HIDDEN_DESKTOP_ACCESS,
            std::ptr::null(),
        )
    };
    assert!(!hdesk.is_null(), "CreateDesktopW failed: {:?}", unsafe {
        GetLastError()
    });
    let raw_desk = hdesk as usize;

    BUTTON_CLICKS.store(0, Ordering::SeqCst);
    TRACKING_PARKED.store(false, Ordering::SeqCst);
    SOURCE_ENTERED_DESKTOP.store(false, Ordering::SeqCst);

    let result = thread::Builder::new()
        .name("mirror-input-hidden-desktop".into())
        .spawn(move || {
            let ok = unsafe { SetThreadDesktop(raw_desk as *mut c_void) };
            assert!(ok != 0, "SetThreadDesktop failed: {:?}", unsafe {
                GetLastError()
            });
            let _dpi = Physical::enter().unwrap();

            fn pump() {
                unsafe {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                thread::sleep(Duration::from_millis(12));
            }
            fn wait(label: &str, mut cond: impl FnMut() -> bool) {
                let start = Instant::now();
                while !cond() {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "timed out waiting for {label}"
                    );
                    pump();
                }
            }
            fn edit_text(edit: HWND) -> String {
                unsafe {
                    let len = GetWindowTextLengthW(edit).max(0) as usize;
                    let mut buf = vec![0u16; len + 1];
                    let n = GetWindowTextW(edit, &mut buf).max(0) as usize;
                    String::from_utf16_lossy(&buf[..n])
                }
            }

            let cls = w!("PinGleamInputFixtureWin");
            unsafe {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(notepad_fixture_proc),
                    lpszClassName: cls,
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                    panic!("RegisterClassExW failed");
                }
            }

            let source = Fixture(unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW,
                    cls,
                    w!("PinGleam Off-record Notepad Fixture"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    120,
                    110,
                    540,
                    380,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            });
            let src = source.0;
            let btn = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("BUTTON"),
                    w!("Action"),
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_PUSHBUTTON as u32),
                    12,
                    10,
                    110,
                    30,
                    Some(src),
                    Some(HMENU(BTN_ID as *mut _)),
                    None,
                    None,
                )
                .unwrap()
            };
            let initial_lines = (1..=30)
                .map(|i| format!("Line {i:02}: sample presenter notes for off-record mirror\r\n"))
                .collect::<String>();
            let initial_wide: Vec<u16> = initial_lines.encode_utf16().chain(Some(0)).collect();
            let edit = unsafe {
                CreateWindowExW(
                    WS_EX_CLIENTEDGE,
                    w!("EDIT"),
                    PCWSTR(initial_wide.as_ptr()),
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_VSCROLL
                        | WINDOW_STYLE(ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32),
                    12,
                    50,
                    490,
                    260,
                    Some(src),
                    Some(HMENU(EDIT_ID as *mut _)),
                    None,
                    None,
                )
                .unwrap()
            };
            pump();

            let orig_style = unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32;
            let orig_rect = bounds(src).unwrap();
            let id = src.0 as usize;

            let mut board = Board::new(
                source,
                Memory::default(),
                Settings::default(),
                Vec::<Original>::new(),
            );
            board.pin(id).unwrap();
            board.set_off_record(id, true).unwrap();
            assert!(board.pins()[0].off_record());

            let mirror = board.pins()[0].mirror.as_ref().unwrap();
            let host = handle(mirror.hwnd);
            protected(host).unwrap();
            assert_eq!(
                unsafe { GetWindowLongW(host, GWL_EXSTYLE) } as u32 & WS_EX_NOACTIVATE.0,
                0,
                "mirror host must be activatable so WM_MOUSEACTIVATE can hand focus to the parked source"
            );
            assert_ne!(
                unsafe { GetWindowLongW(host, GWL_EXSTYLE) } as u32 & WS_EX_TOOLWINDOW.0,
                0,
                "mirror host must stay out of Alt-Tab and the taskbar"
            );
            assert!(outside(bounds(src).unwrap(), desktop()));

            // Install the parked-bounds invariant monitor on the source window.
            assert!(unsafe { SetWindowSubclass(src, Some(parked_guard_subclass), 7, 0) }.as_bool());
            TRACKING_PARKED.store(true, Ordering::SeqCst);

            let hr = bounds(host).unwrap();
            let src_vis = source_visual_bounds(src).unwrap();
            let to_host_client = |src_screen: POINT| -> POINT {
                let x = (src_screen.x - src_vis.left) * (hr.right - hr.left)
                    / (src_vis.right - src_vis.left);
                let y = (src_screen.y - src_vis.top) * (hr.bottom - hr.top)
                    / (src_vis.bottom - src_vis.top);
                POINT { x, y }
            };

            // 1. Hit-test title bar (HTCAPTION) vs client interior (HTCLIENT).
            let cap_screen = POINT {
                x: (hr.left + hr.right) / 2,
                y: hr.top + resize_border(unsafe { GetDpiForWindow(host) }) + 4,
            };
            let cli_screen = POINT {
                x: (hr.left + hr.right) / 2,
                y: (hr.top + hr.bottom) / 2,
            };
            assert_eq!(
                unsafe { SendMessageW(host, WM_NCHITTEST, None, pack_point(cap_screen)) },
                LRESULT(HTCAPTION as isize)
            );
            assert_eq!(
                unsafe { SendMessageW(host, WM_NCHITTEST, None, pack_point(cli_screen)) },
                LRESULT(HTCLIENT as isize)
            );

            // 2. Click the BUTTON through the mirror host.
            let btn_rect = bounds(btn).unwrap();
            let btn_center_host = to_host_client(POINT {
                x: (btn_rect.left + btn_rect.right) / 2,
                y: (btn_rect.top + btn_rect.bottom) / 2,
            });
            let btn_lp = pack_point(btn_center_host).unwrap();
            unsafe {
                PostMessageW(Some(host), WM_LBUTTONDOWN, WPARAM(MK_LBUTTON_FLAG), btn_lp).unwrap();
                PostMessageW(Some(host), WM_LBUTTONUP, WPARAM(0), btn_lp).unwrap();
            }
            wait("button click delivered through mirror", || {
                BUTTON_CLICKS.load(Ordering::SeqCst) == 1
            });

            // 3. Click two positions inside EDIT through the mirror and verify caret moves.
            let er = bounds(edit).unwrap();
            let e1_host = to_host_client(POINT {
                x: er.left + 20,
                y: er.top + 8,
            });
            let e2_host = to_host_client(POINT {
                x: er.left + 140,
                y: er.top + 28,
            });
            let e1_lp = pack_point(e1_host).unwrap();
            let e2_lp = pack_point(e2_host).unwrap();
            unsafe {
                PostMessageW(Some(host), WM_LBUTTONDOWN, WPARAM(MK_LBUTTON_FLAG), e1_lp).unwrap();
                PostMessageW(Some(host), WM_LBUTTONUP, WPARAM(0), e1_lp).unwrap();
            }
            let mut sel1 = 0isize;
            wait("first EDIT caret click through mirror", || {
                sel1 = unsafe { SendMessageW(edit, EM_GETSEL, None, None).0 };
                sel1 != 0
            });
            unsafe {
                PostMessageW(Some(host), WM_LBUTTONDOWN, WPARAM(MK_LBUTTON_FLAG), e2_lp).unwrap();
                PostMessageW(Some(host), WM_LBUTTONUP, WPARAM(0), e2_lp).unwrap();
            }
            let mut sel2 = sel1;
            wait("second EDIT caret click moved selection", || {
                sel2 = unsafe { SendMessageW(edit, EM_GETSEL, None, None).0 };
                sel2 != sel1
            });

            // 4. Drag-select across EDIT through the mirror.
            let drag_start = to_host_client(POINT {
                x: er.left + 12,
                y: er.top + 8,
            });
            let drag_end = to_host_client(POINT {
                x: er.left + 120,
                y: er.top + 8,
            });
            unsafe {
                PostMessageW(
                    Some(host),
                    WM_LBUTTONDOWN,
                    WPARAM(MK_LBUTTON_FLAG),
                    pack_point(drag_start).unwrap(),
                )
                .unwrap();
                PostMessageW(
                    Some(host),
                    WM_MOUSEMOVE,
                    WPARAM(MK_LBUTTON_FLAG),
                    pack_point(drag_end).unwrap(),
                )
                .unwrap();
                PostMessageW(
                    Some(host),
                    WM_LBUTTONUP,
                    WPARAM(0),
                    pack_point(drag_end).unwrap(),
                )
                .unwrap();
            }
            wait("drag selection produced non-empty range", || {
                let sel = unsafe { SendMessageW(edit, EM_GETSEL, None, None).0 };
                (sel & 0xFFFF) != ((sel >> 16) & 0xFFFF)
            });

            // 5. Type into the parked EDIT window through the mirror host.
            // Click at the start of line 1 to place caret cleanly, then type.
            unsafe {
                PostMessageW(Some(host), WM_LBUTTONDOWN, WPARAM(MK_LBUTTON_FLAG), e1_lp).unwrap();
                PostMessageW(Some(host), WM_LBUTTONUP, WPARAM(0), e1_lp).unwrap();
            }
            pump();
            let marker = "OFFRECORD_TYPED";
            for ch in marker.chars() {
                unsafe {
                    PostMessageW(Some(host), WM_CHAR, WPARAM(ch as usize), LPARAM(1)).unwrap();
                }
            }
            wait("typed text arrived in parked EDIT fixture", || {
                edit_text(edit).contains(marker)
            });

            // 6. Scroll vertically through the mirror host via WM_MOUSEWHEEL.
            let first_before = unsafe { SendMessageW(edit, EM_GETFIRSTVISIBLELINE, None, None).0 };
            let edit_center_host_screen = POINT {
                x: hr.left + e2_host.x,
                y: hr.top + e2_host.y,
            };
            unsafe {
                PostMessageW(
                    Some(host),
                    WM_MOUSEWHEEL,
                    WPARAM((-360i16 as u16 as usize) << 16),
                    pack_point(edit_center_host_screen).unwrap(),
                )
                .unwrap();
            }
            wait("EDIT scrolled via mirror WM_MOUSEWHEEL", || {
                let first = unsafe { SendMessageW(edit, EM_GETFIRSTVISIBLELINE, None, None).0 };
                first > first_before
            });

            // 7. Verify source NEVER entered the captured desktop rect at any point!
            assert!(outside(bounds(src).unwrap(), desktop()));
            assert!(
                !SOURCE_ENTERED_DESKTOP.load(Ordering::SeqCst),
                "parked source must never enter the captured desktop rect during input"
            );
            protected(host).unwrap();

            // 8. Turn Off-record OFF and unpin -> exact restore.
            TRACKING_PARKED.store(false, Ordering::SeqCst);
            unsafe {
                let _ = RemoveWindowSubclass(src, Some(parked_guard_subclass), 7);
            }
            board.set_off_record(id, false).unwrap();
            assert_eq!(bounds(src).unwrap(), orig_rect);
            board.unpin_all().unwrap();
            assert_eq!(
                unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32,
                orig_style
            );
        })
        .unwrap()
        .join();

    unsafe {
        let _ = CloseDesktop(hdesk);
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn hidden_source_detection_and_hidden_restore_placement_rules() {
    // Hidden-to-tray means neither visible nor minimized.
    assert!(is_source_hidden(false, false));
    // Minimized windows stay pinned even though their iconic state is not shown on screen.
    assert!(!is_source_hidden(false, true));
    assert!(!is_source_hidden(true, true));
    assert!(!is_source_hidden(true, false));

    // No saved maximize/visibility state can produce a showing placement command.
    for maximized in [false, true] {
        let mut placement = moved(1).placement.unwrap();
        placement.maximized = maximized;
        assert_eq!(hidden_placement(&placement).showCmd, SW_HIDE.0 as u32);
    }

    // Button-down pre-move mask strips the newly pressed button bit.
    assert_eq!(button_flag_for_down(WM_LBUTTONDOWN, WPARAM(0x0001)), 0x0001);
    assert_eq!(button_flag_for_down(WM_RBUTTONDOWN, WPARAM(0x0002)), 0x0002);
    assert_eq!(button_flag_for_down(WM_MBUTTONDOWN, WPARAM(0x0010)), 0x0010);
    assert_eq!(
        button_flag_for_down(WM_XBUTTONDOWN, WPARAM(1 << 16)),
        0x0020
    );
    assert_eq!(
        button_flag_for_down(WM_XBUTTONDOWN, WPARAM(2 << 16)),
        0x0040
    );
    assert_eq!(button_flag_for_down(WM_MOUSEMOVE, WPARAM(0x0001)), 0);
}

#[test]
fn prune_restores_hidden_to_tray_pin_and_clears_journal() {
    let dir = std::env::temp_dir().join(format!("pingleam-hidden-tray-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();

    let mut board = Board::new(
        Fake::default(),
        Store(dir.clone()),
        Settings::default(),
        vec![moved(1)],
    );
    // Simulate a live (non-recovered) Off-record pin whose source hid to tray.
    board.pins[0].recovered = false;
    board.pins[0].mirror = Some(fake_mirror());
    board.persist().unwrap();
    assert_eq!(board.journal.load().unwrap().len(), 1);

    board.windows.hidden.set(true);
    board.windows.refuse.set(true);
    assert!(board.prune().unwrap());
    assert!(board.pins().is_empty());
    assert_eq!(board.windows.attempts.get(), 1);
    assert_eq!(board.windows.styles.get(), 1);
    assert!(board.journal.load().unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hidden_unpin_finishes_after_best_effort_restore() {
    for placement in [false, true] {
        for active_mirror in [false, true] {
            if active_mirror && !placement {
                continue;
            }
            for action in ["unpin", "all", "prune", "recovery"] {
                for refuse_styles in [false, true] {
                    let mut board = Board::new(
                        Fake::default(),
                        Memory::default(),
                        Settings::default(),
                        vec![if placement { moved(1) } else { entry(1).into() }],
                    );
                    board.pins[0].recovered = action == "recovery";
                    if active_mirror {
                        board.pins[0].mirror = Some(fake_mirror());
                    }
                    board.windows.hidden.set(true);
                    board.windows.refuse.set(true);
                    board.windows.refuse_styles.set(refuse_styles);
                    match action {
                        "unpin" => board.unpin(1).unwrap(),
                        "prune" => assert!(board.prune().unwrap()),
                        _ => board.unpin_all().unwrap(), // Also used by quit and crash recovery.
                    }
                    assert!(board.pins().is_empty());
                    assert_eq!(board.windows.attempts.get(), u32::from(placement));
                    assert_eq!(board.windows.styles.get(), 1);
                    assert!(board.windows.hidden.get());
                }
            }
        }
    }
}

#[test]
fn source_destroyed_during_restore_does_not_strand_unpin() {
    let mut board = Board::new(
        Fake::default(),
        Memory::default(),
        Settings::default(),
        vec![moved(1)],
    );
    board.windows.vanish_on_move.set(true);
    board.windows.refuse.set(true);
    board.unpin_all().unwrap();
    assert!(board.pins().is_empty());
}

#[test]
fn hidden_desktop_off_record_close_to_tray_closes_mirror_and_restores_exact_state() {
    static EXTERNAL_RESHOW: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    unsafe extern "system" fn tray_fixture_proc(
        hwnd: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
    ) -> LRESULT {
        if msg == WM_SHOWWINDOW
            && w.0 != 0
            && unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } == 1
        {
            EXTERNAL_RESHOW.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        if msg == WM_WINDOWPOSCHANGED && unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } == 2 {
            let result = unsafe { DefWindowProcW(hwnd, msg, w, l) };
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 1);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return result;
        }
        if msg == WM_CLOSE {
            // Simulate ChatGPT / Claude closing to the system tray (SW_HIDE instead of DestroyWindow).
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return LRESULT(0);
        }
        if msg == WM_WINDOWPOSCHANGING
            && unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } == 1
            && !unsafe { IsWindowVisible(hwnd) }.as_bool()
        {
            // A tray app can reject geometry changes while its window is dismissed.
            let pos = unsafe { &mut *(l.0 as *mut WINDOWPOS) };
            pos.flags |= SWP_NOMOVE | SWP_NOSIZE;
        }
        unsafe { DefWindowProcW(hwnd, msg, w, l) }
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateDesktopW(
            lpsz_desktop: *const u16,
            lpsz_device: *const u16,
            p_devmode: *const c_void,
            dw_flags: u32,
            dw_desired_access: u32,
            lpsa: *const c_void,
        ) -> *mut c_void;
        fn CloseDesktop(h_desktop: *mut c_void) -> i32;
    }

    const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;
    let name = format!(
        "PinGleamTrayCloseUnit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let hdesk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            HIDDEN_DESKTOP_ACCESS,
            std::ptr::null(),
        )
    };
    assert!(!hdesk.is_null());
    let raw_desk = hdesk as usize;

    let result = thread::Builder::new()
        .name("mirror-tray-close-hidden-desktop".into())
        .spawn(move || {
            assert_ne!(unsafe { SetThreadDesktop(raw_desk as *mut c_void) }, 0);
            let _dpi = Physical::enter().unwrap();

            fn pump() {
                unsafe {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                thread::sleep(Duration::from_millis(12));
            }
            fn wait(label: &str, mut cond: impl FnMut() -> bool) {
                let start = Instant::now();
                while !cond() {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "timed out waiting for {label}"
                    );
                    pump();
                }
            }

            let cls = w!("PinGleamTrayCloseFixtureWin");
            unsafe {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(tray_fixture_proc),
                    lpszClassName: cls,
                    ..Default::default()
                };
                if RegisterClassExW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                    panic!("RegisterClassExW failed");
                }
            }

            let source = Fixture(unsafe {
                CreateWindowExW(
                    WS_EX_APPWINDOW | WS_EX_WINDOWEDGE,
                    cls,
                    w!("PinGleam Tray-Close Fixture"),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    140,
                    120,
                    520,
                    360,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap()
            });
            let src = source.0;
            pump();

            let orig_style = unsafe { GetWindowLongW(src, GWL_STYLE) } as u32;
            let orig_ex_style = unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32;
            let orig_rect = bounds(src).unwrap();
            let id = src.0 as usize;

            let mut board = Board::new(
                source,
                Memory::default(),
                Settings::default(),
                Vec::<Original>::new(),
            );
            board.pin(id).unwrap();
            board.set_off_record(id, true).unwrap();
            let host = handle(board.pins()[0].mirror.as_ref().unwrap().hwnd);
            protected(host).unwrap();
            assert!(outside(bounds(src).unwrap(), desktop()));

            // Trigger app close -> app hides itself to tray via SW_HIDE.
            unsafe {
                PostMessageW(
                    Some(src),
                    WM_SYSCOMMAND,
                    WPARAM(SC_CLOSE as usize),
                    LPARAM(0),
                )
                .unwrap();
            }
            wait("source hidden to tray", || unsafe {
                IsWindow(Some(src)).as_bool() && !IsWindowVisible(src).as_bool()
            });
            // Bug 2 fix: mirror host must exit immediately when source hides.
            wait(
                "mirror host destroyed after source hid to tray",
                || unsafe { !IsWindow(Some(host)).as_bool() },
            );

            // Prune must cleanly restore bounds + style WITHOUT forcibly re-showing the hidden window (Bug 3 fix).
            assert!(board.prune().unwrap());
            assert!(board.pins().is_empty());
            assert!(
                !unsafe { IsWindowVisible(src).as_bool() },
                "restore must NOT forcibly re-show a hidden-to-tray window"
            );
            assert_eq!(bounds(src).unwrap(), orig_rect);
            assert_eq!(
                unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32,
                orig_ex_style
            );
            assert_eq!(
                unsafe { GetWindowLongW(src, GWL_STYLE) } as u32,
                orig_style & !WS_VISIBLE.0
            );

            // Simulate user reopening the app from the tray: window appears at orig_rect with working caption buttons.
            unsafe {
                let _ = ShowWindow(src, SW_SHOW);
            }
            pump();
            assert!(unsafe { IsWindowVisible(src).as_bool() });
            assert_eq!(bounds(src).unwrap(), orig_rect);
            assert_eq!(
                unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32,
                orig_ex_style
            );
            assert_eq!(unsafe { GetWindowLongW(src, GWL_STYLE) } as u32, orig_style);

            unsafe {
                let _ = SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_MAXIMIZE as usize)), None);
            }
            wait("reopened window maximizes", || unsafe {
                IsZoomed(src).as_bool()
            });
            unsafe {
                let _ = SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_RESTORE as usize)), None);
            }
            wait("reopened window restores", || unsafe {
                !IsZoomed(src).as_bool()
            });
            unsafe {
                let _ = SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_MINIMIZE as usize)), None);
            }
            wait("reopened window minimizes", || unsafe {
                IsIconic(src).as_bool()
            });

            // Regression: hidden windows that reject saved bounds still unpin, with or
            // without an active mirror. Exercise the shared quit/Unpin all and prune paths.
            for layered in [false, true] {
                for off_record in [false, true] {
                    for action in ["unpin", "all", "prune", "off", "recovery"] {
                        EXTERNAL_RESHOW.store(false, std::sync::atomic::Ordering::SeqCst);
                        unsafe {
                            SetWindowLongPtrW(src, GWLP_USERDATA, 0);
                            let _ = ShowWindow(src, SW_RESTORE);
                            SetWindowPos(
                                src,
                                None,
                                140,
                                120,
                                520,
                                360,
                                SWP_NOZORDER | SWP_NOACTIVATE,
                            )
                            .unwrap();
                            SetWindowLongW(
                                src,
                                GWL_EXSTYLE,
                                (orig_ex_style | if layered { WS_EX_LAYERED.0 } else { 0 }) as i32,
                            );
                            if layered {
                                SetLayeredWindowAttributes(src, COLORREF(0), 255, LWA_ALPHA)
                                    .unwrap();
                            }
                        }
                        let expected_ex = unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32;
                        board.pin(id).unwrap();
                        if off_record {
                            board.set_off_record(id, true).unwrap();
                        }
                        unsafe {
                            SendMessageW(src, WM_CLOSE, None, None);
                            // Change the hidden window's geometry, then refuse all restoration.
                            SetWindowPos(
                                src,
                                None,
                                37,
                                41,
                                333,
                                222,
                                SWP_NOZORDER | SWP_NOACTIVATE,
                            )
                            .unwrap();
                            SetWindowLongPtrW(src, GWLP_USERDATA, 1);
                        }
                        if off_record {
                            let saved = &board.pins()[0].saved;
                            let placement = board.pins()[0].current_placement().unwrap();
                            let err = restore(saved, &placement).unwrap_err();
                            assert!(err.contains("Retry Unpin"), "{err}");
                        }
                        match action {
                            "unpin" => board.unpin(id).unwrap(),
                            "all" => board.unpin_all().unwrap(),
                            "off" => {
                                board.set_off_record(id, false).unwrap();
                                if !board.pins().is_empty() {
                                    board.unpin(id).unwrap();
                                }
                            }
                            "recovery" => {
                                // Startup recovery retains the saved placement but has no live host.
                                board.pins[0].close_mirror();
                                board.pins[0].recovered = true;
                                board.unpin_all().unwrap();
                            }
                            _ => assert!(board.prune().unwrap()),
                        }
                        assert!(board.pins().is_empty());
                        assert!(!unsafe { IsWindowVisible(src) }.as_bool());
                        assert!(
                            !EXTERNAL_RESHOW.load(std::sync::atomic::Ordering::SeqCst),
                            "{action} re-showed a hidden source"
                        );
                        assert_eq!(
                            unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32,
                            expected_ex
                        );
                        if layered {
                            let mut alpha = 0;
                            unsafe {
                                GetLayeredWindowAttributes(src, None, Some(&mut alpha), None)
                                    .unwrap();
                            }
                            assert_eq!(alpha, 255);
                        }
                    }
                }
            }
            // Regression: the app hides while restore geometry is applied. A
            // showing SetWindowPlacement used to make it externally visible again.
            unsafe {
                SetWindowLongPtrW(src, GWLP_USERDATA, 0);
                let _ = ShowWindow(src, SW_SHOWMAXIMIZED);
            }
            board.pin(id).unwrap();
            board.set_off_record(id, true).unwrap();
            EXTERNAL_RESHOW.store(false, std::sync::atomic::Ordering::SeqCst);
            unsafe {
                SetWindowLongPtrW(src, GWLP_USERDATA, 2);
            }
            board.unpin(id).unwrap();
            assert!(board.pins().is_empty());
            assert!(!unsafe { IsWindowVisible(src) }.as_bool());
            assert!(!EXTERNAL_RESHOW.load(std::sync::atomic::Ordering::SeqCst));

            // Delayed resize/parking work must not normalize a hidden maximized source.
            unsafe {
                SetWindowLongPtrW(src, GWLP_USERDATA, 0);
                let _ = ShowWindow(src, SW_SHOWMAXIMIZED);
                SendMessageW(src, WM_CLOSE, None, None);
                SetWindowLongPtrW(src, GWLP_USERDATA, 1);
            }
            EXTERNAL_RESHOW.store(false, std::sync::atomic::Ordering::SeqCst);
            assert!(park_with_size(src, (520, 360)).is_err());
            assert!(resize_parked(src, (520, 360), false).is_err());
            assert!(!unsafe { IsWindowVisible(src) }.as_bool());
            assert!(!EXTERNAL_RESHOW.load(std::sync::atomic::Ordering::SeqCst));
        })
        .unwrap()
        .join();

    unsafe {
        let _ = CloseDesktop(hdesk);
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn hidden_desktop_off_record_restore_preserves_exact_styles_and_caption_buttons() {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateDesktopW(
            lpsz_desktop: *const u16,
            lpsz_device: *const u16,
            p_devmode: *const c_void,
            dw_flags: u32,
            dw_desired_access: u32,
            lpsa: *const c_void,
        ) -> *mut c_void;
        fn CloseDesktop(h_desktop: *mut c_void) -> i32;
    }

    const HIDDEN_DESKTOP_ACCESS: u32 = 0x000F_00CF;
    let name = format!(
        "PinGleamExactRestoreUnit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let hdesk = unsafe {
        CreateDesktopW(
            wide.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            HIDDEN_DESKTOP_ACCESS,
            std::ptr::null(),
        )
    };
    assert!(!hdesk.is_null());
    let raw_desk = hdesk as usize;

    let result = thread::Builder::new()
        .name("mirror-exact-restore-hidden-desktop".into())
        .spawn(move || {
            assert_ne!(unsafe { SetThreadDesktop(raw_desk as *mut c_void) }, 0);
            let _dpi = Physical::enter().unwrap();

            fn pump() {
                unsafe {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                thread::sleep(Duration::from_millis(12));
            }
            fn wait(label: &str, mut cond: impl FnMut() -> bool) {
                let start = Instant::now();
                while !cond() {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "timed out waiting for {label}"
                    );
                    pump();
                }
            }
            fn layered_alpha(h: HWND) -> Option<u8> {
                let mut alpha = 0u8;
                let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
                unsafe {
                    GetLayeredWindowAttributes(h, None, Some(&mut alpha), Some(&mut flags))
                        .ok()
                        .and_then(|()| (flags.0 & LWA_ALPHA.0 != 0).then_some(alpha))
                }
            }

            // Test both a non-layered window (ChatGPT-like) and a pre-layered alpha=255 window (Claude-like).
            for pre_layered in [false, true] {
                let ex = if pre_layered {
                    WS_EX_LAYERED | WS_EX_WINDOWEDGE
                } else {
                    WS_EX_APPWINDOW | WS_EX_WINDOWEDGE
                };
                let source = Fixture(unsafe {
                    CreateWindowExW(
                        ex,
                        w!("STATIC"),
                        w!("PinGleam Exact Restore Fixture"),
                        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                        150,
                        130,
                        500,
                        340,
                        None,
                        None,
                        None,
                        None,
                    )
                    .unwrap()
                });
                let src = source.0;
                if pre_layered {
                    unsafe {
                        SetLayeredWindowAttributes(src, COLORREF(0), 255, LWA_ALPHA).unwrap();
                    }
                }
                pump();

                let orig_style = unsafe { GetWindowLongW(src, GWL_STYLE) } as u32;
                let orig_ex_style = unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32;
                let orig_rect = bounds(src).unwrap();
                let orig_alpha = if pre_layered {
                    layered_alpha(src)
                } else {
                    None
                };
                let id = src.0 as usize;

                let mut board = Board::new(
                    source,
                    Memory::default(),
                    Settings::default(),
                    Vec::<Original>::new(),
                );
                board.pin(id).unwrap();
                board.set_off_record(id, true).unwrap();
                assert!(outside(bounds(src).unwrap(), desktop()));
                board.set_off_record(id, false).unwrap();
                assert!(!board.pins()[0].off_record());
                assert_eq!(bounds(src).unwrap(), orig_rect);

                board.unpin(id).unwrap();
                assert!(board.pins().is_empty());

                // Exact style, position, and layered alpha restoration.
                let after_style = unsafe { GetWindowLongW(src, GWL_STYLE) } as u32;
                let after_ex_style = unsafe { GetWindowLongW(src, GWL_EXSTYLE) } as u32;
                assert_eq!(
                    after_style, orig_style,
                    "GWL_STYLE changed (pre_layered={pre_layered})"
                );
                assert_eq!(
                    after_ex_style, orig_ex_style,
                    "GWL_EXSTYLE changed (pre_layered={pre_layered})"
                );
                assert_eq!(bounds(src).unwrap(), orig_rect);
                if pre_layered {
                    assert_eq!(layered_alpha(src), orig_alpha);
                } else {
                    assert_eq!(after_ex_style & WS_EX_LAYERED.0, 0);
                }
                assert_eq!(after_ex_style & WS_EX_TOPMOST.0, 0);
                assert_eq!(after_ex_style & WS_EX_TRANSPARENT.0, 0);
                assert_eq!(after_ex_style & WS_EX_NOACTIVATE.0, 0);
                assert_eq!(after_ex_style & WS_EX_TOOLWINDOW.0, 0);

                // Verify caption buttons (maximize, restore, minimize) still respond cleanly.
                unsafe {
                    let _ =
                        SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_MAXIMIZE as usize)), None);
                }
                wait("restored window maximizes", || unsafe {
                    IsZoomed(src).as_bool()
                });
                unsafe {
                    let _ =
                        SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_RESTORE as usize)), None);
                }
                wait("restored window restores", || unsafe {
                    !IsZoomed(src).as_bool()
                });
                unsafe {
                    let _ =
                        SendMessageW(src, WM_SYSCOMMAND, Some(WPARAM(SC_MINIMIZE as usize)), None);
                }
                wait("restored window minimizes", || unsafe {
                    IsIconic(src).as_bool()
                });
            }
        })
        .unwrap()
        .join();

    unsafe {
        let _ = CloseDesktop(hdesk);
    }
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}
