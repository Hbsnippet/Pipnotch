// Google Antigravity hook setup (the Antigravity twin of codex_hooks.rs).
//
// - One global file for the desktop app, the IDE and the `agy` CLI:
//   %USERPROFILE%\.gemini\config\hooks.json, read at Antigravity's START (restart it once).
// - The file maps a hook NAME to its events. Ours is the "notchy" entry:
//     { "notchy": {
//         "PreToolUse": [{ "matcher": "run_command", "hooks": [{ "type": "command", ... }] }],
//         "Stop":       [{ "type": "command", ... }] } }
//   (tool events have a matcher level, lifecycle events like Stop don't).
// - Only "command" hooks: JSON in on stdin (camelCase), JSON out on stdout. There is no
//   permission event, so approvals happen in PreToolUse; we only hook `run_command`.
//
// THE TRAP: PreToolUse is "fail-closed": if the hook exits non-zero, times out or prints
// nothing, the tool is BLOCKED. So no curl (with Pipnotch closed every command would be
// blocked). Instead the hook runs Pipnotch's OWN exe in "hook mode" (`notchy.exe --agy-hook
// pretool`, see `hook_main`): it forwards stdin to the running Pipnotch, prints the
// "carry on as usual" answer itself if Pipnotch isn't running, and always exits 0.
// The NSIS uninstaller runs `notchy.exe --agy-unhook` (windows/hooks.nsh) to remove it.
//
// PreToolUse answers ("decision"): "auto_approve" = run now (notch Allow), "deny" = block,
// "reason" goes to the model (notch Deny), "allow" = Antigravity decides as usual.
// For Stop: {"decision":"stop"} = let the turn end normally.

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::claude_hooks::{load_json, save_json};

/// Our entry's name in hooks.json.
const KEY: &str = "notchy";
/// The approval wait. Pipnotch itself gives up after 300 s (approvals::WAIT_LIMIT).
const PRETOOL_TIMEOUT: u64 = 600;
const STOP_TIMEOUT: u64 = 5;

/// Run at app start (on its own thread). Only if Antigravity is installed: any of its data
/// folders exists (app 2.0, IDE, CLI). We don't create .gemini on PCs without it.
pub fn install() {
    if !present() {
        return;
    }
    let Some(exe) = exe_for_command() else { return };
    let file = hooks_file();
    match install_into(&file, &exe) {
        Ok(true) => eprintln!("notchy: added Antigravity hooks to {} (restart Antigravity)", file.display()),
        Ok(false) => {}
        Err(e) => eprintln!("notchy: couldn't add Antigravity hooks ({}): {e}", file.display()),
    }
}

/// Antigravity is on this PC: any of its data folders exists (app 2.0, IDE, CLI).
pub fn present() -> bool {
    let gemini = crate::usage::home_dir().join(".gemini");
    ["antigravity", "antigravity-ide", "antigravity-cli"].iter().any(|d| gemini.join(d).is_dir())
}

/// Settings switch / `--unhook-all`: remove our entry from hooks.json.
pub fn uninstall() -> Result<bool, String> {
    uninstall_from(&hooks_file())
}

fn hooks_file() -> PathBuf {
    crate::usage::home_dir().join(".gemini").join("config").join("hooks.json")
}

/// The hook command for one event, e.g. `C:\...\notchy.exe --agy-hook pretool`.
/// Store build: `exe` is the safety wrapper notchy-hook.cmd (msix.rs), started through
/// cmd.exe so it runs the same from cmd, PowerShell or directly.
fn command(exe: &str, kind: &str) -> String {
    if exe.trim_matches('"').to_ascii_lowercase().ends_with(".cmd") {
        format!("cmd /d /c {exe} {kind}")
    } else {
        format!("{exe} --agy-hook {kind}")
    }
}

/// What our entry should look like for this exe path.
fn our_entry(exe: &str) -> Value {
    json!({
        "PreToolUse": [{ "matcher": "run_command", "hooks": [{
            "type": "command", "command": command(exe, "pretool"), "timeout": PRETOOL_TIMEOUT,
        }]}],
        "Stop": [{ "type": "command", "command": command(exe, "stop"), "timeout": STOP_TIMEOUT }],
    })
}

/// Returns Ok(true) if the file was changed. Rewrites our entry if it's out of date
/// (e.g. Pipnotch was installed somewhere else); never touches other entries.
pub fn install_into(file: &Path, exe: &str) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("hooks.json isn't a JSON object, left alone")?;
    let want = our_entry(exe);
    if obj.get(KEY) == Some(&want) {
        return Ok(false);
    }
    obj.insert(KEY.into(), want);
    save_json(file, &root, existed)?;
    Ok(true)
}

/// Remove our entry (uninstaller). Returns Ok(true) if the file was changed.
pub fn uninstall_from(file: &Path) -> Result<bool, String> {
    if !file.exists() {
        return Ok(false);
    }
    let (mut root, existed) = load_json(file)?;
    let Some(obj) = root.as_object_mut() else { return Ok(false) };
    if obj.remove(KEY).is_none() {
        return Ok(false);
    }
    save_json(file, &root, existed)?;
    Ok(true)
}

/// This exe's path, written so the hook command works whether Antigravity runs it through
/// cmd, PowerShell or directly. Paths with spaces (e.g. "C:\Users\Jo Smith\...") break the
/// unquoted form, and a quoted path breaks in PowerShell, so on Windows we use the short
/// 8.3 name (C:\Users\JOSMIT~1\...) which has no spaces. Last resort: quotes.
/// Store build (MSIX): the wrapper script instead of the exe, see msix.rs (it keeps
/// Antigravity working even after Pipnotch is uninstalled, which has no uninstall hook).
fn exe_for_command() -> Option<String> {
    let exe = if crate::msix::packaged() {
        crate::msix::agy_wrapper().map_err(|e| eprintln!("notchy: Antigravity wrapper: {e}")).ok()?
    } else {
        std::env::current_exe().ok()?
    };
    let s = exe.to_string_lossy().to_string();
    if !s.contains(' ') {
        return Some(s);
    }
    #[cfg(windows)]
    if let Some(short) = short_path(&exe) {
        if !short.contains(' ') {
            return Some(short);
        }
    }
    Some(format!("\"{s}\""))
}

#[cfg(windows)]
fn short_path(p: &Path) -> Option<String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetShortPathNameW;
    let wide: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf)) } as usize;
    (n > 0 && n < buf.len()).then(|| String::from_utf16_lossy(&buf[..n]))
}

// ---------------------------------------------------------------------------------------
// Command-line modes (checked in main.rs before the app starts).

/// `--agy-hook <pretool|stop>`: called by Antigravity. `--agy-unhook`: called by the
/// uninstaller. Returns Some(exit code) if this was one of ours, None = start the app.
pub fn cli(args: &[String]) -> Option<i32> {
    match args.get(1).map(String::as_str) {
        Some("--agy-hook") => {
            let kind = args.get(2).map(String::as_str).unwrap_or("");
            print!("{}", hook_main(kind));
            let _ = std::io::stdout().flush();
            Some(0) // ALWAYS 0: a non-zero exit would block the tool (see top of file)
        }
        // Older uninstallers ran this; it now does the same as --unhook-all.
        Some("--agy-unhook") | Some("--unhook-all") => {
            crate::agent_setup::unhook_all();
            Some(0)
        }
        _ => None,
    }
}

/// Forward Antigravity's JSON to the running Pipnotch and return the answer to print.
/// Any problem (Pipnotch closed, odd reply) → the "carry on as usual" answer.
fn hook_main(kind: &str) -> String {
    let (path, wait, fallback) = match kind {
        "pretool" => ("/agy/pretool", PRETOOL_TIMEOUT, r#"{"decision":"allow"}"#),
        "stop" => ("/agy/stop", STOP_TIMEOUT, r#"{"decision":"stop"}"#),
        _ => return "{}".into(),
    };
    let mut body = Vec::new();
    let _ = std::io::stdin().take(4_000_000).read_to_end(&mut body);
    answer(post(path, &body, Duration::from_secs(wait)), fallback)
}

/// Pipnotch's reply if it's a real answer (JSON with a "decision"), else the fallback.
fn answer(reply: Option<String>, fallback: &str) -> String {
    match reply {
        Some(r) if serde_json::from_str::<Value>(&r).is_ok_and(|v| v["decision"].is_string()) => r,
        _ => fallback.into(),
    }
}

/// Minimal HTTP POST to 127.0.0.1:47821 (no extra crates). Returns the response body.
pub(crate) fn post(path: &str, body: &[u8], wait: Duration) -> Option<String> {
    use std::net::{SocketAddr, TcpStream};
    let addr: SocketAddr = crate::claude_hooks::PORT_MARK.parse().ok()?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(500)).ok()?;
    s.set_read_timeout(Some(wait)).ok()?;
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n",
        crate::claude_hooks::PORT_MARK,
        body.len()
    );
    s.write_all(head.as_bytes()).ok()?;
    s.write_all(body).ok()?;
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp); // server closes the connection after the reply
    let text = String::from_utf8_lossy(&resp);
    let (status, rest) = text.split_once("\r\n\r\n")?;
    status.starts_with("HTTP/1.1 200").then(|| rest.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notchy-agy-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("hooks.json")
    }

    #[test]
    fn antigravity_store_wrapper_command() {
        // Store build: the wrapper .cmd runs through cmd.exe, plain path or quoted.
        assert_eq!(command(r"C:\U\.gemini\config\notchy-hook.cmd", "pretool"),
            r"cmd /d /c C:\U\.gemini\config\notchy-hook.cmd pretool");
        assert_eq!(command(r#""C:\Jo S\notchy-hook.cmd""#, "stop"), r#"cmd /d /c "C:\Jo S\notchy-hook.cmd" stop"#);
        assert_eq!(command("/a/notchy", "stop"), "/a/notchy --agy-hook stop");
    }

    #[test]
    fn antigravity_hooks_add_update_remove() {
        let f = tmp("keep");
        let original = r#"{"other":{"Stop":[{"type":"command","command":"beep"}]}}"#;
        std::fs::write(&f, original).unwrap();
        assert_eq!(install_into(&f, "/a/notchy"), Ok(true));
        assert_eq!(install_into(&f, "/a/notchy"), Ok(false)); // already there
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["other"]["Stop"][0]["command"], "beep"); // theirs kept
        let pre = &v["notchy"]["PreToolUse"][0];
        assert_eq!(pre["matcher"], "run_command");
        assert_eq!(pre["hooks"][0]["command"], "/a/notchy --agy-hook pretool");
        assert_eq!(v["notchy"]["Stop"][0]["command"], "/a/notchy --agy-hook stop");
        // Pipnotch moved → our entry is updated.
        assert_eq!(install_into(&f, "/b/notchy"), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["notchy"]["Stop"][0]["command"], "/b/notchy --agy-hook stop");
        // Uninstall removes only ours.
        assert_eq!(uninstall_from(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert!(v.get("notchy").is_none());
        assert_eq!(v["other"]["Stop"][0]["command"], "beep");
        let backup = std::fs::read_to_string(f.with_extension("json.notchy-backup")).unwrap();
        assert_eq!(backup, original);
    }

    #[test]
    fn antigravity_broken_file_left_alone() {
        let f = tmp("broken");
        std::fs::write(&f, "{ oops").unwrap();
        assert!(install_into(&f, "/a/notchy").is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
    }

    #[test]
    fn antigravity_hook_without_notchy_says_carry_on() {
        let allow = r#"{"decision":"allow"}"#;
        assert_eq!(answer(None, allow), allow); // Pipnotch not running
        assert_eq!(answer(Some(String::new()), allow), allow); // empty reply
        assert_eq!(answer(Some("<html>".into()), allow), allow); // something else on the port
        let yes = r#"{"decision":"auto_approve"}"#;
        assert_eq!(answer(Some(yes.into()), allow), yes);
        assert_eq!(cli(&["x".into(), "--agy-hook".into(), "nope".into()]), Some(0));
        assert_eq!(cli(&["x".into()]), None);
    }
}
