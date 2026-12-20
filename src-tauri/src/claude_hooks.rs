// Claude Code hook setup, done for the user: at every start Notchy adds its 3 hooks
// (approvals, "Claude needs you", "Claude finished") to Claude Code's user settings:
//   %USERPROFILE%\.claude\settings.json   (or $CLAUDE_CONFIG_DIR\settings.json)
//
// Safety rules:
// - Only ADD our entries; everything else in the file stays exactly as it was.
// - Skip a hook that's already there (url points at 127.0.0.1:47821), so later starts
//   change nothing.
// - If the file isn't valid JSON (mid-edit or broken), don't touch it.
// - Before the first change, copy the original to settings.json.notchy-backup.
// - Write to a temp file then rename, so a crash can't leave half a file.
// Claude Code reads hooks when a session starts: open sessions need a restart.
//
// Also the status line: Claude Code gives its status line command the REAL plan limits
// (Pro/Max). Ours forwards that JSON to 127.0.0.1:47821/statusline with curl and prints
// Notchy's reply ("Opus · 5h 23% · week 41%"). A user's OWN status line is never replaced.

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub(crate) const PORT_MARK: &str = "127.0.0.1:47821";

/// A curl command that POSTs its stdin to Notchy and prints the reply (also used by
/// codex_hooks.rs). curl.exe, not "curl": in PowerShell "curl" is a different command.
/// "@-" = send stdin as the body; quoted so PowerShell doesn't read "@" as splatting.
/// -m = give up after this many seconds. No -f: an empty reply is fine ("no decision").
pub(crate) fn curl_command(path: &str, timeout: u32, windows: bool) -> String {
    let curl = if windows { "curl.exe" } else { "curl" };
    format!("{curl} -s -m {timeout} --data-binary \"@-\" http://{PORT_MARK}{path}")
}

/// Run at app start (on its own thread). Errors only go to the log.
pub fn install() {
    let file = settings_file();
    match install_into(&file) {
        Ok(true) => eprintln!("notchy: added approval hooks to {}", file.display()),
        Ok(false) => {}
        Err(e) => eprintln!("notchy: couldn't add Claude hooks ({}): {e}", file.display()),
    }
}

fn settings_file() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::usage::home_dir().join(".claude"))
        .join("settings.json")
}

/// The hooks Notchy needs: (event, matcher, path, timeout in seconds).
/// Same as hooks/claude-settings.json in the repo. 600 s = how long a prompt may wait.
/// The last five only feed the live Agents tab (agents.rs): Notchy answers them at once
/// with an empty body, so they never slow Claude down or change what it does.
const HOOKS: [(&str, Option<&str>, &str, u32); 8] = [
    ("PermissionRequest", Some("*"), "/permission", 600),
    ("Notification", None, "/notify", 5),
    // 120 s: the Stop hook may wait while you type a reply in the notch (reply.rs holds
    // it 4 s normally, up to 110 s while the reply box has focus).
    ("Stop", None, "/stop", 120),
    ("SessionStart", None, "/event", 5),
    ("UserPromptSubmit", None, "/event", 5),
    ("PreToolUse", Some("*"), "/event", 5),
    ("PostToolUse", Some("*"), "/event", 5),
    ("SessionEnd", None, "/event", 5),
];

/// Returns Ok(true) if the file was changed.
pub fn install_into(file: &Path) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("settings isn't a JSON object, left alone")?;

    let mut changed = false;
    if !obj.contains_key("statusLine") {
        let command = curl_command("/statusline", 2, cfg!(windows));
        obj.insert("statusLine".into(), json!({ "type": "command", "command": command }));
        changed = true;
    }
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or("\"hooks\" isn't an object, left alone")?;
    for (event, matcher, path, timeout) in HOOKS {
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        let Some(list) = list.as_array_mut() else { continue }; // odd shape: don't touch
        if list.iter().any(|e| has_our_hook(e, "url")) {
            // Already there. Upgrade: only RAISE the timeout of Notchy's own hook (older
            // installs had Stop at 5 s); never lower it or touch anyone else's hooks.
            for h in list.iter_mut().filter_map(|e| e["hooks"].as_array_mut()).flatten() {
                let ours = h["url"].as_str().is_some_and(|u| u.contains(PORT_MARK) && u.ends_with(path));
                if ours && h["timeout"].as_u64().is_some_and(|t| t < u64::from(timeout)) {
                    h["timeout"] = json!(timeout);
                    changed = true;
                }
            }
            continue;
        }
        let mut entry = Map::new();
        if let Some(m) = matcher {
            entry.insert("matcher".into(), json!(m));
        }
        entry.insert(
            "hooks".into(),
            json!([{ "type": "http", "url": format!("http://{PORT_MARK}{path}"), "timeout": timeout }]),
        );
        list.push(Value::Object(entry));
        changed = true;
    }
    if !changed {
        return Ok(false);
    }
    save_json(file, &root, existed)?;
    Ok(true)
}

/// Read a JSON settings file. Missing or empty = `{}`. Broken JSON = error (left alone).
/// Also used by codex_hooks.rs. Returns (json, did the file exist).
pub(crate) fn load_json(file: &Path) -> Result<(Value, bool), String> {
    let existed = file.exists();
    let root: Value = if existed {
        let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        if text.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str(&text).map_err(|e| format!("not valid JSON, left alone: {e}"))?
        }
    } else {
        json!({})
    };
    Ok((root, existed))
}

/// Save safely: first-time backup (`<name>.json.notchy-backup`), then temp file + rename.
pub(crate) fn save_json(file: &Path, root: &Value, existed: bool) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let backup = file.with_extension("json.notchy-backup");
    if existed && !backup.exists() {
        std::fs::copy(file, &backup).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(root).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.notchy-tmp");
    std::fs::write(&tmp, text + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())?;
    Ok(())
}

/// One entry of an event's list: { matcher?, hooks: [ {type, url|command, …} ] }.
/// Ours = its `key` field ("url" for Claude, "command" for Codex) points at Notchy.
pub(crate) fn has_our_hook(entry: &Value, key: &str) -> bool {
    entry["hooks"].as_array().is_some_and(|hs| {
        hs.iter().any(|h| h[key].as_str().is_some_and(|u| u.contains(PORT_MARK)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("notchy-hooks-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("settings.json")
    }

    #[test]
    fn hooks_added_to_missing_file_once() {
        let f = tmp("missing");
        assert_eq!(install_into(&f), Ok(true));
        assert_eq!(install_into(&f), Ok(false)); // second run: nothing to do
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["hooks"]["PermissionRequest"][0]["hooks"][0]["timeout"], 600);
        assert!(v["hooks"]["Stop"][0]["hooks"][0]["url"].as_str().unwrap().ends_with("/stop"));
        assert!(v["hooks"]["PreToolUse"][0]["hooks"][0]["url"].as_str().unwrap().ends_with("/event"));
        assert!(v["statusLine"]["command"].as_str().unwrap().contains("/statusline"));
    }

    #[test]
    fn hooks_keep_user_settings_and_backup() {
        let f = tmp("keep");
        let original = r#"{"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#;
        std::fs::write(&f, original).unwrap();
        assert_eq!(install_into(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["model"], "opus");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "beep"); // theirs kept
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2); // ours added
        assert_eq!(v["statusLine"]["type"], "command");
        let backup = std::fs::read_to_string(f.with_extension("json.notchy-backup")).unwrap();
        assert_eq!(backup, original);
    }

    #[test]
    fn hooks_raise_old_stop_timeout_only() {
        let f = tmp("raise");
        // An older Notchy install (Stop at 5 s) plus someone else's Stop hook.
        let old = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep","timeout":5}]},
            {"hooks":[{"type":"http","url":"http://127.0.0.1:47821/stop","timeout":5}]}]}}"#;
        std::fs::write(&f, old).unwrap();
        assert!(install_into(&f).unwrap());
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["timeout"], 5); // theirs untouched
        assert_eq!(v["hooks"]["Stop"][1]["hooks"][0]["timeout"], 120); // ours raised
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2); // nothing added twice
        assert!(!install_into(&f).unwrap()); // second run: nothing to do
    }

    #[test]
    fn hooks_keep_users_own_status_line() {
        let f = tmp("status");
        std::fs::write(&f, r#"{"statusLine":{"type":"command","command":"mine.sh"}}"#).unwrap();
        assert_eq!(install_into(&f), Ok(true)); // hooks added...
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["statusLine"]["command"], "mine.sh"); // ...their status line kept
    }

    #[test]
    fn hooks_broken_file_left_alone() {
        let f = tmp("broken");
        std::fs::write(&f, "{ oops").unwrap();
        assert!(install_into(&f).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
    }
}
