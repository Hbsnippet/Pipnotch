//! Settings → Agents → Codex → "Approve in Codex": one click to get Pipnotch's hooks trusted.
//!
//! Why this exists: Codex silently SKIPS hooks until you approve them once in Codex's own
//! "Hooks need review" screen (codex-rs/tui/src/startup_hooks_review.rs: "Review hooks /
//! Trust all and continue / Continue without trusting"). That screen lives in the Codex
//! TERMINAL app. The Codex desktop app (Microsoft Store) has no public link to a hooks page
//! (its only link is codex://threads/new), and its own codex.exe sits in the locked
//! WindowsApps folder. So:
//!   1. `codex` already on PATH (npm / winget / install script)? → open it in a console.
//!   2. Otherwise, only after the user clicks "Download": fetch the OFFICIAL Windows build
//!      from github.com/openai/codex releases (latest), check its SHA-256 against the digest
//!      GitHub publishes for that file, unpack it into Pipnotch's own app-data folder, and open
//!      it in a console.
//!
//! Either way Codex shows its own review screen and the USER approves. Pipnotch never writes
//! `trusted_hash` itself: that would skip Codex's safety check.
//! The console starts in the home folder; Codex may also ask to sign in / trust the folder
//! first (its own screens). Settings re-reads trust when its window gets focus again.

use serde::Serialize;
use std::path::{Path, PathBuf};

/// Only files from here are accepted (the asset's URL as GitHub's API reports it).
#[cfg_attr(not(windows), allow(dead_code))]
const RELEASE_URL_PREFIX: &str = "https://github.com/openai/codex/releases/download/";
#[cfg_attr(not(windows), allow(dead_code))]
/// Official Codex releases page (Store build opens it instead of downloading).
#[cfg(windows)]
const PAGE_URL: &str = "https://github.com/openai/codex/releases/latest";
const LATEST_API: &str = "https://api.github.com/repos/openai/codex/releases/latest";

/// What the Settings button learns before downloading (shown as "≈ N MB").
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Offer {
    pub version: String,
    pub size_mb: u64,
    /// Store build: no download by Pipnotch, the button opens OpenAI's page instead.
    pub page: bool,
}

/// Reply to the button: Codex was opened, or a download is needed first.
#[derive(Serialize)]
pub struct Opened {
    pub opened: bool,
    pub download: Option<Offer>,
}

/// One release file, already checked (name, github.com/openai/codex URL, sha256).
#[derive(Debug, PartialEq)]
pub struct Asset {
    pub version: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// "x86_64-pc-windows-msvc" / "aarch64-pc-windows-msvc" for this PC.
fn target() -> String {
    let arch = if std::env::consts::ARCH == "aarch64" { "aarch64" } else { "x86_64" };
    format!("{arch}-pc-windows-msvc")
}

/// Pick the Windows zip from the GitHub "latest release" JSON and check it. The zip is the
/// full package (codex-rs release workflow: `codex-<target>.exe.zip` holds
/// `codex-<target>.exe` + its helper exes at the top level).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn pick_asset(release: &serde_json::Value, target: &str) -> Result<Asset, String> {
    let name = format!("codex-{target}.exe.zip");
    let a = release["assets"]
        .as_array()
        .and_then(|list| list.iter().find(|a| a["name"] == name.as_str()))
        .ok_or_else(|| format!("The latest Codex release has no {name}."))?;
    let url = a["browser_download_url"].as_str().unwrap_or_default();
    if !url.starts_with(RELEASE_URL_PREFIX) || url.contains("..") {
        return Err("That download isn't from github.com/openai/codex, so Pipnotch won't use it.".into());
    }
    let sha = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or_default();
    if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("GitHub didn't give a checksum for the Codex download.".into());
    }
    Ok(Asset {
        version: release["tag_name"].as_str().unwrap_or("latest").trim_start_matches("rust-v").to_string(),
        url: url.to_string(),
        size: a["size"].as_u64().unwrap_or(0),
        sha256: sha.to_ascii_lowercase(),
    })
}

/// SHA-256 of a file as lowercase hex.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Where Pipnotch keeps its own copy: <app local data>\codex-cli\codex-<target>.exe
fn own_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    app.path().app_local_data_dir().map(|d| d.join("codex-cli")).map_err(|e| e.to_string())
}

fn own_exe(dir: &Path) -> PathBuf {
    dir.join(format!("codex-{}.exe", target()))
}

/// The Codex terminal app to open: on PATH first, else anywhere cli_login::find looks
/// (npm folder, registry PATH…), else Pipnotch's downloaded copy.
fn find_cli(app: &tauri::AppHandle) -> Option<Launch> {
    if crate::cli_login::on_path("codex") {
        return Some(Launch::Path);
    }
    if let Some(exe) = crate::cli_login::find("codex") {
        // Only a real .exe can be started directly (Launch::Exe); an off-PATH npm
        // codex.cmd falls through to the downloaded copy.
        if exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
            return Some(Launch::Exe(exe));
        }
    }
    downloaded(app).map(Launch::Exe)
}

/// Pipnotch's own downloaded Codex CLI ("Approve in Codex" → Download), if it's there.
/// Also used by the usage tab's Connect Codex when Codex isn't installed elsewhere.
pub fn downloaded(app: &tauri::AppHandle) -> Option<PathBuf> {
    let exe = own_exe(&own_dir(app).ok()?);
    exe.is_file().then_some(exe)
}

#[cfg_attr(not(windows), allow(dead_code))]
enum Launch {
    /// `codex` on PATH (may be npm's codex.cmd, so it goes through cmd).
    Path,
    Exe(PathBuf),
}

/// Open Codex in a NEW visible console, in the home folder, so its own hooks review shows.
fn launch(how: Launch) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x10;
        let mut cmd = match how {
            Launch::Path => {
                let mut c = std::process::Command::new("cmd");
                c.args(["/c", "codex"]);
                c
            }
            Launch::Exe(exe) => std::process::Command::new(exe),
        };
        cmd.current_dir(crate::usage::home_dir())
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Couldn't open Codex ({e})"))
    }
    #[cfg(not(windows))]
    {
        let _ = how;
        Err("Run `codex` in a terminal and pick “Trust all and continue”.".into())
    }
}

/// Windows' own curl.exe / tar.exe (built into Windows 10 1803+ and 11), by full path so a
/// stray program with the same name elsewhere on PATH is never used.
#[cfg(windows)]
fn sys_tool(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join("System32").join(name)
}

#[cfg(windows)]
fn latest_asset() -> Result<Asset, String> {
    let out = crate::system::quiet_command(&sys_tool("curl.exe").to_string_lossy())
        .args(["-sSfL", "--max-time", "20", "-H", "User-Agent: notchy", "-H", "Accept: application/vnd.github+json", LATEST_API])
        .output()
        .map_err(|e| format!("Couldn't reach GitHub ({e})"))?;
    if !out.status.success() {
        return Err("Couldn't reach GitHub. Check the internet and try again.".into());
    }
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| "GitHub sent something unexpected.".to_string())?;
    pick_asset(&json, &target())
}
#[cfg(not(windows))]
fn latest_asset() -> Result<Asset, String> {
    Err("Only on Windows.".into())
}

/// Download → check SHA-256 → unpack into a fresh folder → swap it into place.
#[cfg(windows)]
fn download(dir: &Path) -> Result<PathBuf, String> {
    // Store build: Store rules don't like apps that download programs, so open OpenAI's
    // official download page in the browser instead (the user installs Codex themselves).
    if crate::msix::packaged() {
        let _ = std::process::Command::new("explorer.exe").arg(PAGE_URL).spawn();
        return Err("Install Codex from the page, then try again".into()); // must fit on one row of the tab
    }
    let a = latest_asset()?;
    let parent = dir.parent().ok_or("No app-data folder")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let zip = parent.join("codex-cli-download.zip");
    let fresh = parent.join("codex-cli-new");
    let _ = std::fs::remove_dir_all(&fresh);
    let ok = crate::system::quiet_command(&sys_tool("curl.exe").to_string_lossy())
        .args(["-sSfL", "--max-time", "900", "-H", "User-Agent: notchy", "-o"])
        .arg(&zip)
        .arg(&a.url)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let result = (|| {
        if !ok {
            return Err("The download didn't finish. Try again.".to_string());
        }
        if sha256_file(&zip)? != a.sha256 {
            return Err("The download didn't match OpenAI's checksum, so Pipnotch deleted it.".into());
        }
        std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
        let unpacked = crate::system::quiet_command(&sys_tool("tar.exe").to_string_lossy())
            .arg("-xf")
            .arg(&zip)
            .arg("-C")
            .arg(&fresh)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !unpacked || !own_exe(&fresh).is_file() {
            return Err("Couldn't unpack the Codex download.".into());
        }
        let _ = std::fs::remove_dir_all(dir);
        std::fs::rename(&fresh, dir).map_err(|e| e.to_string())?;
        Ok(own_exe(dir))
    })();
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::remove_dir_all(&fresh);
    result
}
#[cfg(not(windows))]
fn download(_dir: &Path) -> Result<PathBuf, String> {
    Err("Only on Windows.".into())
}

/// Size of the official Codex download (Settings button + usage tab's Connect).
pub fn latest_offer() -> Result<Offer, String> {
    if crate::msix::packaged() {
        return Ok(Offer { version: String::new(), size_mb: 0, page: true });
    }
    latest_asset().map(|a| Offer { version: a.version, size_mb: a.size.div_ceil(1_000_000), page: false })
}

/// Usage tab, Connect Codex with no Codex on this PC: "How big is the download?" (button
/// "Download · N MB"). Nothing is fetched yet.
#[tauri::command]
pub async fn codex_offer() -> Result<Offer, String> {
    tauri::async_runtime::spawn_blocking(latest_offer).await.map_err(|e| e.to_string())?
}

/// Usage tab's "Download · N MB" (only after the size was shown): fetch the official Codex
/// into Pipnotch's own folder, then its normal browser sign-in (`codex login`).
/// Emits `cli-download` {who:"codex", pct:-1} while it downloads. Returns "browser".
#[tauri::command]
pub async fn codex_download(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::Emitter;
    tauri::async_runtime::spawn_blocking(move || {
        let _ = app.emit("cli-download", serde_json::json!({ "who": "codex", "pct": -1 }));
        let exe = download(&own_dir(&app)?)?;
        crate::codex_login::connect_with(app, &exe)?;
        Ok("browser".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Button "Approve in Codex": open Codex if we have it, else say how big the download is.
#[tauri::command]
pub async fn codex_trust_open(app: tauri::AppHandle) -> Result<Opened, String> {
    tauri::async_runtime::spawn_blocking(move || match find_cli(&app) {
        Some(how) => launch(how).map(|_| Opened { opened: true, download: None }),
        None => latest_offer().map(|o| Opened { opened: false, download: Some(o) }),
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Button "Download": only after the user agreed to the size shown above.
#[tauri::command]
pub async fn codex_cli_download(app: tauri::AppHandle) -> Result<Opened, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let exe = download(&own_dir(&app)?)?;
        launch(Launch::Exe(exe)).map(|_| Opened { opened: true, download: None })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release(url: &str, digest: &str) -> serde_json::Value {
        json!({ "tag_name": "rust-v0.200.0", "assets": [
            { "name": "codex-x86_64-pc-windows-msvc.exe", "browser_download_url": "x", "size": 1, "digest": "sha256:00" },
            { "name": "codex-x86_64-pc-windows-msvc.exe.zip", "browser_download_url": url, "size": 123_400_000, "digest": digest },
        ]})
    }

    #[test]
    fn codex_setup_picks_only_checked_github_zip() {
        let good = format!("sha256:{}", "AB".repeat(32));
        let url = "https://github.com/openai/codex/releases/download/rust-v0.200.0/codex-x86_64-pc-windows-msvc.exe.zip";
        let a = pick_asset(&release(url, &good), "x86_64-pc-windows-msvc").unwrap();
        assert_eq!(a.version, "0.200.0");
        assert_eq!(a.sha256, "ab".repeat(32));
        assert_eq!(a.size, 123_400_000);
        // Another host or repo, or a missing checksum: refused.
        assert!(pick_asset(&release("https://evil.example/codex.zip", &good), "x86_64-pc-windows-msvc").is_err());
        assert!(pick_asset(&release("https://github.com/someone/codex/releases/download/x.zip", &good), "x86_64-pc-windows-msvc").is_err());
        assert!(pick_asset(&release(url, ""), "x86_64-pc-windows-msvc").is_err());
        assert!(pick_asset(&release(url, &good), "aarch64-pc-windows-msvc").is_err());
    }

    #[test]
    fn codex_setup_sha256_of_file() {
        let p = std::env::temp_dir().join("notchy-sha-test.txt");
        std::fs::write(&p, b"abc").unwrap();
        assert_eq!(sha256_file(&p).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let _ = std::fs::remove_file(&p);
    }
}
