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
pub struct MediaCache(pub Mutex<Option<MediaState>>);

#[tauri::command]
pub fn get_media(app: AppHandle) -> Option<MediaState> {
    app.state::<MediaCache>().0.lock().unwrap().clone()
}

#[tauri::command]
pub fn media_control(action: String) -> Result<(), String> {
    platform::control(&action).map_err(|e| e.to_string())
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_sent: Option<MediaState> = None;
        let mut last_art: Option<(String, Option<String>)> = None;

        loop {
            let current = platform::read().ok().flatten();

            let mut full = current.clone();
            if let Some(state) = full.as_mut() {
                // Fetch album art only when the track changes (it's slow).
                let need_art = last_art.as_ref().map(|(id, _)| id != &state.track_id).unwrap_or(true);
                if need_art {
                    let art = platform::read_art().ok().flatten();
                    last_art = Some((state.track_id.clone(), art));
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

            if changed {
                let track_changed = last_sent.as_ref().map(|s| s.track_id.clone())
                    != current.as_ref().map(|s| s.track_id.clone());
                let mut payload = full.clone();
                if !track_changed {
                    if let Some(p) = payload.as_mut() {
                        p.art = None; // frontend already has it
                    }
                }
                let _ = app.emit("media", payload);
                last_sent = current;
            }

            // Move (not copy) into the cache: the art string can be hundreds of KB,
            // and copying it every second was wasted work.
            *app.state::<MediaCache>().0.lock().unwrap() = full;

            std::thread::sleep(std::time::Duration::from_millis(1000));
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

    pub fn read_art() -> Result<Option<String>> {
        let Some(s) = session()? else { return Ok(None) };
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        let Ok(thumb) = props.Thumbnail() else { return Ok(None) };
        let stream = thumb.OpenReadAsync()?.get()?;
        let size = stream.Size()? as u32;
        if size == 0 {
            return Ok(None);
        }
        let mime = stream.ContentType().map(|m| m.to_string()).unwrap_or_default();
        let mime = if mime.is_empty() { "image/png".to_string() } else { mime };

        let reader = DataReader::CreateDataReader(&stream)?;
        reader.LoadAsync(size)?.get()?;
        let mut bytes = vec![0u8; size as usize];
        reader.ReadBytes(&mut bytes)?;

        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        Ok(Some(format!("data:{mime};base64,{b64}")))
    }

    pub fn control(action: &str) -> Result<()> {
        let Some(s) = session()? else { return Ok(()) };
        match action {
            "toggle" => { s.TryTogglePlayPauseAsync()?.get()?; }
            // Spotify & co. say "I have a next/previous track" and skip fine.
            // YouTube in a browser usually doesn't (Windows greys the buttons
            // out and the skip call just returns false). Then we act like a
            // normal player instead: Previous = back to the start, Next = jump
            // to the end so YouTube's autoplay / playlist moves on.
            "next" => {
                if !try_skip(&s, true)? {
                    let tl = s.GetTimelineProperties()?;
                    // Half a second before the end: exactly-at-the-end seeks
                    // are sometimes ignored.
                    let end = tl.EndTime()?.Duration - 500 * TICKS_PER_MS;
                    if end > 0 {
                        seek(&s, end)?;
                    }
                }
            }
            "previous" => {
                if !try_skip(&s, false)? {
                    seek(&s, 0)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Skip only if the app says it can; returns false when it can't or refused.
    fn try_skip(s: &Session, next: bool) -> Result<bool> {
        let controls = s.GetPlaybackInfo()?.Controls()?;
        if next {
            Ok(controls.IsNextEnabled()? && s.TrySkipNextAsync()?.get()?)
        } else {
            Ok(controls.IsPreviousEnabled()? && s.TrySkipPreviousAsync()?.get()?)
        }
    }

    /// Jump to a position (in ticks). Quietly does nothing if the app can't seek.
    fn seek(s: &Session, ticks: i64) -> Result<()> {
        let controls = s.GetPlaybackInfo()?.Controls()?;
        if controls.IsPlaybackPositionEnabled()? {
            s.TryChangePlaybackPositionAsync(ticks)?.get()?;
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    use super::MediaState;
    pub type Result<T> = std::result::Result<T, String>;
    pub fn read() -> Result<Option<MediaState>> { Ok(None) }
    pub fn read_art() -> Result<Option<String>> { Ok(None) }
    pub fn control(_action: &str) -> Result<()> { Ok(()) }
}
