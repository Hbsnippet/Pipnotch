//! Connect for PCs WITHOUT a command-line tool (e.g. Windows 10 with only the Claude app
//! from the Microsoft Store). The browser sign-in needs the tool's own `login`, so after the
//! user clicks "Download" (size shown first) Notchy fetches the OFFICIAL tool and runs it:
//!
//! Claude: Anthropic's own release bucket — the same files the official installer
//!   (claude.ai/install.ps1) downloads. Layout (checked against the live bucket 2026-12):
//!     <base>/stable                         → "2.1.352" (plain text)
//!     <base>/<ver>/manifest.json            → platforms["win32-x64"] = {binary, checksum, size}
//!     <base>/<ver>/<platform>/claude.exe    → the program (SHA-256 = checksum)
//!   Stored as <app local data>\claude-cli\claude.exe (%LOCALAPPDATA%\<app id>\claude-cli).
//!   Then `claude.exe auth login --claudeai` runs in a visible console (cli_login.rs) →
//!   your normal browser → ~/.claude/.credentials.json → "Connected ✓".
//! Codex: the official GitHub release (codex_setup.rs, already used for "Approve in Codex").
//!
//! Notchy never does the OAuth itself: it only starts the vendor's own tool.
//! Commands: `cli_offer` {who} (size, no download), `cli_download` {who} (download → check →
//! start the sign-in). Progress: event `cli-download` {who, pct} (pct = -1 when unknown).

use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// Official Anthropic hosts, tried in order. The first is what install.ps1 redirects to
/// today; the second is the storage bucket the same files live in (Claude Code itself
/// names it). Nothing else is ever downloaded from.
const BASES: [&str; 2] = [
    "https://downloads.claude.ai/claude-code-releases",
    "https://storage.googleapis.com/claude-code-dist-86c565f3-f756-42ad-8dfa-d59b1c096819/claude-code-releases",
];

/// One checked download: exact URL under an official base + expected SHA-256 + size.
#[derive(Debug, PartialEq, Clone)]
pub struct Asset {
    pub version: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// What the Download button shows before anything is fetched ("≈ N MB"); same type as Codex.
pub use crate::codex_setup::Offer;

/// Manifest key for this PC ("win32-x64", "win32-arm64"; Linux/macOS only for tests here).
fn platform() -> String {
    let arch = if std::env::consts::ARCH == "aarch64" { "arm64" } else { "x64" };
    let os = match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        _ => "linux",
    };
    format!("{os}-{arch}")
}

/// The `stable` file's text → a version we're willing to put in a URL ("2.1.352").
pub fn parse_version(text: &str) -> Result<String, String> {
    let v = text.trim();
    let ok = !v.is_empty()
        && v.len() < 40
        && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && v.starts_with(|c: char| c.is_ascii_digit())
        && !v.contains("..");
    if ok { Ok(v.to_string()) } else { Err("Anthropic's download server sent an unexpected version.".into()) }
}

/// Pick this platform's file from manifest.json and check it. `base` must be one of BASES.
pub fn pick(manifest: &serde_json::Value, base: &str, version: &str, platform: &str) -> Result<Asset, String> {
    if !BASES.contains(&base) {
        return Err("Not an official Anthropic download address.".into());
    }
    let version = parse_version(version)?;
    if manifest["version"].as_str() != Some(version.as_str()) {
        return Err("The download list is for another version.".into());
    }
    let p = &manifest["platforms"][platform];
    let binary = p["binary"].as_str().unwrap_or_default();
    // Only the plain program names the installer uses (no folders, no tricks).
    if binary != "claude.exe" && binary != "claude" {
        return Err(format!("No Claude download for {platform}."));
    }
    let sha = p["checksum"].as_str().unwrap_or_default();
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("The download list has no checksum, so Notchy won't use it.".into());
    }
    let size = p["size"].as_u64().unwrap_or(0);
    Ok(Asset {
        url: format!("{base}/{version}/{platform}/{binary}"),
        version,
        size,
        sha256: sha.to_ascii_lowercase(),
    })
}

/// curl: Windows' own (System32, Windows 10 1803+), elsewhere the system one.
fn curl() -> String {
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        root.join("System32").join("curl.exe").to_string_lossy().into_owned()
    }
    #[cfg(not(windows))]
    {
        "curl".into()
    }
}

/// GET a small text file (version / manifest). HTTPS only, no redirects to other hosts.
fn get_text(url: &str) -> Result<String, String> {
    let out = crate::system::quiet_command(&curl())
        .args(["-sSf", "--proto", "=https", "--max-time", "20", "-H", "User-Agent: notchy", url])
        .output()
        .map_err(|e| format!("Couldn't start the download ({e})"))?;
    if !out.status.success() {
        return Err("Couldn't reach Anthropic's download server. Check the internet and try again.".into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Newest stable Claude for this PC, from the first official host that answers.
fn latest() -> Result<Asset, String> {
    let mut err = String::new();
    for base in BASES {
        let r = (|| {
            let v = parse_version(&get_text(&format!("{base}/stable"))?)?;
            let m: serde_json::Value = serde_json::from_str(&get_text(&format!("{base}/{v}/manifest.json"))?)
                .map_err(|_| "Anthropic's download list looked wrong.".to_string())?;
            pick(&m, base, &v, &platform())
        })();
        match r {
            Ok(a) => return Ok(a),
            Err(e) => err = e,
        }
    }
    Err(err)
}

/// <app local data>/claude-cli
fn own_dir(app: &AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    app.path().app_local_data_dir().map(|d| d.join("claude-cli")).map_err(|e| e.to_string())
}

fn exe_name() -> &'static str {
    if cfg!(windows) { "claude.exe" } else { "claude" }
}

/// Notchy's downloaded Claude, if it's there (claude_connect uses it before offering a download).
pub fn downloaded(app: &AppHandle) -> Option<PathBuf> {
    let exe = own_dir(app).ok()?.join(exe_name());
    exe.is_file().then_some(exe)
}

/// Download `a` into `dir` (→ dir/claude[.exe]): a temp file next to it, SHA-256 checked,
/// then renamed into place. `progress(pct)` is called about once a second.
pub fn fetch(a: &Asset, dir: &Path, progress: impl Fn(i64)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let part = dir.join("claude-download.part");
    let _ = std::fs::remove_file(&part);
    let mut child = crate::system::quiet_command(&curl())
        .args(["-sSfL", "--proto", "=https", "--retry", "2", "--max-time", "3600", "-H", "User-Agent: notchy", "-o"])
        .arg(&part)
        .arg(&a.url)
        .spawn()
        .map_err(|e| format!("Couldn't start the download ({e})"))?;
    let status = loop {
        if let Ok(Some(st)) = child.try_wait() {
            break st;
        }
        let got = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        progress((got * 100).checked_div(a.size).map_or(-1, |p| p.min(99) as i64));
        std::thread::sleep(Duration::from_millis(1000));
    };
    let result = (|| {
        if !status.success() {
            return Err("The download didn't finish. Try again.".to_string());
        }
        if crate::codex_setup::sha256_file(&part)? != a.sha256 {
            return Err("The download didn't match Anthropic's checksum, so Notchy deleted it.".into());
        }
        let exe = dir.join(exe_name());
        let _ = std::fs::remove_file(&exe);
        std::fs::rename(&part, &exe).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755));
        }
        Ok(exe)
    })();
    let _ = std::fs::remove_file(&part);
    progress(100);
    result
}

fn emit_progress(app: &AppHandle, who: &str, pct: i64) {
    let _ = app.emit("cli-download", serde_json::json!({ "who": who, "pct": pct }));
}

/// "How big is the download?" — no file is fetched yet. Claude: Anthropic's manifest;
/// Codex: GitHub's latest release.
#[tauri::command]
pub async fn cli_offer(who: String) -> Result<Offer, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if who == "codex" {
            crate::codex_setup::latest_offer()
        } else {
            latest().map(|a| Offer { version: a.version, size_mb: a.size.div_ceil(1_000_000) })
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The Download button (only after the size was shown): fetch the official tool, check
/// it, then start its browser sign-in exactly like when it was already installed.
/// Returns "browser". Progress comes as `cli-download` events.
#[tauri::command]
pub async fn cli_download(app: AppHandle, who: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if who == "codex" {
            emit_progress(&app, "codex", -1);
            let exe = crate::codex_setup::download_own(&app)?;
            crate::codex_login::connect_with(app, &exe)?;
        } else {
            let a = latest()?;
            let dir = own_dir(&app)?;
            let exe = fetch(&a, &dir, |pct| emit_progress(&app, "claude", pct))?;
            crate::claude_connect::connect_with_claude_code(app, &exe)?;
        }
        Ok("browser".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Shape copied from the real 2.1.352 manifest.json (trimmed).
    fn manifest() -> serde_json::Value {
        json!({ "version": "2.1.352", "platforms": {
            "win32-x64": { "binary": "claude.exe",
                "checksum": "4302CBD6697CFA9E0D91C268092968C0B1B0B4E4A3865000D87E0D8C8381A7E7", "size": 321807008u64 },
            "win32-arm64": { "binary": "..\\evil.exe", "checksum": "00", "size": 1 },
            "linux-x64": { "binary": "claude", "checksum": "", "size": 1 },
        }})
    }

    #[test]
    fn claude_setup_picks_checked_official_file() {
        let a = pick(&manifest(), BASES[1], "2.1.352", "win32-x64").unwrap();
        assert_eq!(a.url, format!("{}/2.1.352/win32-x64/claude.exe", BASES[1]));
        assert_eq!(a.sha256, "4302cbd6697cfa9e0d91c268092968c0b1b0b4e4a3865000d87e0d8c8381a7e7");
        assert_eq!(a.size.div_ceil(1_000_000), 322);
        // Odd binary name, missing checksum, unknown platform, other host, other version: refused.
        assert!(pick(&manifest(), BASES[0], "2.1.352", "win32-arm64").is_err());
        assert!(pick(&manifest(), BASES[0], "2.1.352", "linux-x64").is_err());
        assert!(pick(&manifest(), BASES[0], "2.1.352", "darwin-x64").is_err());
        assert!(pick(&manifest(), "https://evil.example/claude-code-releases", "2.1.352", "win32-x64").is_err());
        assert!(pick(&manifest(), BASES[0], "2.1.353", "win32-x64").is_err());
    }

    #[test]
    fn claude_setup_version_text() {
        assert_eq!(parse_version("2.1.352\n").unwrap(), "2.1.352");
        assert!(parse_version("").is_err());
        assert!(parse_version("../x").is_err());
        assert!(parse_version("<html>").is_err());
        assert!(parse_version("2.1/../../x").is_err());
    }

    /// Real download of the official file for THIS platform (≈ 320 MB) + checksum + run
    /// `--version`. Run by hand: `cargo test --lib claude_setup_download_for_real -- --ignored`.
    #[test]
    #[ignore]
    fn claude_setup_download_for_real() {
        let a = latest().unwrap();
        let dir = std::env::temp_dir().join("notchy-claude-cli-test");
        let exe = fetch(&a, &dir, |_| {}).unwrap();
        let out = std::process::Command::new(&exe).arg("--version").output().unwrap();
        let v = String::from_utf8_lossy(&out.stdout).to_string();
        println!("{} → {v}", a.url);
        assert!(v.contains(&a.version));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
