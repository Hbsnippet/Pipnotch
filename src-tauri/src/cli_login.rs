//! Sign in through your NORMAL browser, by running the tool's own login command.
//!
//! Used by both Connect buttons in the AI usage tab:
//! - Claude: `claude auth login --claudeai` (Claude Code) → writes `.credentials.json`
//! - Codex:  `codex login`                             → writes `auth.json`
//!
//! The command opens your default browser (so "Continue with Google" works: Google only
//! refuses sign-in inside app windows). Notchy never sees your password or browser
//! cookies: the tool saves its own login file, and we just watch that file's "last
//! changed" time. When it changes we fetch the live limits and tell the notch.
//!
//! Why `find` and not just "claude": a GUI app like Notchy often can't see the tool on
//! PATH (installed after Notchy started, the native installer's ~/.local/bin, npm's
//! %APPDATA%\npm, or only the copy inside VS Code / the Claude app). Before this, Notchy
//! thought "not installed" and opened a window instead of the browser (the Windows 10 bug).
//!
//! Every Connect ends in a clear state: `account-connected` (worked) or
//! `account-connect-failed` {who, text} (the console closed / failed / timed out), so the
//! usage tab can say what to do next with a button.
//!
//! CPU: nothing runs until you click Connect. Then one tiny check every 2 s, for at most
//! 10 minutes, and it stops as soon as the login file changes or the console closes.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Emitter};

/// How long we wait for you to finish signing in the browser.
const WAIT_SECS: u64 = 600;
const TICK_SECS: u64 = 2;

/// Is it on Notchy's own PATH (so it can be started by name)? Uses `where` / `which`,
/// which also finds npm's `codex.cmd` / `claude.cmd`.
pub fn on_path(exe: &str) -> bool {
    #[cfg(windows)]
    let finder = "where";
    #[cfg(not(windows))]
    let finder = "which";
    crate::system::quiet_command(finder).arg(exe).output().map(|o| o.status.success()).unwrap_or(false)
}

/// Full path of the tool ("claude" / "codex"), or None. Looks in this order: Notchy's own
/// PATH, then the user + system PATH saved in the registry (newer than ours if the tool
/// was installed after Notchy started), then the usual install folders.
pub fn find(exe: &str) -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(registry_path());
    let spots = Spots {
        home: env("USERPROFILE").or_else(|| env("HOME")).unwrap_or_default(),
        appdata: env("APPDATA"),
        local: env("LOCALAPPDATA"),
    };
    candidates(exe, &dirs, &spots).into_iter().find(|p| p.is_file())
}

/// Folders we look in besides PATH.
pub struct Spots {
    pub home: PathBuf,
    pub appdata: Option<PathBuf>,  // %APPDATA% (Roaming)
    pub local: Option<PathBuf>,    // %LOCALAPPDATA%
}

/// Every place the tool could be, best first (only names; the caller checks they exist).
/// Pure (no disk reads except listing extension folders), so the test can use a temp dir.
pub fn candidates(exe: &str, path_dirs: &[PathBuf], s: &Spots) -> Vec<PathBuf> {
    // Windows: real .exe first, then npm's .cmd shim. Elsewhere: the plain name.
    let names: Vec<String> = if cfg!(windows) {
        vec![format!("{exe}.exe"), format!("{exe}.cmd")]
    } else {
        vec![exe.to_string()]
    };
    let mut dirs: Vec<PathBuf> = path_dirs.to_vec();
    let h = &s.home;
    dirs.push(h.join(".local").join("bin")); // Claude Code's native installer
    if let Some(a) = &s.appdata {
        dirs.push(a.join("npm")); // npm i -g
    }
    if let Some(l) = &s.local {
        dirs.push(l.join("Microsoft").join("WinGet").join("Links")); // winget
        dirs.push(l.join("pnpm")); // pnpm add -g
    }
    dirs.push(h.join(".claude").join("local")); // older "claude migrate-installer" copy
    dirs.push(h.join("scoop").join("shims"));
    dirs.push(h.join(".bun").join("bin"));
    dirs.push(h.join(".npm-global").join("bin"));
    let mut out: Vec<PathBuf> =
        dirs.iter().flat_map(|d| names.iter().map(move |n| d.join(n))).collect();
    // The copy the Claude DESKTOP app keeps for its Code tab (not on PATH). Location is our
    // best guess, not documented: a "claude-code\<version>\claude.exe" folder in the app's
    // data, either %APPDATA%\Claude or, for the Microsoft Store version, inside its package
    // (%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude). Newest version first.
    if exe == "claude" {
        let mut app_dirs = Vec::new();
        if let Some(a) = &s.appdata {
            app_dirs.push(a.join("Claude"));
        }
        if let Some(l) = &s.local {
            for p in newest_dirs(&l.join("Packages"), "Claude_") {
                app_dirs.push(p.join("LocalCache").join("Roaming").join("Claude"));
            }
        }
        for d in app_dirs {
            for v in newest_dirs(&d.join("claude-code"), "") {
                for n in &names {
                    out.push(v.join(n));
                }
            }
        }
    }
    // Last: the copy that comes inside an editor extension (VS Code, Cursor, Windsurf).
    // Same real Claude Code program, just not on PATH. Newest extension version first.
    if exe == "claude" {
        for ed in [".vscode", ".vscode-insiders", ".cursor", ".windsurf"] {
            let mut found = newest_dirs(&h.join(ed).join("extensions"), "anthropic.claude-code-");
            for d in found.drain(..) {
                for n in &names {
                    out.push(d.join("resources").join("native-binary").join(n));
                }
            }
        }
    }
    out
}

/// Sub-folders of `dir` whose name starts with `prefix`, newest first.
fn newest_dirs(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<(SystemTime, PathBuf)> = rd
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH), e.path()))
        .collect();
    v.sort_by_key(|e| std::cmp::Reverse(e.0));
    v.into_iter().map(|(_, p)| p).collect()
}

/// The user and system PATH as saved in the registry right now (Windows only). A tool
/// installed after Notchy started is on this PATH but not on Notchy's own copy.
fn registry_path() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let keys = [
            r"HKCU\Environment",
            r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
        ];
        let mut out = Vec::new();
        for k in keys {
            let Ok(o) = crate::system::quiet_command("reg").args(["query", k, "/v", "Path"]).output()
            else {
                continue;
            };
            let text = String::from_utf8_lossy(&o.stdout);
            out.extend(parse_reg_path(&text, |v| std::env::var(v).ok()));
        }
        out
    }
    #[cfg(not(windows))]
    Vec::new()
}

/// `reg query … /v Path` output → folders, with %VARS% filled in. Line looks like:
/// "    Path    REG_EXPAND_SZ    %USERPROFILE%\.local\bin;C:\x".
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_reg_path(text: &str, var: impl Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    let Some(line) = text.lines().find(|l| l.trim_start().to_ascii_lowercase().starts_with("path ")) else {
        return Vec::new();
    };
    let Some(i) = line.find("REG_") else { return Vec::new() };
    let rest = &line[i..];
    let value = rest.split_once(char::is_whitespace).map(|(_, v)| v.trim()).unwrap_or("");
    value
        .split(';')
        .map(|d| expand(d.trim(), &var))
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// "%LOCALAPPDATA%\x" → "C:\Users\me\AppData\Local\x". Unknown %VARS% stay as they are.
fn expand(s: &str, var: &impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('%') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        match after.find('%') {
            Some(b) => {
                let name = &after[..b];
                match var(name) {
                    Some(v) => out.push_str(&v),
                    None => out.push_str(&rest[a..a + b + 2]),
                }
                rest = &after[b + 1..];
            }
            None => {
                out.push_str(&rest[a..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// The console's command line for cmd.exe (Windows). The tool's full path is quoted
/// (user names can have spaces); `/s` makes cmd drop only the outer quotes. If the tool
/// FAILS, the window stays open with a hint ("pause") and exits with 1 so Notchy knows.
/// `title` and `args` are fixed strings from our code, never user text.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn console_line(title: &str, exe: &Path, args: &str) -> String {
    format!(
        "/s /c \"title {title} & \"{}\" {args} || (echo. & echo Sign-in did not finish: see the message above. \
         & echo If it says unknown command, update the tool first. & pause & exit /b 1)\"",
        exe.display()
    )
}

/// Run `exe args` in its own NEW visible console window (not hidden, not behind a cmd
/// "start"), so you can read it, and it can show a link + "paste code" if the browser
/// didn't open. Returns the running console so `watch` knows when it closes.
fn spawn_console(title: &str, exe: &Path, args: &str) -> std::io::Result<std::process::Child> {
    // PATH for the tool = ours + the registry's + the tool's own folder. npm's claude.cmd
    // needs `node`, which may also be missing from Notchy's (older) PATH.
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(registry_path());
    if let Some(p) = exe.parent() {
        dirs.push(p.to_path_buf());
    }
    let path = std::env::join_paths(dirs).unwrap_or_default();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        std::process::Command::new("cmd")
            .env("PATH", path)
            .creation_flags(CREATE_NEW_CONSOLE)
            .raw_arg(console_line(title, exe, args))
            .spawn()
    }
    #[cfg(not(windows))]
    {
        let _ = title;
        std::process::Command::new(exe).env("PATH", path).args(args.split_whitespace()).spawn()
    }
}

/// Start a sign-in: run the tool's login in a console and watch its login `file`.
/// `check` runs once the file changed (fetch live limits; true = live).
/// Err = the console couldn't even start (shown on the button).
pub fn start(
    app: AppHandle,
    who: &'static str,
    title: &str,
    exe: &Path,
    args: &str,
    file: PathBuf,
    check: impl Fn() -> bool + Send + 'static,
) -> Result<(), String> {
    let before = changed_at(&file);
    let child = spawn_console(title, exe, args).map_err(|e| format!("Couldn't start the sign-in ({e})"))?;
    watch(app, who, file, before, child, check);
    Ok(())
}

/// The file's "last changed" time, or None if it doesn't exist yet.
pub fn changed_at(path: &PathBuf) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// True once the login file is new or different from `before`.
pub fn file_changed(before: Option<SystemTime>, now: Option<SystemTime>) -> bool {
    now.is_some() && now != before
}

/// Why a sign-in didn't work, in plain words (shown in the usage tab + notch).
/// `exited` = the console closed: Some(true) normally, Some(false) with an error; None = timed out.
pub fn fail_text(tool: &str, exited: Option<bool>) -> String {
    match exited {
        Some(true) => format!("The {tool} sign-in window closed before you finished"),
        Some(false) => format!("{tool} sign-in failed: the black window says why"),
        None => "Sign-in timed out (10 min)".into(),
    }
}

/// Watch `file` on a background thread. When it changes (the tool saved a fresh login),
/// call `check`, then emit `claude-limits` + `account-connected` {who, ok}. If the console
/// closes first (or 10 minutes pass), emit `account-connect-failed` {who, text} instead.
/// `before` = the file's time BEFORE the login started (so an old login doesn't count).
fn watch(
    app: AppHandle,
    who: &'static str,
    file: PathBuf,
    before: Option<SystemTime>,
    mut child: std::process::Child,
    check: impl Fn() -> bool + Send + 'static,
) {
    let tool = if who == "codex" { "Codex" } else { "Claude Code" };
    std::thread::spawn(move || {
        let mut exited: Option<bool> = None;
        for _ in 0..(WAIT_SECS / TICK_SECS) {
            std::thread::sleep(Duration::from_secs(TICK_SECS));
            if file_changed(before, changed_at(&file)) {
                // The tool may still be writing: give it a moment before reading.
                std::thread::sleep(Duration::from_millis(500));
                let ok = check();
                emit_connected(&app, who, ok);
                return;
            }
            // Console closed on the last tick and still no login file: it didn't work.
            // (We wait one extra tick so a login saved just before closing still counts.)
            if exited.is_some() {
                emit_failed(&app, who, &fail_text(tool, exited));
                return;
            }
            if let Ok(Some(st)) = child.try_wait() {
                exited = Some(st.success());
            }
        }
        emit_failed(&app, who, &fail_text(tool, None));
    });
}

/// Same "connected" message for every way of signing in (also the in-app Claude window).
pub fn emit_connected(app: &AppHandle, who: &str, ok: bool) {
    let _ = app.emit("claude-limits", ());
    let _ = app.emit("account-connected", serde_json::json!({ "who": who, "ok": ok }));
}

/// A sign-in didn't work: the usage tab shows `text` with a "Try again" button.
pub fn emit_failed(app: &AppHandle, who: &str, text: &str) {
    let _ = app.emit("account-connect-failed", serde_json::json!({ "who": who, "text": text }));
}

/// Open a web page in the default browser. Windows: explorer hands https links to the
/// default browser (works the same on Windows 10 and 11).
pub fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(url).spawn();
    r.map(|_| ()).map_err(|e| format!("Couldn't open the browser ({e})"))
}

/// "Open Claude app" / "Open Codex app" (no command-line tool on this PC, the usual case
/// for Microsoft Store installs). Opens the desktop app so you can sign in there, then
/// re-checks its login every 3 s for up to 5 minutes (Notchy reads the app's own login:
/// claude_desktop.rs cookie / Codex's ~/.codex/auth.json). Ends with `account-connected`
/// or `account-connect-failed`, like the console sign-in.
/// `open` = false: don't open anything, only re-check (after "quit the Claude app once").
/// Returns "app" (desktop app opened), "browser" (no app found: the website opened), "check".
#[tauri::command]
pub async fn app_login(app: AppHandle, who: String, open: bool) -> Result<String, String> {
    let who: &'static str = if who == "codex" { "codex" } else { "claude" };
    let how = if open { open_desktop_app(who)? } else { "check".to_string() };
    std::thread::spawn(move || {
        for _ in 0..100 {
            std::thread::sleep(Duration::from_secs(3));
            if app_login_ok(who) {
                emit_connected(&app, who, true);
                return;
            }
        }
        let text = if who == "codex" {
            "Couldn't read the Codex app login yet: sign in there, then Check again"
        } else {
            "Couldn't read the Claude app login: quit the app once (tray → Quit), then Check again"
        };
        emit_failed(&app, who, text);
    });
    Ok(how)
}

/// Is the account live now? Clears the usual 2/10-minute wait so this really asks.
fn app_login_ok(who: &str) -> bool {
    let home = crate::usage::home_dir();
    let now = crate::usage::now();
    if who == "codex" {
        crate::codex_login::force_soon();
        crate::codex_login::refresh(&home, now);
        crate::codex_login::status() == "live"
    } else {
        crate::claude_login::force_soon();
        let got = crate::claude_login::refresh(&crate::usage::claude_dir(&home), now);
        matches!(got, crate::claude_login::Login::Ok | crate::claude_login::Login::Desktop)
    }
}

/// Start the Claude / Codex desktop app. Windows: ask the Start menu for its app id
/// (Get-StartApps finds Store AND normal installs, Windows 10 and 11), open it through
/// shell:AppsFolder. Not found → the website in the default browser.
fn open_desktop_app(who: &str) -> Result<String, String> {
    let (name, site) = if who == "codex" { ("Codex", "https://chatgpt.com/codex") } else { ("Claude", "https://claude.ai") };
    #[cfg(windows)]
    {
        let q = format!(
            "(Get-StartApps | Where-Object {{ $_.Name -eq '{name}' }} | Select-Object -First 1).AppID"
        );
        let id = crate::system::quiet_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &q])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if app_id_ok(&id) {
            let r = std::process::Command::new("explorer").arg(format!("shell:AppsFolder\\{id}")).spawn();
            if r.is_ok() {
                return Ok("app".into());
            }
        }
    }
    let _ = name;
    open_in_browser(site)?;
    Ok("browser".into())
}

/// A Start-menu app id we're willing to hand to explorer: letters, digits and . _ - ! \ { }
/// (Store ids look like "Claude_pzs8sxrjxfjjc!Claude"; classic ones are like "com.x.y").
#[cfg_attr(not(windows), allow(dead_code))]
fn app_id_ok(id: &str) -> bool {
    !id.is_empty()
        && id.len() < 200
        && id.chars().all(|c| c.is_ascii_alphanumeric() || "._-!\\{}".contains(c))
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

    #[test]
    fn cli_login_finds_tool_off_path() {
        // Not on PATH, but in the native installer's ~/.local/bin → found there.
        let home = std::env::temp_dir().join(format!("notchy-find-{}", std::process::id()));
        let bin = home.join(".local").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let name = if cfg!(windows) { "claude.exe" } else { "claude" };
        std::fs::write(bin.join(name), "x").unwrap();
        let spots = Spots { home: home.clone(), appdata: None, local: None };
        let got = candidates("claude", &[], &spots).into_iter().find(|p| p.is_file());
        assert_eq!(got, Some(bin.join(name)));
        // Copy inside a VS Code extension (no other install) → found too.
        std::fs::remove_file(bin.join(name)).unwrap();
        let ext = home.join(".vscode/extensions/anthropic.claude-code-2.1.0-win32-x64/resources/native-binary");
        std::fs::create_dir_all(&ext).unwrap();
        std::fs::write(ext.join(name), "x").unwrap();
        let got = candidates("claude", &[], &spots).into_iter().find(|p| p.is_file());
        assert_eq!(got, Some(ext.join(name)));
        // PATH wins over the usual folders; Codex never looks in Claude's extension.
        assert_eq!(candidates("claude", &[PathBuf::from("/p")], &spots)[0], PathBuf::from("/p").join(name));
        assert!(!candidates("codex", &[], &spots).iter().any(|p| p.starts_with(&ext)));
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn cli_login_desktop_app_copy() {
        // Store install: the Code tab's own claude.exe inside the app's package folder.
        let root = std::env::temp_dir().join(format!("notchy-desk-{}", std::process::id()));
        let local = root.join("Local");
        let v = local.join("Packages/Claude_pzs8sxrjxfjjc/LocalCache/Roaming/Claude/claude-code/2.1.0");
        std::fs::create_dir_all(&v).unwrap();
        let name = if cfg!(windows) { "claude.exe" } else { "claude" };
        std::fs::write(v.join(name), "x").unwrap();
        let spots = Spots { home: root.join("home"), appdata: None, local: Some(local) };
        let got = candidates("claude", &[], &spots).into_iter().find(|p| p.is_file());
        assert_eq!(got, Some(v.join(name)));
        std::fs::remove_dir_all(&root).ok();
        assert!(app_id_ok("Claude_pzs8sxrjxfjjc!Claude"));
        assert!(!app_id_ok("x\" & calc"));
        assert!(!app_id_ok(""));
    }

    #[test]
    fn cli_login_registry_path() {
        let out = "\r\nHKEY_CURRENT_USER\\Environment\r\n    Path    REG_EXPAND_SZ    %USERPROFILE%\\.local\\bin;C:\\Tools;;%NOPE%\\x\r\n\r\n";
        let got = parse_reg_path(out, |v| (v == "USERPROFILE").then(|| "C:\\Users\\A B".to_string()));
        let want: Vec<PathBuf> =
            ["C:\\Users\\A B\\.local\\bin", "C:\\Tools", "%NOPE%\\x"].iter().map(PathBuf::from).collect();
        assert_eq!(got, want);
        assert!(parse_reg_path("ERROR: not found", |_| None).is_empty());
    }

    #[test]
    fn cli_login_console_line() {
        // Path with a space stays one quoted piece; failure keeps the window open.
        let l = console_line("Connect Claude", Path::new("C:\\Users\\A B\\.local\\bin\\claude.exe"), "auth login --claudeai");
        assert!(l.starts_with("/s /c \"title Connect Claude & \"C:\\Users\\A B\\.local\\bin\\claude.exe\" auth login --claudeai || ("));
        assert!(l.ends_with("pause & exit /b 1)\""));
        assert_eq!(fail_text("Codex", None), "Sign-in timed out (10 min)");
    }
}
