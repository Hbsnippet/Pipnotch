//! "What's playing" + media controls.
//!
//! Windows has one system-wide list of media sessions (the same one behind
//! the volume flyout): Spotify, browsers playing YouTube, Apple Music, etc.
//! all report into it. The API is called GSMTC:
//! GlobalSystemMediaTransportControlsSessionManager. We poll it once a
//! second (faster for ~2 s after a song change, to catch the album art) and
//! send the result to the frontend as a `media` event.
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
    /// The player lets us jump to a spot (drag the progress bar). Some apps/sites say no.
    pub can_seek: bool,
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
    /// Check quickly until this moment (set by a click, see `check_soon`).
    quick_until: Mutex<Option<std::time::Instant>>,
}

/// How long and how often to look after a click. Players answer a play/pause/skip within
/// about 0.1-1 s; with the normal once-a-second check the notch could lag a whole second.
const QUICK_FOR_MS: u64 = 1500;
const QUICK_EVERY_MS: u64 = 120;

/// After a click: check now, then often for a moment. Idle polling stays once a second.
fn check_soon(app: &AppHandle) {
    let cache = app.state::<MediaCache>();
    *cache.quick_until.lock().unwrap() =
        Some(std::time::Instant::now() + std::time::Duration::from_millis(QUICK_FOR_MS));
    if let Some(worker) = cache.worker.get() {
        worker.unpark();
    }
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
    check_soon(&app);
    Ok(())
}

/// Jump to `position_ms` (from the start of the song). Called once when the user lets go
/// of the progress bar, never while dragging. Wakes the poller so the new spot shows fast.
#[tauri::command]
pub async fn media_seek(app: AppHandle, position_ms: i64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || platform::seek(position_ms.max(0)))
        .await
        .map_err(|e| e.to_string())??;
    check_soon(&app);
    Ok(())
}

/// One try at reading the album art (see `platform::read_art`).
pub enum ArtRead {
    /// The picture as a `data:` URL, plus size and type for the debug log.
    Got { url: String, bytes: usize, mime: &'static str },
    /// Not there (yet): the reason goes in the debug log. We try again later.
    NotReady(&'static str),
}

/// When to try reading the art, in ms after a song change, for try number `n` (0 = first).
/// Windows/Spotify often send the new title first and the picture 0.1-2 s later (or the
/// OLD song's picture for a moment), so we look quickly at first, then calm down:
/// 0, 150, 400, 900, 1800 ms, then once a second up to ~11 s, then every 10 s
/// (catches a browser that swaps its logo for the real thumbnail much later).
fn art_try_at(n: u32) -> u64 {
    const FAST: [u64; 5] = [0, 150, 400, 900, 1800];
    match n as usize {
        i if i < FAST.len() => FAST[i],
        i if i < FAST.len() + 9 => 1800 + 1000 * (i - FAST.len() + 1) as u64,
        i => 10_800 + 10_000 * (i - FAST.len() - 8) as u64,
    }
}

/// Real picture type from the first bytes. Windows' ContentType is sometimes empty or wrong.
#[cfg_attr(not(windows), allow(dead_code))]
fn sniff_mime(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG") { Some("image/png") }
    else if b.starts_with(&[0xFF, 0xD8, 0xFF]) { Some("image/jpeg") }
    else if b.starts_with(b"GIF8") { Some("image/gif") }
    else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" { Some("image/webp") }
    else if b.starts_with(b"BM") { Some("image/bmp") }
    else { None }
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let _ = app.state::<MediaCache>().worker.set(std::thread::current());
        let mut last_sent: Option<MediaState> = None;
        // (track_id, art) of the current song.
        let mut last_art: Option<(String, Option<String>)> = None;
        // The previous song's art, only so the log can say "same picture as last song"
        // (Spotify sometimes hands the old picture with the new title).
        let mut prev_song_art: Option<String> = None;
        let mut tries: u32 = 0; // art tries for the current song
        let mut track_start = std::time::Instant::now();

        loop {
            let current = platform::read().ok().flatten();
            let mut art_changed = false;

            let mut full = current.clone();
            if let Some(state) = full.as_mut() {
                let new_track = last_art.as_ref().map(|(id, _)| id != &state.track_id).unwrap_or(true);
                if new_track {
                    prev_song_art = last_art.take().and_then(|(_, a)| a);
                    last_art = Some((state.track_id.clone(), None));
                    tries = 0;
                    track_start = std::time::Instant::now();
                }
                let elapsed = track_start.elapsed().as_millis() as u64;
                if elapsed >= art_try_at(tries) {
                    tries += 1;
                    let line = match platform::read_art(state) {
                        Ok(ArtRead::Got { url, bytes, mime }) => {
                            let same = prev_song_art.as_deref() == Some(url.as_str());
                            if let Some((_, old)) = last_art.as_mut() {
                                if old.as_deref() != Some(url.as_str()) {
                                    *old = Some(url);
                                    art_changed = true;
                                }
                            }
                            format!("{bytes} bytes {mime}{}", if same { " (same as last song)" } else { "" })
                        }
                        Ok(ArtRead::NotReady(why)) => format!("no art yet: {why}"),
                        Err(e) => format!("error: {e}"),
                    };
                    // Log the quick tries only; the slow 10 s re-checks would just repeat.
                    if tries <= 6 || art_changed {
                        crate::system::debug_log("notchy-media-debug.txt", &format!("{} | try {tries} at {elapsed} ms | {line}", state.track_id));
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
                        || a.can_seek != b.can_seek
                }
                _ => true,
            };

            if changed || art_changed {
                let track_changed = last_sent.as_ref().map(|s| &s.track_id)
                    != current.as_ref().map(|s| &s.track_id);
                let mut payload = full.clone();
                if !track_changed && !art_changed {
                    if let Some(p) = payload.as_mut() {
                        p.art = None; // frontend already has it
                    }
                }
                let _ = app.emit("media", payload);
                last_sent = current;
            }

            // Move (not copy) into the cache: the art string can be hundreds of KB.
            let playing_something = full.is_some();
            *app.state::<MediaCache>().current.lock().unwrap() = full;

            // Normally once a second; sooner when a quick art try is due.
            let mut wait = 1000;
            if playing_something {
                let elapsed = track_start.elapsed().as_millis() as u64;
                wait = art_try_at(tries).saturating_sub(elapsed).clamp(20, 1000);
            }
            let quick = *app.state::<MediaCache>().quick_until.lock().unwrap();
            if quick.is_some_and(|t| std::time::Instant::now() < t) {
                wait = wait.min(QUICK_EVERY_MS);
            }
            std::thread::park_timeout(std::time::Duration::from_millis(wait));
        }
    });
}

#[cfg(windows)]
mod platform {
    use super::{ArtRead, MediaState};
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
        // Album too, so a live and a studio version with the same name are different songs.
        let album = props.AlbumTitle().map(|a| a.to_string()).unwrap_or_default();
        let app = s.SourceAppUserModelId()?.to_string();
        let info = s.GetPlaybackInfo()?;
        let playing = info.PlaybackStatus()? == Status::Playing;
        // Missing/odd answers = "can't seek": the bar then just shows progress, like before.
        let can_seek = info
            .Controls()
            .and_then(|c| c.IsPlaybackPositionEnabled())
            .unwrap_or(false);

        let tl = s.GetTimelineProperties()?;
        let position_ms = tl.Position()?.Duration / TICKS_PER_MS;
        let duration_ms = (tl.EndTime()?.Duration - tl.StartTime()?.Duration) / TICKS_PER_MS;
        let updated_at_ms = (tl.LastUpdatedTime()?.UniversalTime - EPOCH_DIFF_TICKS) / TICKS_PER_MS;

        Ok(Some(MediaState {
            track_id: format!("{app}|{title}|{artist}|{album}"),
            title,
            artist,
            app,
            playing,
            position_ms,
            duration_ms,
            updated_at_ms,
            can_seek,
            art: None,
        }))
    }

    pub fn read_art(expected: &MediaState) -> Result<ArtRead> {
        let Some(s) = session()? else { return Ok(ArtRead::NotReady("no player")) };
        let props = s.TryGetMediaPropertiesAsync()?.get()?;
        // A second player (or the next song) may have become current since `read()`.
        let album = props.AlbumTitle().map(|a| a.to_string()).unwrap_or_default();
        let key = format!("{}|{}|{}|{album}", s.SourceAppUserModelId()?, props.Title()?, props.Artist()?);
        if key != expected.track_id {
            return Ok(ArtRead::NotReady("song changed"));
        }
        let Ok(thumb) = props.Thumbnail() else { return Ok(ArtRead::NotReady("no thumbnail")) };
        let stream = thumb.OpenReadAsync()?.get()?;
        let size = stream.Size()? as usize;
        // 0 bytes = Windows hasn't filled it in yet (not "this song has no art").
        if size == 0 { return Ok(ArtRead::NotReady("0 bytes")) }
        if size > 8 * 1024 * 1024 { return Ok(ArtRead::NotReady("too big")) }

        // One LoadAsync can return fewer bytes than asked: keep loading until we have all.
        let reader = DataReader::CreateDataReader(&stream)?;
        let mut bytes = Vec::with_capacity(size);
        while bytes.len() < size {
            let got = reader.LoadAsync((size - bytes.len()) as u32)?.get()? as usize;
            if got == 0 { break; }
            let mut chunk = vec![0u8; got];
            reader.ReadBytes(&mut chunk)?;
            bytes.extend_from_slice(&chunk);
        }
        if bytes.len() < size { return Ok(ArtRead::NotReady("short read")) }

        // Trust the bytes first, then Windows' label, then guess PNG.
        let mime = super::sniff_mime(&bytes).unwrap_or_else(|| {
            match stream.ContentType().map(|m| m.to_string()).unwrap_or_default().as_str() {
                "image/jpeg" | "image/jpg" => "image/jpeg",
                _ => "image/png",
            }
        });
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(ArtRead::Got { url: format!("data:{mime};base64,{b64}"), bytes: size, mime })
    }

    /// `position_ms` counts from the song's start; Windows wants an absolute time in ticks
    /// (StartTime is almost always 0, but add it to be safe).
    pub fn seek(position_ms: i64) -> std::result::Result<(), String> {
        let s = session().map_err(|_| "Player unavailable")?.ok_or("No active player")?;
        let start = s
            .GetTimelineProperties()
            .and_then(|t| t.StartTime())
            .map(|t| t.Duration)
            .unwrap_or(0);
        let ticks = start + position_ms * TICKS_PER_MS;
        match s.TryChangePlaybackPositionAsync(ticks).and_then(|op| op.get()) {
            Ok(true) => Ok(()),
            _ => Err("This player can't jump".into()),
        }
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
    use super::{ArtRead, MediaState};
    pub type Result<T> = std::result::Result<T, String>;
    pub fn read() -> Result<Option<MediaState>> { Ok(None) }
    pub fn read_art(_: &MediaState) -> Result<ArtRead> { Ok(ArtRead::NotReady("needs Windows")) }
    pub fn control(_action: &str) -> Result<()> { Err("Requires Windows".into()) }
    pub fn seek(_position_ms: i64) -> Result<()> { Err("Requires Windows".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_retry_schedule() {
        let first: Vec<u64> = (0..7).map(art_try_at).collect();
        assert_eq!(first, [0, 150, 400, 900, 1800, 2800, 3800]);
        assert_eq!(art_try_at(13), 10_800); // last once-a-second try
        assert_eq!(art_try_at(14), 20_800); // then every 10 s
        assert_eq!(art_try_at(15), 30_800);
        assert!((0..40).all(|n| art_try_at(n) < art_try_at(n + 1)));
    }

    #[test]
    fn mime_from_bytes() {
        assert_eq!(sniff_mime(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(sniff_mime(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff_mime(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff_mime(b"hello"), None);
    }
}
