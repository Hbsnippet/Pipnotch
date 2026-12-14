//! Screenshots (Clip tab).
//!
//! - "Full screen": we grab every monitor ourselves (Win32 GDI), save a PNG
//!   to Pictures\Screenshots and also put the picture on the clipboard.
//! - "Snip area": opens Windows' own snipping overlay (`ms-screenclip:`),
//!   which lets you drag a box; the result goes to the clipboard.
//!
//! In both cases the notch is hidden from the capture for a moment
//! (SetWindowDisplayAffinity), so the open notch isn't in the picture.

use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::{clip, pdf};

#[derive(Serialize)]
pub struct ShotResult {
    pub message: String,
    pub detail: String,
    pub output: String,
}

/// `stamp` is the local date/time from the page, e.g. "2026-12-14 15.30.12".
#[tauri::command]
pub async fn screenshot_full(stamp: String, app: AppHandle) -> Result<ShotResult, String> {
    let window = app.get_webview_window("notch").ok_or("no notch window")?;
    sys::hide_from_capture(&window, true);
    // Give Windows a frame or two to redraw without the notch.
    std::thread::sleep(Duration::from_millis(150));
    let grabbed = sys::grab_screen();
    sys::hide_from_capture(&window, false);
    let (w, h, rgba) = grabbed?;

    let dir = app
        .path()
        .picture_dir()
        .map_err(|e| e.to_string())?
        .join("Screenshots");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Only keep safe characters from the page's text.
    let stamp: String = stamp
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | ' '))
        .take(40)
        .collect();
    let path: PathBuf = pdf::unique_path(dir, &format!("Screenshot {}", stamp.trim()), "", "png");

    // No .clone(): a full-screen picture is ~33 MB at 4K. We take the bytes back
    // with into_raw() below for the clipboard.
    let img = image::RgbaImage::from_raw(w, h, rgba).ok_or("bad picture size")?;
    img.save_with_format(&path, image::ImageFormat::Png)
        .map_err(|e| format!("Couldn't save: {e}"))?;
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);

    // Copying is a bonus: if it fails the file is still saved.
    let copied = clip::write_image(w as usize, h as usize, img.into_raw()).is_ok();
    pdf::allow_reveal(&app, &path);
    Ok(ShotResult {
        message: "Screenshot saved".into(),
        detail: format!(
            "{w}×{h} · {}{}",
            pdf::human_size(size),
            if copied { " · copied" } else { "" }
        ),
        output: path.to_string_lossy().into_owned(),
    })
}

/// Open Windows' "drag a box" snipping overlay. `record` = open it in screen
/// recording mode instead (Snipping Tool records, then lets you save the video).
#[tauri::command]
pub fn screenshot_snip(app: AppHandle, record: Option<bool>) -> Result<(), String> {
    let window = app.get_webview_window("notch").ok_or("no notch window")?;
    sys::hide_from_capture(&window, true);
    let started = sys::open_snip(record.unwrap_or(false));
    // The overlay freezes the screen as it opens; after that the notch
    // may appear in captures again.
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        sys::hide_from_capture(&window, false);
    });
    started
}

/// Keep the notch out of screen captures (screenshots, recordings) or let it back in.
pub fn hide_from_capture(window: &tauri::WebviewWindow, hide: bool) {
    sys::hide_from_capture(window, hide)
}

#[cfg(windows)]
mod sys {
    use tauri::WebviewWindow;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SetWindowDisplayAffinity, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
    };

    pub fn hide_from_capture(window: &WebviewWindow, hide: bool) {
        if let Ok(hwnd) = window.hwnd() {
            let mode = if hide { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
            // Needs Windows 10 2004 or newer; harmless if it fails.
            let _ = unsafe { SetWindowDisplayAffinity(windows::Win32::Foundation::HWND(hwnd.0 as _), mode) };
        }
    }

    /// The whole desktop (all monitors) as RGBA pixels.
    pub fn grab_screen() -> Result<(u32, u32, Vec<u8>), String> {
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if w <= 0 || h <= 0 {
                return Err("No screen found".into());
            }
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let copied = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY | CAPTUREBLT);

            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // negative = rows top to bottom
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            let rows = GetDIBits(
                mem,
                bmp,
                0,
                h as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );

            SelectObject(mem, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);

            if copied.is_err() || rows == 0 {
                return Err("Couldn't capture the screen".into());
            }
            // Windows gives blue-green-red; pictures want red-green-blue.
            for px in pixels.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }
            Ok((w as u32, h as u32, pixels))
        }
    }

    pub fn open_snip(record: bool) -> Result<(), String> {
        // Video: Snipping Tool's "capture/video" link (Windows 11 Snipping Tool).
        // NOT tested on a PC yet; if an old Snipping Tool ignores it, the normal
        // overlay opens and its toolbar has a video switch.
        let uri = if record {
            "ms-screenclip://capture/video?enabledModes=RecordVideo&user-agent=Notchy"
        } else {
            "ms-screenclip:"
        };
        std::process::Command::new("explorer")
            .arg(uri)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[cfg(not(windows))]
mod sys {
    use tauri::WebviewWindow;

    pub fn hide_from_capture(_window: &WebviewWindow, _hide: bool) {}

    pub fn grab_screen() -> Result<(u32, u32, Vec<u8>), String> {
        Err("Screenshots only work on Windows".into())
    }

    pub fn open_snip(_record: bool) -> Result<(), String> {
        Err("Snipping only works on Windows".into())
    }
}
