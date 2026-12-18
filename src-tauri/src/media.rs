//! "What's playing" + media controls.
//!
//! Windows has one system-wide list of media sessions (the same one behind
//! the volume flyout): Spotify, browsers playing YouTube, Apple Music, etc.
//! all report into it. The API is called GSMTC:
//! GlobalSystemMediaTransportControlsSessionManager. We poll it once a
//! second and send the result to the frontend as a `media` event.
//!
//! On macOS/Linux there's no GSMTC, so those builds just report "nothing
//! playing". That keeps the app compiling everywhere for UI work.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct MediaState {
    /// Identifies the track; the frontend uses it to know when the song changed.
    pub track_id: String,
    pub title: String,
    pub artist: String,
    /// App that's playing, e.g. "Spotify.exe".
    pub app: String,
    pub playing: bool,
    pub position_ms: i64,
    pub duration_ms: i64,
    /// Unix time (ms) when `position_ms` was measured, so the frontend can
    /// move the progress bar smoothly between updates.
    pub updated_at_ms: i64,
    /// Album art as a `data:` URL. Only sent when the track changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
}

/// Last state we sent, including the album art, so a freshly loaded frontend
/// can ask for everything with `get_media`.
#[derive(Default)]
pub struct MediaCache {
    current: Mutex<Option<MediaState>>,
    worker: std::sync::OnceLock<std::thread::Thread>,
}

#[tauri::command]
pub fn get_media(app: AppHandle) -> Option<MediaState> {
    app.state::<MediaCache>().current.lock().unwrap().clone()
}

#[tauri::command]
pub async fn media_control(app: AppHandle, action: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || platform::control(&action))
        .await
        .map_err(|e| e.to_string())??;
    // Refresh after a click without increasing the idle polling rate.
    if let Some(worker) = app.state::<MediaCache>().worker.get() {
        worker.unpark();
    }
    Ok(())
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let _ = app.state::<MediaCache>().worker.set(std::thread::current());
        let mut last_sent: Option<MediaState> = None;
        let mut last_art: Option<(String, Option<String>)> = None;
        // Seconds left of "keep re-reading the art" after a song change, and a slow
        // re-check counter after that.
        let mut art_tries: u32 = 0;
        let mut tick: u32 = 0;

        loop {
            let current = platform::read().ok().flatten();
            tick = tick.wrapping_add(1);
            let mut art_changed = false;

            let mut full = current.clone();
            if let Some(state) = full.as_mut() {
                // Read the album art when the track changes (it's slow), then again every
                // second for 10 s, then every 10 s. Browsers (YouTube/Spotify web in
                // Brave/Chrome) send the new title FIRST and the new thumbnail a few
                // seconds LATER, so reading only once kept the old picture or the
                // browser's logo (owner's bug after pressing "next" in the notch).
                let new_track = last_art.as_ref().map(|(id, _)| id != &state.track_id).unwrap_or(true);
                if new_track {
                    let art = platform::read_art(state).ok().flatten();
                    last_art = Some((state.track_id.clone(), art));
                    art_tries = 10;
                } else if art_tries > 0 || tick.is_multiple_of(10) {
                    art_tries = art_tries.saturating_sub(1);
                    if let Ok(Some(art)) = platform::read_art(state) {
                        if let Some((_, old)) = last_art.as_mut() {
                            if old.as_deref() != Some(art.as_str()) {
                                *old = Some(art);
                                art_changed = true;
                            }
                        }
                    }
                }
                state.art = last_art.as_ref().and_then(|(_, a)| a.clone());
            }

            // Compare without the art (big string) and without the timestamp.
            let changed = match (&last_sent, &current) {
                (None, None) => false,
                (Some(a), Some(b)) => {
                    a.track_id != b.track_id
                        || a.playing != b.playing
                        || (a.position_ms - b.position_ms).abs() > 1500
                        || a.duration_ms != b.duration_ms
                }
                _ => true,
            };

            if changed || art_changed {
                let track_changed = last_sent.as_ref().map(|s| s.track_id.clone())
                    != current.as_ref().map(|s| s.track_id.clone());
                let mut payload = full.clone();
                if !track_changed && !art_changed {
                    if let Some(p) = payload.as_mut() {
                        p.art = None; // frontend already has it
                    }
                }
                let _ = app.emit("media", payload);
                last_sent = current;
            }

            // Move (not copy) into the cache: the art string can be hundreds of KB,
            // and copying it every second was wasted work.
            *app.state::<MediaCache>().current.lock().unwrap() = full;

            std::thread::park_timeout(std::time::Duration::from_millis(1000));
        }
    });
}

#[cfg(windows)]
mod platform {
    use super::MediaState;
    use base64::Engine;
    use windows::core::Result;
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::DataReader;

    /// Windows times are in 100-nanosecond "ticks".
    const TICKS_PER_MS: i64 = 10_000;
    /// Ticks between 1601-01-01 (Windows epoch) and 1970-01-01 (Unix epoch).
    const EPOCH_DIFF_TICKS: i64 = 116_444_736_000_000_000;

    fn session() -> Result<Option<Session>> {
        let manager = Manager::RequestAsync()?.get()?;
        // GetCurrentSession fails when nothing has ever played; treat as None.
        Ok(manager.GetCurrentSession().ok())
    }

    pub fn read() -> Result<Option<MediaState>> {
        let Some(s) = session()? else { return Ok(None) };
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        let title = props.Title()?.to_string();
        if title.is_empty() {
            return Ok(None);
        }
        let artist = props.Artist()?.to_string();
        let app = s.SourceAppUserModelId()?.to_string();
        let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;

        let tl = s.GetTimelineProperties()?;
        let position_ms = tl.Position()?.Duration / TICKS_PER_MS;
        let duration_ms = (tl.EndTime()?.Duration - tl.StartTime()?.Duration) / TICKS_PER_MS;
        let updated_at_ms = (tl.LastUpdatedTime()?.UniversalTime - EPOCH_DIFF_TICKS) / TICKS_PER_MS;

        Ok(Some(MediaState {
            track_id: format!("{app}|{title}|{artist}"),
            title,
            artist,
            app,
            playing,
            position_ms,
            duration_ms,
            updated_at_ms,
            art: None,
        }))
    }

    pub fn read_art(expected: &MediaState) -> Result<Option<String>> {
        let Some(s) = session()? else { return Ok(None) };
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        // A second player may have become current between the metadata and art calls.
        if s.SourceAppUserModelId()?.to_string() != expected.app
            || props.Title()?.to_string() != expected.title
            || props.Artist()?.to_string() != expected.artist {
            return Ok(None);
        }
        let Ok(thumb) = props.Thumbnail() else { return Ok(None) };
        let stream = thumb.OpenReadAsync()?.get()?;
        let size = stream.Size()?;
        if size == 0 || size > 8 * 1024 * 1024 {
            return Ok(None);
        }
        let mime = stream.ContentType().map(|m| m.to_string()).unwrap_or_default();
        let mime = if mime.is_empty() { "image/png".to_string() } else { mime };

        let reader = DataReader::CreateDataReader(&stream)?;
        if reader.LoadAsync(size as u32)?.get()? != size as u32 { return Ok(None); }
        let mut bytes = vec![0u8; size as usize];
        reader.ReadBytes(&mut bytes)?;

        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        Ok(Some(format!("data:{mime};base64,{b64}")))
    }

    pub fn control(action: &str) -> std::result::Result<(), String> {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        let s = session().map_err(|_| "Player unavailable")?.ok_or("No active player")?;
        let (request, key) = match action {
            "next" => (s.TrySkipNextAsync(), VK_MEDIA_NEXT_TRACK),
            "previous" => (s.TrySkipPreviousAsync(), VK_MEDIA_PREV_TRACK),
            "toggle" => (s.TryTogglePlayPauseAsync(), VK_MEDIA_PLAY_PAUSE),
            _ => return Err("Unknown playback command".into()),
        };
        // Completing the WinRT operation doesn't mean the player accepted it.
        // Never send a second skip just because metadata is slow to update.
        if request.and_then(|op| op.get()).unwrap_or(false) {
            return Ok(());
        }
        let input = |flags| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: key, dwFlags: flags, ..Default::default() },
            },
        };
        let keys = [input(KEYEVENTF_EXTENDEDKEY), input(KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP)];
        if unsafe { SendInput(&keys, std::mem::size_of::<INPUT>() as i32) } != 2 {
            return Err("Windows blocked the media key".into());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use super::MediaState;
    pub type Result<T> = std::result::Result<T, String>;
    pub fn read() -> Result<Option<MediaState>> { Ok(None) }
    pub fn read_art(_: &MediaState) -> Result<Option<String>> { Ok(None) }
    pub fn control(_action: &str) -> Result<()> { Err("Requires Windows".into()) }
}
