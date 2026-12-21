// Codex CLI hook setup, done for the user (the Codex twin of claude_hooks.rs).
//
// Codex has hooks like Claude Code, but they can only RUN A COMMAND (no "send to this URL"
// type). So each hook is a tiny curl command that forwards the JSON Codex gives it (stdin)
// to Notchy, and prints Notchy's reply (stdout) back to Codex:
//   PermissionRequest -> 127.0.0.1:47821/codex/permission  (waits for Allow/Deny in the notch)
//   Stop              -> 127.0.0.1:47821/codex/stop        ("Codex · Finished" pop-up)
//   SessionStart, UserPromptSubmit, PreToolUse, PostToolUse -> /codex/event (live Agents tab:
//                        prompt, current step; answered at once, never blocks or decides)
// File: %USERPROFILE%\.codex\hooks.json (or $CODEX_HOME\hooks.json).
//
// If Notchy isn't running, curl fails, and Codex treats a failed hook as "no answer":
// it just asks in the terminal as usual. Nothing breaks.
//
// Codex only runs a new hook after the user approves it once in its "review hooks"
// screen. We never approve it for the user (that's Codex's own safety check).
//
// Same safety rules as claude_hooks.rs: only ADD our entries, skip if already there,
// never touch a broken file, back up before the first change.

use serde_json::json;
use std::path::{Path, PathBuf};

use crate::claude_hooks::{curl_command, has_our_hook, load_json, save_json};

/// (event, Notchy path, timeout seconds). 600 s = how long an approval may wait.
/// Without the four /codex/event ones the Agents tab only learned about Codex when it asked
/// for permission or finished (nothing at all with "Approve for me" on).
const HOOKS: [(&str, &str, u32); 6] = [
    ("PermissionRequest", "/codex/permission", 600),
    ("Stop", "/codex/stop", crate::claude_hooks::STOP_TIMEOUT), // may wait for your reply (reply.rs)
    ("SessionStart", "/codex/event", 5),
    ("UserPromptSubmit", "/codex/event", 5),
    ("PreToolUse", "/codex/event", 5),
    ("PostToolUse", "/codex/event", 5),
];

/// Run at app start (on its own thread). Only if Codex is installed (its folder exists):
/// we don't create a .codex folder on PCs without Codex.
pub fn install() {
    let dir = codex_dir();
    if !dir.is_dir() {
        return;
    }
    let file = dir.join("hooks.json");
    match install_into(&file) {
        Ok(true) => eprintln!("notchy: added Codex hooks to {}", file.display()),
        Ok(false) => {}
        Err(e) => eprintln!("notchy: couldn't add Codex hooks ({}): {e}", file.display()),
    }
}

/// Run by `--unhook-all` (uninstaller) and the Settings → "AI agents" switch: take our
/// curl entries back out of hooks.json (the user's own hooks stay). Ok(true) = changed.
pub fn uninstall() -> Result<bool, String> {
    uninstall_from(&codex_dir().join("hooks.json"))
}

pub fn uninstall_from(file: &Path) -> Result<bool, String> {
    if !file.exists() {
        return Ok(false);
    }
    let (mut root, existed) = load_json(file)?;
    let Some(obj) = root.as_object_mut() else { return Ok(false) };
    let changed = crate::claude_hooks::remove_our_hooks(obj, "command");
    if changed {
        save_json(file, &root, existed)?;
    }
    Ok(changed)
}

/// Codex's folder exists (= Codex is on this PC).
pub fn present() -> bool {
    codex_dir().is_dir()
}

fn codex_dir() -> PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::usage::home_dir().join(".codex"))
}

/// Returns Ok(true) if the file was changed.
pub fn install_into(file: &Path) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("hooks.json isn't a JSON object, left alone")?;
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or("\"hooks\" isn't an object, left alone")?;

    let mut changed = false;
    for (event, path, timeout) in HOOKS {
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        let Some(list) = list.as_array_mut() else { continue }; // odd shape: don't touch
        // No "matcher" = every tool. "commandWindows" is used instead of "command" on Windows.
        let want = json!({
            "type": "command",
            "command": curl_command(path, timeout, false),
            "commandWindows": curl_command(path, timeout, true),
            "timeout": timeout + 5,
        });
        if list.iter().any(|e| has_our_hook(e, "command")) {
            // Already there: bring OUR entry up to date (older versions gave Stop 5 s).
            // Codex then asks you once to trust the changed hook again.
            for h in list.iter_mut().filter_map(|e| e["hooks"].as_array_mut()).flatten() {
                let ours = h["command"].as_str().is_some_and(|c| c.contains(crate::claude_hooks::PORT_MARK));
                if ours && *h != want {
                    *h = want.clone();
                    changed = true;
                }
            }
            continue;
        }
        list.push(json!({ "hooks": [want] }));
        changed = true;
    }
    if changed {
        save_json(file, &root, existed)?;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notchy-codex-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("hooks.json")
    }

    #[test]
    fn codex_install_then_uninstall_gives_original() {
        for (i, original) in [r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#, "{}"].iter().enumerate() {
            let f = tmp(&format!("undo{i}"));
            std::fs::write(&f, original).unwrap();
            assert_eq!(install_into(&f), Ok(true));
            assert_eq!(uninstall_from(&f), Ok(true));
            let back: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            assert_eq!(back, serde_json::from_str::<Value>(original).unwrap());
        }
    }

    #[test]
    fn codex_hooks_added_once_and_keep_users() {
        let f = tmp("keep");
        let original = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#;
        std::fs::write(&f, original).unwrap();
        assert_eq!(install_into(&f), Ok(true));
        assert_eq!(install_into(&f), Ok(false)); // second run: nothing to do
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "beep"); // theirs kept
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2);
        let p = &v["hooks"]["PermissionRequest"][0]["hooks"][0];
        assert!(p["commandWindows"].as_str().unwrap().starts_with("curl.exe "));
        assert!(p["command"].as_str().unwrap().ends_with("/codex/permission"));
        // live Agents feed: quick, non-blocking
        for ev in ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse"] {
            let h = &v["hooks"][ev][0]["hooks"][0];
            assert!(h["command"].as_str().unwrap().ends_with("/codex/event"), "{ev}");
            assert_eq!(h["timeout"], 10);
        }
        let backup = std::fs::read_to_string(f.with_extension("json.notchy-backup")).unwrap();
        assert_eq!(backup, original);
    }

    #[test]
    fn codex_old_stop_hook_upgraded() {
        let f = tmp("upgrade");
        let old = json!({ "hooks": { "Stop": [{ "hooks": [{ "type": "command",
            "command": curl_command("/codex/stop", 5, false), "commandWindows": curl_command("/codex/stop", 5, true), "timeout": 10 }] }] } });
        std::fs::write(&f, old.to_string()).unwrap();
        assert_eq!(install_into(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let stop = &v["hooks"]["Stop"];
        assert_eq!(stop.as_array().unwrap().len(), 1); // replaced, not doubled
        assert!(stop[0]["hooks"][0]["commandWindows"].as_str().unwrap().contains("-m 90 "));
        assert_eq!(stop[0]["hooks"][0]["timeout"], 95);
        assert_eq!(install_into(&f), Ok(false));
    }

    #[test]
    fn codex_broken_file_left_alone() {
        let f = tmp("broken");
        std::fs::write(&f, "{ oops").unwrap();
        assert!(install_into(&f).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
    }
}
