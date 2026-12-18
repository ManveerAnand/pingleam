use crate::{core::Original, win::handle};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::HSTRING,
};

const SIZE: i32 = 32;

pub fn png_for_exe(exe: &str) -> Option<Vec<u8>> {
    if exe.trim().is_empty() {
        return None;
    }
    unsafe {
        let mut info = SHFILEINFOW::default();
        if SHGetFileInfoW(
            &HSTRING::from(exe),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        ) != 0
        {
            let bytes = draw(info.hIcon);
            let _ = DestroyIcon(info.hIcon);
            if bytes.is_some() {
                return bytes;
            }
        }
    }
    None
}

pub fn png(saved: &Original) -> Vec<u8> {
    let h = handle(saved.hwnd);
    let mut raw = 0usize;
    // The window or its class owns these icon handles.
    unsafe {
        SendMessageTimeoutW(
            h,
            WM_GETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            60,
            Some(&mut raw),
        );
        if raw == 0 {
            raw = GetClassLongPtrW(h, GCLP_HICON);
        }
        if raw != 0
            && let Some(bytes) = draw(HICON(raw as *mut _))
        {
            return bytes;
        }
    }
    if let Some(bytes) = png_for_exe(&saved.exe) {
        return bytes;
    }
    include_bytes!("../icons/icon.png").to_vec()
}

fn draw(icon: HICON) -> Option<Vec<u8>> {
    let mut pixels = vec![0; (SIZE * SIZE * 4) as usize];
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE,
                biHeight: -SIZE,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let bmp = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            let _ = DeleteObject(bmp.into());
            return None;
        }
        let old = SelectObject(dc, bmp.into());
        let result = DrawIconEx(dc, 0, 0, icon, SIZE, SIZE, 0, None, DI_NORMAL);
        let _ = GdiFlush();
        if result.is_ok() && !old.is_invalid() {
            std::ptr::copy_nonoverlapping(bits.cast::<u8>(), pixels.as_mut_ptr(), pixels.len());
        }
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
        let _ = DeleteObject(bmp.into());
        result.ok()?;
    }
    let mut visible = false;
    for px in pixels.chunks_exact_mut(4) {
        px.swap(0, 2);
        if let Some(alpha) = std::num::NonZeroU16::new(px[3] as u16) {
            visible = true;
            for c in &mut px[..3] {
                *c = ((*c as u16 * 255) / alpha.get()).min(255) as u8;
            }
        }
    }
    if !visible {
        return None;
    }
    let mut bytes = Vec::new();
    let mut enc = png::Encoder::new(&mut bytes, SIZE as u32, SIZE as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(&pixels).ok()?;
    Some(bytes)
}
