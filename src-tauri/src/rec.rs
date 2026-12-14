//! Instant screen recording (Clip tab "Record" button).
//!
//! One click starts recording the MAIN screen right away (no "drag a box"),
//! click again (or the red pill in the notch) to stop. The video is saved as
//! an MP4 in `Videos\Screen Recordings\`.
//!
//! How it works (Windows only, nothing to install):
//! - A thread grabs the screen ~30 times a second with GDI (same as the
//!   screenshot button) and draws the mouse pointer on top.
//! - Each picture is turned into NV12 (the colour format video encoders eat)
//!   by our own small loop below, so we don't depend on Windows picking a
//!   colour converter for us.
//! - Windows' built-in Media Foundation "sink writer" encodes H.264 into the
//!   .mp4 file (it uses the graphics card's encoder when it can).
//! - Frame times are the real clock time, so if the PC is busy and a frame is
//!   late, the video just holds the last picture a bit longer (no speed-up).
//! - The notch hides itself from the capture while recording.
//! - Video only, no sound (yet).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;

use tauri::{AppHandle, Manager};

use crate::pdf;
use crate::shot::{self, ShotResult};

struct Running {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<Result<(), String>>,
    path: PathBuf,
    started: Instant,
}

static REC: Mutex<Option<Running>> = Mutex::new(None);

/// Start recording now. `stamp` = local time from the page for the file name.
#[tauri::command]
pub async fn record_start(stamp: String, app: AppHandle) -> Result<(), String> {
    let mut rec = REC.lock().map_err(|_| "busy")?;
    if rec.is_some() {
        return Ok(()); // already recording
    }
    let dir = app
        .path()
        .video_dir()
        .map_err(|e| e.to_string())?
        .join("Screen Recordings");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp: String = stamp
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | ' '))
        .take(40)
        .collect();
    let path = pdf::unique_path(dir, &format!("Recording {}", stamp.trim()), "", "mp4");

    let window = app.get_webview_window("notch").ok_or("no notch window")?;
    shot::hide_from_capture(&window, true);

    let stop = Arc::new(AtomicBool::new(false));
    // The thread tells us once the encoder is set up (or why it couldn't be).
    let (ready_tx, ready_rx) = mpsc::channel();
    let thread = {
        let (stop, path) = (stop.clone(), path.clone());
        std::thread::spawn(move || sys::record(&path, &stop, ready_tx))
    };
    match ready_rx.recv() {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            let _ = thread.join();
            shot::hide_from_capture(&window, false);
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
        Err(_) => {
            shot::hide_from_capture(&window, false);
            let _ = std::fs::remove_file(&path);
            return Err(match thread.join() {
                Ok(Err(e)) => e,
                _ => "Recorder stopped unexpectedly".into(),
            });
        }
    }
    *rec = Some(Running { stop, thread, path, started: Instant::now() });
    Ok(())
}

/// Stop and finish the file. Returns the same shape as a screenshot result.
#[tauri::command]
pub async fn record_stop(app: AppHandle) -> Result<ShotResult, String> {
    let running = REC.lock().map_err(|_| "busy")?.take().ok_or("Not recording")?;
    running.stop.store(true, Ordering::SeqCst);
    let secs = running.started.elapsed().as_secs();
    // Finishing writes the MP4 index; takes a moment for long videos.
    let result = running
        .thread
        .join()
        .unwrap_or_else(|_| Err("Recorder crashed".into()));
    if let Some(window) = app.get_webview_window("notch") {
        shot::hide_from_capture(&window, false);
    }
    result?;
    let size = std::fs::metadata(&running.path).map(|m| m.len()).unwrap_or(0);
    pdf::allow_reveal(&app, &running.path);
    Ok(ShotResult {
        message: "Recording saved".into(),
        detail: format!("{}:{:02} · {}", secs / 60, secs % 60, pdf::human_size(size)),
        output: running.path.to_string_lossy().into_owned(),
    })
}

/// Turn one BGRA picture (top row first) into NV12: a full-size brightness
/// plane, then one colour pair per 2×2 block. `w` and `h` must be even.
/// BT.709 "TV range" numbers, which is what players expect for HD video.
pub fn bgra_to_nv12(bgra: &[u8], w: usize, h: usize, out: &mut Vec<u8>) {
    out.clear();
    out.resize(w * h * 3 / 2, 0);
    let (y_plane, uv_plane) = out.split_at_mut(w * h);
    for row in 0..h {
        let src = &bgra[row * w * 4..(row + 1) * w * 4];
        let dst = &mut y_plane[row * w..(row + 1) * w];
        for (d, px) in dst.iter_mut().zip(src.chunks_exact(4)) {
            let (b, g, r) = (px[0] as i32, px[1] as i32, px[2] as i32);
            *d = (((47 * r + 157 * g + 16 * b + 128) >> 8) + 16) as u8;
        }
    }
    for row in 0..h / 2 {
        let top = &bgra[(row * 2) * w * 4..(row * 2 + 1) * w * 4];
        let bot = &bgra[(row * 2 + 1) * w * 4..(row * 2 + 2) * w * 4];
        let dst = &mut uv_plane[row * w..(row + 1) * w];
        for col in 0..w / 2 {
            let i = col * 8;
            // Average the 2×2 block.
            let avg = |c: usize| {
                (top[i + c] as i32 + top[i + 4 + c] as i32 + bot[i + c] as i32 + bot[i + 4 + c] as i32 + 2) / 4
            };
            let (b, g, r) = (avg(0), avg(1), avg(2));
            dst[col * 2] = (((-26 * r - 87 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            dst[col * 2 + 1] = (((112 * r - 102 * g - 10 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
        }
    }
}

#[cfg(windows)]
mod sys {
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::Sender;
    use std::time::{Duration, Instant};

    use windows::core::HSTRING;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
    use windows::Win32::UI::WindowsAndMessaging::{
        DrawIconEx, GetCursorInfo, GetIconInfo, GetSystemMetrics, CURSORINFO, CURSOR_SHOWING,
        DI_NORMAL, ICONINFO, SM_CXSCREEN, SM_CYSCREEN,
    };

    const FPS: u32 = 30;
    /// Safety net: stop by itself after 2 hours.
    const MAX_SECS: u64 = 2 * 60 * 60;
    /// MF_VERSION (MF_SDK_VERSION << 16 | MF_API_VERSION) for MFStartup.
    const MF_VERSION: u32 = 0x0002_0070;

    pub fn record(path: &Path, stop: &AtomicBool, ready: Sender<Result<(), String>>) -> Result<(), String> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let started = MFStartup(MF_VERSION, MFSTARTUP_FULL);
            let result = match &started {
                Ok(()) => run(path, stop, &ready),
                Err(e) => Err(format!("Windows video isn't available: {e}")),
            };
            if let Err(e) = &result {
                let _ = ready.send(Err(e.clone())); // ignored if already "ready"
            }
            if started.is_ok() {
                let _ = MFShutdown();
            }
            CoUninitialize();
            result
        }
    }

    unsafe fn run(path: &Path, stop: &AtomicBool, ready: &Sender<Result<(), String>>) -> Result<(), String> {
        let e = |what: &str| {
            let what = what.to_string();
            move |err: windows::core::Error| format!("{what}: {err}")
        };
        // Main screen, in real pixels; video sizes must be even.
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        if sw < 16 || sh < 16 {
            return Err("No screen found".into());
        }
        let (w, h) = ((sw & !1) as u32, (sh & !1) as u32);

        // ---- Encoder setup ----
        let mut attrs: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut attrs, 2).map_err(e("Video setup"))?;
        let attrs = attrs.ok_or("Video setup failed")?;
        // Use the graphics card's encoder if there is one (much lighter).
        let _ = attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1);
        let writer = MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attrs)
            .map_err(e("Couldn't create the video file"))?;

        let size = ((w as u64) << 32) | h as u64;
        let rate = ((FPS as u64) << 32) | 1;
        // Bit rate: ~0.12 bits per pixel per frame: sharp text, sane file size
        // (1080p ≈ 7.5 Mbit/s ≈ 56 MB per minute).
        let bitrate = ((w as u64 * h as u64 * FPS as u64) / 8).clamp(2_000_000, 24_000_000) as u32;

        let out = MFCreateMediaType().map_err(e("Video setup"))?;
        out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(e("Video setup"))?;
        out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).map_err(e("Video setup"))?;
        out.SetUINT32(&MF_MT_AVG_BITRATE, bitrate).map_err(e("Video setup"))?;
        out.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(e("Video setup"))?;
        out.SetUINT64(&MF_MT_FRAME_SIZE, size).map_err(e("Video setup"))?;
        out.SetUINT64(&MF_MT_FRAME_RATE, rate).map_err(e("Video setup"))?;
        out.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1).map_err(e("Video setup"))?;
        let stream = writer.AddStream(&out).map_err(e("H.264 encoder"))?;

        let input = MFCreateMediaType().map_err(e("Video setup"))?;
        input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(e("Video setup"))?;
        input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12).map_err(e("Video setup"))?;
        input.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(e("Video setup"))?;
        input.SetUINT64(&MF_MT_FRAME_SIZE, size).map_err(e("Video setup"))?;
        input.SetUINT64(&MF_MT_FRAME_RATE, rate).map_err(e("Video setup"))?;
        input.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, (1u64 << 32) | 1).map_err(e("Video setup"))?;
        writer.SetInputMediaType(stream, &input, None).map_err(e("H.264 encoder"))?;
        writer.BeginWriting().map_err(e("H.264 encoder"))?;

        // ---- Screen grabbing setup (reused for every frame) ----
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w as i32, h as i32);
        let old = SelectObject(mem, bmp.into());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32), // top row first
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let mut nv12 = Vec::new();

        let _ = ready.send(Ok(()));

        let frame = Duration::from_secs(1) / FPS;
        let t0 = Instant::now();
        let mut next = t0;
        let mut last_ts: i64 = -1;
        let mut failed: Option<String> = None;
        while !stop.load(Ordering::SeqCst) && t0.elapsed().as_secs() < MAX_SECS {
            let ts = (t0.elapsed().as_nanos() / 100) as i64; // 100 ns units
            if ts <= last_ts {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            let _ = BitBlt(mem, 0, 0, w as i32, h as i32, Some(screen), 0, 0, SRCCOPY | CAPTUREBLT);
            draw_cursor(mem);
            GetDIBits(mem, bmp, 0, h, Some(bgra.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            super::bgra_to_nv12(&bgra, w as usize, h as usize, &mut nv12);
            if let Err(err) = write_frame(&writer, stream, &nv12, ts, frame.as_nanos() as i64 / 100) {
                failed = Some(format!("Recording stopped: {err}"));
                break;
            }
            last_ts = ts;
            // Wait for the next frame slot; if we're behind, don't try to catch up.
            next += frame;
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                next = now;
            }
        }

        SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);

        // Writes the MP4 index. Without it the file won't play.
        let finished = writer.Finalize().map_err(e("Couldn't finish the video"));
        match failed {
            Some(msg) => Err(msg),
            None => finished,
        }
    }

    unsafe fn write_frame(
        writer: &IMFSinkWriter,
        stream: u32,
        data: &[u8],
        time: i64,
        duration: i64,
    ) -> windows::core::Result<()> {
        let buffer = MFCreateMemoryBuffer(data.len() as u32)?;
        let mut ptr = std::ptr::null_mut();
        buffer.Lock(&mut ptr, None, None)?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(data.len() as u32)?;
        let sample = MFCreateSample()?;
        sample.AddBuffer(&buffer)?;
        sample.SetSampleTime(time)?;
        sample.SetSampleDuration(duration)?;
        writer.WriteSample(stream, &sample)
    }

    /// GDI screen grabs don't include the mouse pointer, so draw it ourselves.
    unsafe fn draw_cursor(dc: HDC) {
        let mut ci = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() || ci.flags.0 & CURSOR_SHOWING.0 == 0 {
            return;
        }
        let mut ii = ICONINFO::default();
        let (hx, hy) = if GetIconInfo(ci.hCursor.into(), &mut ii).is_ok() {
            // GetIconInfo makes copies of the cursor pictures: free them.
            if !ii.hbmMask.is_invalid() {
                let _ = DeleteObject(ii.hbmMask.into());
            }
            if !ii.hbmColor.is_invalid() {
                let _ = DeleteObject(ii.hbmColor.into());
            }
            (ii.xHotspot as i32, ii.yHotspot as i32)
        } else {
            (0, 0)
        };
        let _ = DrawIconEx(dc, ci.ptScreenPos.x - hx, ci.ptScreenPos.y - hy, ci.hCursor.into(), 0, 0, 0, None, DI_NORMAL);
    }
}

#[cfg(not(windows))]
mod sys {
    use std::path::Path;
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::Sender;

    pub fn record(_path: &Path, _stop: &AtomicBool, _ready: Sender<Result<(), String>>) -> Result<(), String> {
        Err("Screen recording only works on Windows".into())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rec_nv12_colours() {
        // 2×2 white, then 2×2 pure red (BGRA).
        let white = [255u8; 16];
        let mut out = Vec::new();
        super::bgra_to_nv12(&white, 2, 2, &mut out);
        assert_eq!(out.len(), 6);
        assert!(out[..4].iter().all(|&y| (234..=236).contains(&y)), "{out:?}");
        assert!((127..=129).contains(&out[4]) && (127..=129).contains(&out[5]), "{out:?}");

        let red = [0u8, 0, 255, 255].repeat(4);
        super::bgra_to_nv12(&red, 2, 2, &mut out);
        assert!(out[5] > 200, "red has a high V: {out:?}");
        assert!(out[4] < 128, "red has a low U: {out:?}");
    }
}
