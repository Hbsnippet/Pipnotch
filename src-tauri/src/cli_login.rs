//! Sign in through your NORMAL browser, by running the tool's own login command.
//!
//! Used by both Connect buttons in the AI usage tab:
//! - Claude: `claude auth login` (Claude Code) → writes `.credentials.json`
//! - Codex:  `codex login`                     → writes `auth.json`
//!
//! The command opens your default browser (so "Continue with Google" works: Google only
//! refuses sign-in inside app windows). Notchy never sees your password or browser
//! cookies: the tool saves its own login file, and we just watch that file's "last
//! changed" time. When it changes we fetch the live limits and tell the notch.
//!
//! CPU: nothing runs until you click Connect. Then one tiny file check every 2 s, for at
//! most 10 minutes, and it stops as soon as the login file changes.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter};

/// How long we wait for you to finish signing in the browser.
const WAIT_SECS: u64 = 600;
const TICK_SECS: u64 = 2;

/// Is this command-line tool installed (on PATH)? e.g. "claude" or "codex".
/// On Windows npm installs `claude.cmd` / `codex.cmd`, which `where` also finds.
pub fn installed(exe: &str) -> bool {
    #[cfg(windows)]
    let finder = "where";
    #[cfg(not(windows))]
    let finder = "which";
    crate::system::quiet_command(finder)
        .arg(exe)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Run a login command in its own visible console window, so you can see what the tool
/// says (and it can show a link if the browser didn't open). The console closes itself
/// when the command works; if it FAILS it stays open ("pause") so you can read why.
/// `title` = the console's title bar text.
pub fn start_in_console(title: &str, command: &str) -> Result<(), String> {
    #[cfg(windows)]
    let r = crate::system::quiet_command("cmd")
        .args(["/c", "start", title, "cmd", "/c", &format!("{command} || pause")])
        .spawn();
    #[cfg(not(windows))]
    let r = {
        let _ = title;
        std::process::Command::new("sh").args(["-c", command]).spawn()
    };
    r.map(|_| ()).map_err(|e| format!("Couldn't start the sign-in ({e})"))
}

/// The file's "last changed" time, or None if it doesn't exist yet.
pub fn changed_at(path: &PathBuf) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// True once the login file is new or different from `before`.
pub fn file_changed(before: Option<SystemTime>, now: Option<SystemTime>) -> bool {
    now.is_some() && now != before
}

/// Watch `file` on a background thread. When it changes (the tool saved a fresh login),
/// call `check` (fetches the live limits, returns true if they're live), then tell the
/// frontend: `claude-limits` (re-read the tab) and `account-connected` {who, ok}, which
/// shows "Claude connected · live limits on" / "Codex connected · …" in the notch.
/// `before` = the file's time BEFORE the login started (so an old login doesn't count).
pub fn watch(
    app: AppHandle,
    who: &'static str,
    file: PathBuf,
    before: Option<SystemTime>,
    check: impl Fn() -> bool + Send + 'static,
) {
    std::thread::spawn(move || {
        for _ in 0..(WAIT_SECS / TICK_SECS) {
            std::thread::sleep(Duration::from_secs(TICK_SECS));
            if !file_changed(before, changed_at(&file)) {
                continue;
            }
            // The tool may still be writing: give it a moment before reading.
            std::thread::sleep(Duration::from_millis(500));
            let ok = check();
            emit_connected(&app, who, ok);
            return;
        }
    });
}

/// Same "connected" message for every way of signing in (also the in-app Claude window).
pub fn emit_connected(app: &AppHandle, who: &str, ok: bool) {
    let _ = app.emit("claude-limits", ());
    let _ = app.emit("account-connected", serde_json::json!({ "who": who, "ok": ok }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_login_file_change() {
        let t0 = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        let t1 = SystemTime::UNIX_EPOCH + Duration::from_secs(200);
        assert!(!file_changed(None, None)); // still no file
        assert!(file_changed(None, Some(t0))); // first login ever
        assert!(!file_changed(Some(t0), Some(t0))); // old login, untouched
        assert!(file_changed(Some(t0), Some(t1))); // reconnect wrote a new one
    }
}
