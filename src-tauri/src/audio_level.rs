//! Music waveform in sync with the real sound.
//!
//! Windows keeps a "peak meter" for the speakers/headphones: how loud the audio
//! going out is right now (0.0–1.0). We read it ~30 times a second and send it to
//! the page as the `level` event; main.js turns it into the bar heights.
//! It's only LOUDNESS (no recording, no audio data is captured or saved).
//! Only runs while the page asks (`set_level_watch`): music playing + the pill or
//! a music view showing. Otherwise the thread sleeps.

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::AppHandle;

static WATCH: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn set_level_watch(on: bool) {
    WATCH.store(on, Ordering::Relaxed);
}

#[cfg(not(windows))]
pub fn start(_app: AppHandle) {}

#[cfg(windows)]
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        use std::time::{Duration, Instant};
        use tauri::{Emitter, Manager};
        use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
        use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
        use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        // The default output can change (headphones plugged in): look it up again every 3 s.
        let meter = || -> Option<IAudioMeterInformation> {
            unsafe {
                let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
                let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
                dev.Activate::<IAudioMeterInformation>(CLSCTX_ALL, None).ok()
            }
        };
        let notch = app.get_webview_window("notch");
        let mut m: Option<IAudioMeterInformation> = None;
        // (Not `now() - 60 s`: Instant can't go below boot time, and Notchy starts right
        // after sign-in, so that subtraction could panic and kill this thread.)
        let mut found_at = Instant::now();
        loop {
            // Nothing to draw while the notch is hidden (a full-screen app is in front).
            let hidden = notch.as_ref().is_some_and(|w| !w.is_visible().unwrap_or(true));
            if !WATCH.load(Ordering::Relaxed) || hidden {
                m = None;
                std::thread::sleep(Duration::from_millis(250));
                continue;
            }
            if m.is_none() || found_at.elapsed() > Duration::from_secs(3) {
                m = meter();
                found_at = Instant::now();
            }
            let level = m.as_ref().and_then(|x| unsafe { x.GetPeakValue().ok() }).unwrap_or(0.0);
            let _ = app.emit("level", level);
            std::thread::sleep(Duration::from_millis(33));
        }
    });
}
