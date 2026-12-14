// Claude Code hook setup, done for the user.
//
// Approvals (Allow / Deny in the notch) and the "Claude finished" pop-ups only work if
// Claude Code knows to send its hooks to Notchy. Nobody should have to edit JSON by hand,
// so at every start Notchy adds its 3 hooks to Claude Code's user settings file:
//   %USERPROFILE%\.claude\settings.json   (or $CLAUDE_CONFIG_DIR\settings.json)
//
// Safety rules:
// - Only ADD our entries. Everything else in the file (other hooks, permissions, model…)
//   stays exactly as it was.
// - If our hook is already there (any hook whose url points at 127.0.0.1:47821), skip it.
//   So running this every start changes nothing after the first time.
// - If the file isn't valid JSON (user is mid-edit, or it's broken), don't touch it.
// - Before the first change, copy the original to settings.json.notchy-backup.
// - Write to a temp file then rename, so a crash can't leave half a file.
// Claude Code reads hooks when a session starts: sessions already open need a restart.
//
// Also the status line: Claude Code gives its status line command the user's REAL plan
// limits (5-hour and week %, Pro/Max only). Notchy's command just forwards that JSON to
// 127.0.0.1:47821/statusline with curl (built into Windows 10+ and Git Bash); Notchy
// replies with the text to show ("Opus · 5h 23% · week 41%"). If Notchy isn't running,
// curl prints nothing and the status line is simply empty.
// A user who already has their OWN status line keeps it: we never replace it (then the
// usage tab keeps showing our guesses for Claude).

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub(crate) const PORT_MARK: &str = "127.0.0.1:47821";

/// "@-" = send stdin as the body. Quoted so PowerShell doesn't read "@" as splatting.
/// curl.exe (not "curl") because in PowerShell "curl" is a different command.
fn status_command() -> String {
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    format!("{curl} -s -m 2 --data-binary \"@-\" http://{PORT_MARK}/statusline")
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
const HOOKS: [(&str, Option<&str>, &str, u32); 3] = [
    ("PermissionRequest", Some("*"), "/permission", 600),
    ("Notification", None, "/notify", 5),
    ("Stop", None, "/stop", 5),
];

/// Returns Ok(true) if the file was changed.
pub fn install_into(file: &Path) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("settings isn't a JSON object, left alone")?;

    let mut changed = false;
    if !obj.contains_key("statusLine") {
        obj.insert("statusLine".into(), json!({ "type": "command", "command": status_command() }));
        changed = true;
    }
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or("\"hooks\" isn't an object, left alone")?;
    for (event, matcher, path, timeout) in HOOKS {
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        let Some(list) = list.as_array_mut() else { continue }; // odd shape: don't touch
        if list.iter().any(has_our_hook) {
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

/// One entry of an event's list: { matcher?, hooks: [ {type, url, …} ] }.
fn has_our_hook(entry: &Value) -> bool {
    entry["hooks"].as_array().is_some_and(|hs| {
        hs.iter().any(|h| h["url"].as_str().is_some_and(|u| u.contains(PORT_MARK)))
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
