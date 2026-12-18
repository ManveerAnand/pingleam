//! Debug smoke only. WebView2 captures just our page, never the desktop behind it.
use std::{path::Path, sync::mpsc, time::Duration};
use tauri::WebviewWindow;
use webview2_com::{
    CapturePreviewCompletedHandler,
    Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
use windows::{
    Win32::{
        System::Com::{STGM_CREATE, STGM_SHARE_EXCLUSIVE, STGM_WRITE},
        UI::Shell::SHCreateStreamOnFileEx,
    },
    core::HSTRING,
};

pub fn outlined(window: &WebviewWindow, id: usize) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(dir) = std::env::var_os("WINDOW_PIN_TEST_DIR").map(std::path::PathBuf::from)
        && std::fs::read_to_string(dir.join("fixture")).is_ok_and(|s| s == id.to_string())
    {
        std::fs::remove_file(dir.join("fixture"))?;
        // Allow the first WebView2 frame to reach the desktop before the
        // smoke runner injects its click or requests the screenshot.
        std::thread::sleep(Duration::from_millis(300));
        if std::env::var_os("WINDOW_PIN_SHOTS").is_some() {
            save(window, &dir.join("picker.png"))?;
        }
        std::fs::write(dir.join("outlined"), b"")?;
    }
    Ok(())
}

pub fn save(window: &WebviewWindow, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let file = HSTRING::from(path.as_os_str());
    let (tx, rx) = mpsc::channel();
    window.with_webview(move |view| unsafe {
        let result = (|| {
            let stream = SHCreateStreamOnFileEx(
                &file,
                (STGM_CREATE | STGM_WRITE | STGM_SHARE_EXCLUSIVE).0,
                0,
                true,
                None,
            )?;
            let done = tx.clone();
            view.controller().CoreWebView2()?.CapturePreview(
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                &stream,
                &CapturePreviewCompletedHandler::create(Box::new(move |result| {
                    let _ = done.send(result);
                    Ok(())
                })),
            )
        })();
        if let Err(e) = result {
            let _ = tx.send(Err(e));
        }
    })?;
    rx.recv_timeout(Duration::from_secs(4))??;
    Ok(())
}
