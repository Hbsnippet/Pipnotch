//! Optional fallback for web players which only publish a browser icon.
use crate::{claude_login::curl, lyrics, media, settings};
use base64::Engine;
use serde_json::Value;

#[tauri::command]
pub async fn cover_search(app: tauri::AppHandle, track_id: String) -> Option<String> {
    let prefs = settings::get_settings(app.clone());
    if !prefs.show_music || !prefs.cover_search {
        return None;
    }
    let song = media::get_media(app)?;
    if song.track_id != track_id || song.artist.is_empty() {
        return None;
    }
    tauri::async_runtime::spawn_blocking(move || lookup(&song))
        .await
        .ok()?
}

fn normalized(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn matches(song: &media::MediaState, item: &Value) -> bool {
    let title = normalized(
        item["trackName"]
            .as_str()
            .unwrap_or("")
            .split(" (")
            .next()
            .unwrap_or(""),
    );
    let artist = normalized(item["artistName"].as_str().unwrap_or(""));
    let close = item["trackTimeMillis"]
        .as_i64()
        .is_some_and(|ms| song.duration_ms > 0 && song.duration_ms.abs_diff(ms) <= 12000);
    lyrics::guesses(&song.title, &song.artist)
        .iter()
        .any(|(name, by)| {
            // A music video often adds a movie name after a separator.
            // Never treat an arbitrary prefix as a complete track name.
            let name = normalized(name.split(" - ").next().unwrap_or(name));
            let by = normalized(by);
            !title.is_empty()
                && name == title
                && (close || (!by.is_empty() && (artist == by || artist.starts_with(&by))))
        })
}

fn lookup(song: &media::MediaState) -> Option<String> {
    let (name, by) = lyrics::guesses(&song.title, &song.artist)
        .into_iter()
        .next()?;
    // YouTube often credits the label instead of the singer. Search by
    // name when a duration is available to disambiguate the results.
    let term = if song.duration_ms > 0 {
        lyrics::enc(name.split(" - ").next().unwrap_or(&name))
    } else {
        lyrics::enc(&format!("{name} {by}"))
    };
    let (200, body) = curl(&format!(
        "url = \"https://itunes.apple.com/search?entity=song&limit=12&term={term}\"\n"
    ))?
    else {
        return None;
    };
    let results: Value = serde_json::from_str(&body).ok()?;
    let item = results["results"]
        .as_array()?
        .iter()
        .find(|item| matches(song, item))?;
    let url = item["artworkUrl100"]
        .as_str()?
        .replace("100x100bb", "300x300bb");
    let (host, _) = url.strip_prefix("https://")?.split_once('/')?;
    if !host.ends_with(".mzstatic.com")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b))
    {
        return None;
    }
    let mut cmd = std::process::Command::new("curl.exe");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let output = cmd
        .args([
            "-q",
            "-fsS",
            "--max-time",
            "6",
            "--max-filesize",
            "1048576",
            "-g",
            "--",
            &url,
        ])
        .output()
        .ok()?;
    if !output.status.success() || !output.stdout.starts_with(&[0xff, 0xd8]) {
        return None;
    }
    Some(format!(
        "data:image/jpeg;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(output.stdout)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn label_channel_can_match_movie_soundtrack() {
        let song = media::MediaState {
            title: "Baatein Ye Kabhi Na - Khamoshiyan | Video".into(),
            artist: "Sony Music India".into(),
            duration_ms: 301000,
            ..Default::default()
        };
        assert!(matches(
            &song,
            &serde_json::json!({"trackName":"Baatein Ye Kabhi Na (From Khamoshiyan)", "trackTimeMillis":300000})
        ));
    }

    #[test]
    fn rejects_unrelated_covers() {
        let song = media::MediaState {
            title: "Midnight Drive (Official Video)".into(),
            artist: "Studio".into(),
            duration_ms: 201000,
            ..Default::default()
        };
        assert!(matches(
            &song,
            &serde_json::json!({"trackName":"Midnight Drive", "trackTimeMillis":200000})
        ));
        assert!(!matches(
            &song,
            &serde_json::json!({"trackName":"Midnight", "trackTimeMillis":200000})
        ));
        assert!(!matches(
            &song,
            &serde_json::json!({"trackName":"Midnight Drive", "artistName":"Other"})
        ));
    }
}
