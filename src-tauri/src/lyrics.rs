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
pub(crate) fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn pick(v: &Value) -> Lyrics {
    let s = |k: &str| v[k].as_str().filter(|t| !t.trim().is_empty()).map(String::from);
    Lyrics { synced: s("syncedLyrics"), plain: s("plainLyrics") }
}

/// Clean the title: music apps and YouTube add " - Remastered 2011", "(Official Video)",
/// "[4K]", "| Movie name", "ft. Someone"... lrclib only knows the plain song name.
pub fn clean_title(t: &str) -> String {
    let mut s = t.to_string();
    // Cut at the first of these (case-insensitive); what follows is never the song name.
    let lower = s.to_ascii_lowercase();
    let cuts = [" (official", " [official", " - remaster", " (remaster", " (lyric", " [lyric",
        " (audio", " [audio", " (music video", " (video", " [video", " (visualizer", " (live",
        " | ", " (feat", " [feat", " feat.", " ft.", " (ft", " [ft", " (prod", " [prod"];
    if let Some(i) = cuts.iter().filter_map(|c| lower.find(c)).min() {
        s.truncate(i);
    }
    // Drop any [bracket] bits left ("[4K]", "[HD]").
    while let (Some(a), Some(b)) = (s.find('['), s.find(']')) {
        if b <= a { break; }
        s.replace_range(a..=b, "");
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(|c| c == '-' || c == ' ').to_string()
}

/// Clean the artist: YouTube channels are "Artist - Topic", "ArtistVEVO", "Artist Official".
pub fn clean_artist(a: &str) -> String {
    let mut s = a.trim().to_string();
    for end in [" - Topic", "VEVO", " Official", " official"] {
        if let Some(x) = s.strip_suffix(end) {
            s = x.trim().to_string();
        }
    }
    s
}

/// The (song, artist) pairs worth asking about, best guess first. A YouTube video is
/// often titled "Artist - Song", with the channel as the "artist", so try that split too.
pub fn guesses(title: &str, artist: &str) -> Vec<(String, String)> {
    let artist = clean_artist(artist);
    let t = clean_title(title); // "Hey Jude - Remastered 2015" → "Hey Jude" (no split then)
    let mut out = Vec::new();
    if !t.is_empty() {
        out.push((t.clone(), artist.clone()));
    }
    if let Some((left, right)) = t.split_once(" - ") {
        let (song, by) = (clean_title(right), clean_title(left));
        if !song.is_empty() && !by.is_empty() {
            // Left side is the channel's artist ("The Weeknd" vs "TheWeeknd")? Then the
            // split is almost surely right: ask it first.
            let squash = |s: &str| s.to_lowercase().replace(' ', "");
            let first = artist.is_empty() || squash(&by).contains(&squash(&artist))
                || squash(&artist).contains(&squash(&by));
            out.insert(if first { 0 } else { out.len() }, (song.clone(), by));
            if !artist.is_empty() {
                out.push((song, artist));
            }
        }
    }
    out.dedup();
    out
}

/// %TEMP%\notchy-lyrics-debug.txt: what was looked up and what lrclib said (no secrets),
/// so the owner can send it when a song shows no lyrics.
fn note(line: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("notchy-lyrics-debug.txt");
    if std::fs::metadata(&path).map(|m| m.len() > 65536).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {line}", crate::usage::now());
    }
}

/// One lrclib request; logs the HTTP code. None = network/server problem or not found.
fn ask(what: &str, url: &str) -> Option<Value> {
    let r = curl(&format!(
        "url = \"{url}\"\nheader = \"User-Agent: Notchy (desktop notch app)\"\nheader = \"Accept: application/json\"\n"
    ));
    match &r {
        Some((code, _)) => note(&format!("  {what}: HTTP {code}")),
        None => note(&format!("  {what}: no answer (offline, or curl missing?)")),
    }
    let (code, body) = r?;
    if code != 200 {
        return None;
    }
    serde_json::from_str(&body).ok()
}

/// From a search result list: synced lyrics with about the right length first, then any
/// synced, then plain text.
fn best_of(list: &[Value], duration_s: u32) -> Option<Lyrics> {
    let close = |v: &&Value| {
        duration_s == 0 || v["duration"].as_f64().is_some_and(|d| (d - duration_s as f64).abs() < 4.0)
    };
    let synced = |v: &&Value| v["syncedLyrics"].as_str().is_some_and(|t| !t.trim().is_empty());
    list.iter()
        .filter(close)
        .find(synced)
        .or_else(|| list.iter().find(synced))
        .or_else(|| list.first())
        .map(pick)
}

#[tauri::command]
pub async fn lyrics_get(title: String, artist: String, album: String, duration_s: u32) -> Lyrics {
    tauri::async_runtime::spawn_blocking(move || {
        note(&format!("song: \"{title}\" by \"{artist}\" ({duration_s} s)"));
        let mut plain: Option<Lyrics> = None;
        // Keep a plain-text answer in case nothing synced turns up; stop at the first synced.
        let mut take = |l: Lyrics| -> Option<Lyrics> {
            if l.synced.is_some() {
                return Some(l);
            }
            if plain.is_none() && l.plain.is_some() {
                plain = Some(l);
            }
            None
        };
        for (song, who) in guesses(&title, &artist).into_iter().take(3) {
            // 1. Exact match (song + artist + length; lrclib allows ±2 s).
            let mut url = format!("https://lrclib.net/api/get?track_name={}&artist_name={}", enc(&song), enc(&who));
            if !album.is_empty() {
                url += &format!("&album_name={}", enc(&album));
            }
            if duration_s > 0 {
                url += &format!("&duration={duration_s}");
            }
            if let Some(v) = ask(&format!("exact \"{song}\" / \"{who}\""), &url) {
                if let Some(l) = take(pick(&v)) {
                    note("  -> synced lyrics found");
                    return l;
                }
            }
            // 2. Search by song + artist.
            let url = format!("https://lrclib.net/api/search?track_name={}&artist_name={}", enc(&song), enc(&who));
            if let Some(Value::Array(list)) = ask("search song+artist", &url) {
                if let Some(l) = best_of(&list, duration_s).and_then(&mut take) {
                    note("  -> synced lyrics found");
                    return l;
                }
            }
        }
        // 3. Free-text search ("artist song"), for titles we couldn't split.
        let words = format!("{} {}", clean_artist(&artist), clean_title(&title));
        let url = format!("https://lrclib.net/api/search?q={}", enc(words.trim()));
        if let Some(Value::Array(list)) = ask("search words", &url) {
            if let Some(l) = best_of(&list, duration_s).and_then(&mut take) {
                note("  -> synced lyrics found");
                return l;
            }
        }
        note(if plain.is_some() { "  -> only plain lyrics (no times), not shown" } else { "  -> nothing found" });
        plain.unwrap_or_default()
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
        assert_eq!(clean_title("Blinding Lights [4K] | Live"), "Blinding Lights");
        assert_eq!(clean_title("Peaches ft. Daniel Caesar"), "Peaches");
        assert_eq!(clean_artist("TheWeekndVEVO"), "TheWeeknd");
        assert_eq!(clean_artist("Daft Punk - Topic"), "Daft Punk");
        // YouTube: "Artist - Song (Official Video)" from a channel.
        let g = guesses("The Weeknd - Blinding Lights (Official Video)", "TheWeekndVEVO");
        assert_eq!(g[0], ("Blinding Lights".to_string(), "The Weeknd".to_string()));
        // Spotify: clean title + artist, one guess.
        assert_eq!(guesses("Hey Jude - Remastered 2015", "The Beatles")[0].0, "Hey Jude");
    }
}
