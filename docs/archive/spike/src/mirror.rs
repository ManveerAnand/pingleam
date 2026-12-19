use super::*;
use windows::{
    Win32::Graphics::{Dwm::*, Gdi::*},
    core::w,
};

const X: i32 = 64;
const Y: i32 = 64;
const WIDTH: i32 = 540;
const HEIGHT: i32 = 360;
type Frame = Vec<u32>;

struct Popup(HWND);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.0);
        }
    }
}

fn popup(layered: bool, white: bool) -> Result<Popup> {
    unsafe {
        let mut ex = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if layered {
            ex |= WS_EX_LAYERED;
        }
        // STATIC styles SS_WHITERECT and SS_GRAYRECT.
        let window = Popup(CreateWindowExW(
            ex,
            w!("STATIC"),
            w!("Pinner test"),
            WS_POPUP | WINDOW_STYLE(if white { 6 } else { 5 }),
            X,
            Y,
            WIDTH,
            HEIGHT,
            None,
            None,
            None,
            None,
        )?);
        if layered {
            SetLayeredWindowAttributes(window.0, COLORREF(0), 255, LWA_ALPHA)?;
        }
        SetWindowPos(
            window.0,
            Some(HWND_TOPMOST),
            X,
            Y,
            WIDTH,
            HEIGHT,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )?;
        settle(300);
        Ok(window)
    }
}

struct Thumbnail(isize);
impl Drop for Thumbnail {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.0);
        }
    }
}

// Only the fixed test rectangle is read. No screenshots are saved.
fn capture() -> Result<Frame> {
    unsafe {
        DwmFlush()?;
        let screen = GetDC(None);
        if screen.is_invalid() {
            return Err(Error::from_thread());
        }
        let dc = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, WIDTH, HEIGHT);
        let result = (|| {
            if dc.is_invalid() || bmp.is_invalid() {
                return Err(Error::from_thread());
            }
            let old = SelectObject(dc, bmp.into());
            if old.is_invalid() {
                return Err(Error::from_thread());
            }
            let copy = BitBlt(
                dc,
                0,
                0,
                WIDTH,
                HEIGHT,
                Some(screen),
                X,
                Y,
                SRCCOPY | CAPTUREBLT,
            );
            SelectObject(dc, old);
            copy?;
            let mut data = vec![0u32; (WIDTH * HEIGHT) as usize];
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: WIDTH,
                    biHeight: -HEIGHT,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            if GetDIBits(
                dc,
                bmp,
                0,
                HEIGHT as u32,
                Some(data.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            ) != HEIGHT
            {
                return Err(Error::new(E_FAIL, "incomplete desktop capture"));
            }
            Ok(data)
        })();
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(dc);
        ReleaseDC(None, screen);
        result
    }
}

fn delta(a: &[u32], b: &[u32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let changed = a
        .iter()
        .zip(b)
        .filter(|&(&x, &y)| {
            [0, 8, 16]
                .into_iter()
                .any(|shift| ((x >> shift) as u8).abs_diff((y >> shift) as u8) > 16)
        })
        .count();
    changed as f64 * 100. / a.len() as f64
}

#[test]
fn delta_counts_pixels_once_across_rgb_and_ignores_reserved_byte() {
    assert_eq!(
        delta(&[0; 4], &[0xff000000, 0x101010, 0x111111, 0x000011]),
        50.
    );
}

#[test]
fn a_flat_control_has_no_adjacent_contrast() {
    let frame = [0x808080; 8];
    assert_eq!(delta(&frame[1..], &frame[..7]), 0.);
}

fn wheel(source: HWND, target: HWND, delta: i16) -> Result<()> {
    if unsafe { GetAncestor(target, GA_ROOT) } != source {
        return Err(Error::new(
            E_FAIL,
            "wheel target no longer belongs to source",
        ));
    }
    let p = point(source)?;
    let pos = (p.x as u16 as u32) | ((p.y as u16 as u32) << 16);
    unsafe {
        PostMessageW(
            Some(target),
            WM_MOUSEWHEEL,
            WPARAM((delta as u16 as usize) << 16),
            LPARAM(pos as isize),
        )
    }
}

fn scroll(source: HWND, target: HWND) -> Result<()> {
    let idle = capture()?;
    settle(600);
    let before = capture()?;
    wheel(source, target, -360)?;
    settle(850);
    let after = capture();
    // Balance the wheel even when the after-frame failed.
    wheel(source, target, 360)?;
    settle(850);
    let restored = capture()?;
    println!(
        "wheel {:?} posted -360/+360 idle={:.4}% down={:.4}% back-vs-before={:.4}%",
        identity(target),
        delta(&idle, &before),
        delta(&before, &after?),
        delta(&before, &restored)
    );
    Ok(())
}

pub fn measure(source: HWND, layered: bool, child: Option<HWND>) -> Result<()> {
    // Give a remote viewer time to compare off/on/off during the owner's manual check.
    let hold = if env::var_os("PINNER_SHARE_CHECK").is_some() {
        8000
    } else {
        500
    };
    let _background = popup(false, true)?;
    let background = capture()?;
    let host = popup(layered, false)?;
    let empty = capture()?;
    let thumb = Thumbnail(unsafe { DwmRegisterThumbnail(host.0, source)? });
    let props = DWM_THUMBNAIL_PROPERTIES {
        dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_OPACITY,
        fVisible: BOOL(1),
        opacity: 255,
        rcDestination: RECT {
            right: WIDTH,
            bottom: HEIGHT,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        DwmUpdateThumbnailProperties(thumb.0, &props)?;
    }
    settle(hold);
    let control = capture()?;
    // A flat black rectangle can also differ from an empty host.
    println!(
        "control adjacent pixel contrast={:.4}%",
        delta(&control[1..], &control[..control.len() - 1])
    );
    let protected = unsafe { SetWindowDisplayAffinity(host.0, WDA_EXCLUDEFROMCAPTURE) };
    settle(hold);
    let excluded = capture()?;
    let mut affinity = 0;
    let query = unsafe { GetWindowDisplayAffinity(host.0, &mut affinity) };
    println!(
        "layered={layered} host-vs-back={:.4}% off-vs-empty={:.4}% WDA={protected:?} affinity={:?} on-vs-back={:.4}% on-vs-off={:.4}%",
        delta(&empty, &background),
        delta(&control, &empty),
        query.map(|_| affinity),
        delta(&excluded, &background),
        delta(&excluded, &control)
    );
    if protected.is_ok() {
        unsafe {
            SetWindowDisplayAffinity(host.0, WDA_NONE)?;
        }
    }
    settle(hold);
    let again = capture()?;
    println!(
        "off-again-vs-empty={:.4}% off-again-vs-off={:.4}%",
        delta(&again, &empty),
        delta(&again, &control)
    );
    if !layered {
        scroll(source, source)?;
        if let Some(child) = child {
            scroll(source, child)?;
        }
    }
    Ok(())
}
