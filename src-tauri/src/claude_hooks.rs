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
// Also the status line (statusline.rs), which gives the Usage tab Claude's REAL limit %:
// - No "statusLine" in the file → add ours.
// - Ours is there but points at an old notchy.exe (app moved/reinstalled) → fix the path.
// - The user has their OWN status line → leave it alone (Usage tab keeps guessing).

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const PORT_MARK: &str = "127.0.0.1:47821";

/// Run at app start (on its own thread). Errors only go to the log.
pub fn install() {
    let file = settings_file();
    let status = crate::statusline::command();
    match install_into(&file, status.as_deref()) {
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

/// Returns Ok(true) if the file was changed. `status_cmd` = our status line command.
pub fn install_into(file: &Path, status_cmd: Option<&str>) -> Result<bool, String> {
    let existed = file.exists();
    let mut root: Value = if existed {
        let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
        if text.trim().is_empty() {
            json!({})
        } else {
            serde_json::from_str(&text).map_err(|e| format!("not valid JSON, left alone: {e}"))?
        }
    } else {
        json!({})
    };
    let obj = root.as_object_mut().ok_or("settings isn't a JSON object, left alone")?;
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or("\"hooks\" isn't an object, left alone")?;

    let mut changed = false;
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

    if let Some(cmd) = status_cmd {
        let current = obj.get("statusLine").map(|s| s["command"].as_str().unwrap_or(""));
        let ours_or_none = current.is_none_or(|c| c.contains(crate::statusline::FLAG));
        if ours_or_none && current != Some(cmd) {
            obj.insert("statusLine".into(), json!({ "type": "command", "command": cmd }));
            changed = true;
        }
    }
    if !changed {
        return Ok(false);
    }

    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let backup = file.with_extension("json.notchy-backup");
    if existed && !backup.exists() {
        std::fs::copy(file, &backup).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.notchy-tmp");
    std::fs::write(&tmp, text + "\n").map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())?;
    Ok(true)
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
        assert_eq!(install_into(&f, None), Ok(true));
        assert_eq!(install_into(&f, None), Ok(false)); // second run: nothing to do
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["hooks"]["PermissionRequest"][0]["hooks"][0]["timeout"], 600);
        assert!(v["hooks"]["Stop"][0]["hooks"][0]["url"].as_str().unwrap().ends_with("/stop"));
    }

    #[test]
    fn hooks_keep_user_settings_and_backup() {
        let f = tmp("keep");
        let original = r#"{"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#;
        std::fs::write(&f, original).unwrap();
        assert_eq!(install_into(&f, None), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["model"], "opus");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["command"], "beep"); // theirs kept
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2); // ours added
        let backup = std::fs::read_to_string(f.with_extension("json.notchy-backup")).unwrap();
        assert_eq!(backup, original);
    }

    #[test]
    fn hooks_broken_file_left_alone() {
        let f = tmp("broken");
        std::fs::write(&f, "{ oops").unwrap();
        assert!(install_into(&f, None).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
    }

    #[test]
    fn hooks_statusline_added_fixed_or_left_alone() {
        let f = tmp("status");
        let ours = "C:/App/notchy.exe --notchy-statusline";
        assert_eq!(install_into(&f, Some(ours)), Ok(true));
        assert_eq!(install_into(&f, Some(ours)), Ok(false));
        let read = |f: &Path| -> Value { serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap() };
        assert_eq!(read(&f)["statusLine"]["command"], ours);
        // App moved: our old entry gets the new path.
        let moved = "D:/New/notchy.exe --notchy-statusline";
        assert_eq!(install_into(&f, Some(moved)), Ok(true));
        assert_eq!(read(&f)["statusLine"]["command"], moved);
        // The user's own status line is never replaced.
        let g = tmp("status-own");
        std::fs::write(&g, r#"{"statusLine":{"type":"command","command":"~/my.sh"}}"#).unwrap();
        install_into(&g, Some(ours)).unwrap();
        assert_eq!(read(&g)["statusLine"]["command"], "~/my.sh");
    }
}
