//! Lyrics for the song that's playing (v0.12), from LRCLIB (lrclib.net): a free,
//! open lyrics database with TIME-SYNCED lyrics ("[01:02.50] line"), no account.
//! Sends only the song title, artist, album and length (setting "Lyrics", default on).
//! The page (main.js) caches the answer per song and picks the line for the position.

use crate::claude_login::curl;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize, Default)]
pub struct Lyrics {
    /// LRC text with [mm:ss.xx] times, if the song has synced lyrics.
    pub synced: Option<String>,
    /// Plain text (no times) when there are no synced ones.
    pub plain: Option<String>,
}

/// Percent-encode for a URL query (also makes it safe inside the curl config line).
fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn get(url: &str) -> Option<Value> {
    let (code, body) = curl(&format!(
        "url = \"{url}\"\nheader = \"User-Agent: Notchy (desktop notch app)\"\nheader = \"Accept: application/json\"\n"
    ))?;
    if code != 200 {
        return None;
    }
    serde_json::from_str(&body).ok()
}

fn pick(v: &Value) -> Lyrics {
    let s = |k: &str| v[k].as_str().filter(|t| !t.trim().is_empty()).map(String::from);
    Lyrics { synced: s("syncedLyrics"), plain: s("plainLyrics") }
}

/// Clean the title a bit: music apps add " - Remastered 2011", "(Official Video)"...
pub fn clean_title(t: &str) -> String {
    let mut s = t.to_string();
    for cut in [" (Official", " [Official", " - Remaster", " (Remaster", " (Lyric", " [Lyric", " (Audio", " (Music Video"] {
        if let Some(i) = s.find(cut) {
            s.truncate(i);
        }
    }
    s.trim().to_string()
}

#[tauri::command]
pub async fn lyrics_get(title: String, artist: String, album: String, duration_s: u32) -> Lyrics {
    tauri::async_runtime::spawn_blocking(move || {
        let title = clean_title(&title);
        if title.is_empty() {
            return Lyrics::default();
        }
        // 1. Exact match (title + artist + album + length).
        let mut url = format!(
            "https://lrclib.net/api/get?track_name={}&artist_name={}",
            enc(&title),
            enc(&artist)
        );
        if !album.is_empty() {
            url += &format!("&album_name={}", enc(&album));
        }
        if duration_s > 0 {
            url += &format!("&duration={duration_s}");
        }
        if let Some(v) = get(&url) {
            let l = pick(&v);
            if l.synced.is_some() || l.plain.is_some() {
                return l;
            }
        }
        // 2. Search, prefer a result with synced lyrics and a similar length.
        let url = format!("https://lrclib.net/api/search?track_name={}&artist_name={}", enc(&title), enc(&artist));
        let Some(Value::Array(list)) = get(&url) else { return Lyrics::default() };
        let close = |v: &&Value| {
            duration_s == 0 || v["duration"].as_f64().is_some_and(|d| (d - duration_s as f64).abs() < 4.0)
        };
        let best = list
            .iter()
            .filter(close)
            .find(|v| v["syncedLyrics"].is_string())
            .or_else(|| list.iter().find(|v| v["syncedLyrics"].is_string()))
            .or_else(|| list.first());
        best.map(pick).unwrap_or_default()
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lyrics_helpers() {
        assert_eq!(enc("Kid LAROI & J. Bieber"), "Kid%20LAROI%20%26%20J.%20Bieber");
        assert_eq!(clean_title("Hey Jude - Remastered 2015"), "Hey Jude");
        assert_eq!(clean_title("STAY (Official Video)"), "STAY");
    }
}
