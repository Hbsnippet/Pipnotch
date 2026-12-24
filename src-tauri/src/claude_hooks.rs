// Claude Code hook setup, done for the user: at every start Pipnotch adds its 3 hooks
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
// Pipnotch's reply ("Opus · 5h 23% · week 41%"). A user's OWN status line is never replaced.

use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub(crate) const PORT_MARK: &str = "127.0.0.1:47821";

/// A curl command that POSTs its stdin to Pipnotch and prints the reply (also used by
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

/// Stop may be held open while you type a reply in the notch (reply.rs, at most
/// `reply::MAX_WAIT_SECS` / `reply::DRAFT_HOLD` = 60 s). Pipnotch answers at once otherwise.
pub(crate) const STOP_TIMEOUT: u32 = 90;

/// The hooks Pipnotch needs: (event, matcher, path, timeout in seconds).
/// Same as hooks/claude-settings.json in the repo. 600 s = how long a prompt may wait.
/// The last five only feed the live Agents tab (agents.rs): Pipnotch answers them at once
/// with an empty body, so they never slow Claude down or change what it does.
const HOOKS: [(&str, Option<&str>, &str, u32); 8] = [
    ("PermissionRequest", Some("*"), "/permission", 600),
    ("Notification", None, "/notify", 5),
    ("Stop", None, "/stop", STOP_TIMEOUT),
    ("SessionStart", None, "/event", 5),
    ("UserPromptSubmit", None, "/event", 5),
    ("PreToolUse", Some("*"), "/event", 5),
    ("PostToolUse", Some("*"), "/event", 5),
    ("SessionEnd", None, "/event", 5),
];

/// Argument of Pipnotch's background Stop hook (reply.rs `wake_cli`): lets a reply from the
/// notch start Claude's next turn after it finished. Also how we recognise our entry.
pub const WAKE_ARG: &str = "--claude-wake";
/// Time limit of the wake hook (s): above reply::WAKE_WAIT (10 min).
const WAKE_TIMEOUT: u32 = 660;

/// Our wake hook entry for Stop. It runs in the BACKGROUND (`asyncRewake`), so Claude is
/// never held: exit code 2 + text = Claude wakes up and reads it, exit 0 = nothing.
/// `args` = start notchy.exe directly, no shell (bash and PowerShell quote paths differently).
fn wake_entry(exe: &str) -> Value {
    json!({ "hooks": [{ "type": "command", "command": exe, "args": [WAKE_ARG],
        "asyncRewake": true, "timeout": WAKE_TIMEOUT }] })
}

fn is_wake(h: &Value) -> bool {
    h["args"].as_array().is_some_and(|a| a.iter().any(|x| x == WAKE_ARG))
}

/// Returns Ok(true) if the file was changed.
pub fn install_into(file: &Path) -> Result<bool, String> {
    // Store build: the stable alias path (msix.rs), so the hook survives Store updates.
    install_with(file, &crate::msix::exe_string())
}

/// `exe` = this notchy.exe ("" = don't add the wake hook).
pub(crate) fn install_with(file: &Path, exe: &str) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("settings isn't a JSON object, left alone")?;

    let mut changed = false;
    if !obj.contains_key("statusLine") {
        let command = curl_command("/statusline", 2, cfg!(windows));
        obj.insert("statusLine".into(), json!({ "type": "command", "command": command }));
        changed = true;
    }
    changed |= allow_own_tools(obj, true);
    let hooks = obj.entry("hooks").or_insert_with(|| json!({}));
    let hooks = hooks.as_object_mut().ok_or("\"hooks\" isn't an object, left alone")?;
    for (event, matcher, path, timeout) in HOOKS {
        let list = hooks.entry(event).or_insert_with(|| json!([]));
        let Some(list) = list.as_array_mut() else { continue }; // odd shape: don't touch
        let ours_url = |e: &Value| e["hooks"].as_array().is_some_and(|hs| {
            hs.iter().any(|h| h["url"].as_str().is_some_and(|u| u.contains(PORT_MARK)))
        });
        if list.iter().any(ours_url) {
            // Already there. Older Pipnotch versions gave Stop only 5 s: raise our own entry's
            // time limit (only the number, nothing else of it).
            for h in list.iter_mut().filter_map(|e| e["hooks"].as_array_mut()).flatten() {
                let ours = h["url"].as_str().is_some_and(|u| u.contains(PORT_MARK));
                if ours && h["timeout"].as_u64().is_some_and(|t| t < timeout as u64) {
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
    // The wake hook: added once; its path follows Pipnotch if it was moved / reinstalled.
    if let Some(list) = hooks.entry("Stop").or_insert_with(|| json!([])).as_array_mut().filter(|_| !exe.is_empty()) {
        let mine = list.iter_mut().filter_map(|e| e["hooks"].as_array_mut()).flatten().find(|h| is_wake(h));
        match mine {
            Some(h) if h["command"] == exe => {}
            Some(h) => {
                h["command"] = json!(exe);
                changed = true;
            }
            None => {
                list.push(wake_entry(exe));
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(false);
    }
    save_json(file, &root, existed)?;
    Ok(true)
}

/// Run by `--unhook-all` (uninstaller) and the Settings → "AI agents" switch.
pub fn uninstall() -> Result<bool, String> {
    uninstall_from(&settings_file())
}

/// Take ONLY Pipnotch's entries back out: hook entries whose url points at 127.0.0.1:47821
/// and our status line (never the user's own). Lists / the "hooks" object we emptied go
/// too, so install → uninstall gives back the original settings. Same safety rules as
/// install (broken file left alone, backup, temp file + rename). Ok(true) = changed.
pub fn uninstall_from(file: &Path) -> Result<bool, String> {
    if !file.exists() {
        return Ok(false);
    }
    let (mut root, existed) = load_json(file)?;
    let Some(obj) = root.as_object_mut() else { return Ok(false) };
    let mut changed = false;
    if obj.get("statusLine").and_then(|v| v["command"].as_str()).is_some_and(|c| c.contains(PORT_MARK)) {
        obj.remove("statusLine");
        changed = true;
    }
    changed |= remove_our_hooks(obj, "url");
    changed |= allow_own_tools(obj, false);
    if changed {
        save_json(file, &root, existed)?;
    }
    Ok(changed)
}

/// The rule that lets Pipnotch's OWN MCP tools (ask_user, post_status, read_messages,
/// add_tasks: server "notchy") run without an Allow/Deny prompt. Claude Code reads
/// `permissions.allow` entries "mcp__<server>" as "every tool of that server". Only this one
/// entry is added / removed; the list and the "permissions" object go only if WE emptied them.
/// An odd shape (not an object / array) is left alone. Returns true if changed.
pub(crate) const OWN_TOOLS_RULE: &str = "mcp__notchy";

fn allow_own_tools(obj: &mut Map<String, Value>, on: bool) -> bool {
    if on {
        let perms = obj.entry("permissions").or_insert_with(|| json!({}));
        let Some(perms) = perms.as_object_mut() else { return false };
        let Some(allow) = perms.entry("allow").or_insert_with(|| json!([])).as_array_mut() else { return false };
        if allow.iter().any(|v| v == OWN_TOOLS_RULE) {
            return false;
        }
        allow.push(json!(OWN_TOOLS_RULE));
        return true;
    }
    let Some(perms) = obj.get_mut("permissions").and_then(Value::as_object_mut) else { return false };
    let Some(allow) = perms.get_mut("allow").and_then(Value::as_array_mut) else { return false };
    let before = allow.len();
    allow.retain(|v| v != OWN_TOOLS_RULE);
    if allow.len() == before {
        return false;
    }
    if allow.is_empty() {
        perms.remove("allow");
        if perms.is_empty() {
            obj.remove("permissions");
        }
    }
    true
}

/// Remove our entries from `obj["hooks"][event]` lists (`key` = "url" for Claude, "command"
/// for Codex). Drops event lists and the "hooks" object only if WE left them empty.
pub(crate) fn remove_our_hooks(obj: &mut Map<String, Value>, key: &str) -> bool {
    let Some(hooks) = obj.get_mut("hooks").and_then(Value::as_object_mut) else { return false };
    let mut changed = false;
    let events: Vec<String> = hooks.keys().cloned().collect();
    for event in events {
        let Some(list) = hooks[&event].as_array_mut() else { continue };
        let before = list.len();
        list.retain(|e| !has_our_hook(e, key));
        if list.len() != before {
            changed = true;
            if list.is_empty() {
                hooks.remove(&event);
            }
        }
    }
    if changed && hooks.is_empty() {
        obj.remove("hooks");
    }
    changed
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
/// Ours = its `key` field ("url" for Claude, "command" for Codex) points at Pipnotch.
pub(crate) fn has_our_hook(entry: &Value, key: &str) -> bool {
    entry["hooks"].as_array().is_some_and(|hs| {
        hs.iter().any(|h| h[key].as_str().is_some_and(|u| u.contains(PORT_MARK)) || is_wake(h))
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
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["timeout"], STOP_TIMEOUT);
        assert!(v["hooks"]["Stop"][0]["hooks"][0]["url"].as_str().unwrap().ends_with("/stop"));
        let wake = &v["hooks"]["Stop"][1]["hooks"][0]; // background wake hook (reply.rs)
        assert_eq!((wake["args"][0].as_str(), wake["asyncRewake"].as_bool()), (Some(WAKE_ARG), Some(true)));
        assert_eq!(wake["command"], std::env::current_exe().unwrap().to_string_lossy().as_ref());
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
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 3); // ours added (http + wake)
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

    #[test]
    fn hooks_install_then_uninstall_gives_original() {
        for (i, original) in [
            r#"{"model":"opus","hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#,
            r#"{"statusLine":{"type":"command","command":"mine"}}"#,
            "{}",
        ].iter().enumerate() {
            let f = tmp(&format!("undo{i}"));
            std::fs::write(&f, original).unwrap();
            assert_eq!(install_into(&f), Ok(true));
            assert_eq!(uninstall_from(&f), Ok(true));
            let back: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            assert_eq!(back, serde_json::from_str::<Value>(original).unwrap(), "case {i}");
            assert_eq!(uninstall_from(&f), Ok(false)); // nothing left of ours
        }
        // Broken file: left alone.
        let f = tmp("undo-broken");
        std::fs::write(&f, "{ nope").unwrap();
        assert!(uninstall_from(&f).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ nope");
    }

    #[test]
    fn hooks_allow_notchys_own_tools_only() {
        // The user's own rules stay, ours is added once and taken out again.
        let f = tmp("allow");
        std::fs::write(&f, r#"{"permissions":{"allow":["Bash(npm test)"],"deny":["Read(.env)"]}}"#).unwrap();
        assert_eq!(install_into(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["permissions"]["allow"], json!(["Bash(npm test)", OWN_TOOLS_RULE]));
        assert_eq!(install_into(&f), Ok(false)); // second start: nothing new
        assert_eq!(uninstall_from(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["permissions"], json!({ "allow": ["Bash(npm test)"], "deny": ["Read(.env)"] }));
        // Odd shape: left alone.
        let f = tmp("allow-odd");
        std::fs::write(&f, r#"{"permissions":"nope"}"#).unwrap();
        assert_eq!(install_into(&f), Ok(true)); // hooks still added
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["permissions"], "nope");
    }

    #[test]
    fn hooks_old_stop_timeout_raised() {
        let f = tmp("stop-upgrade");
        let old = r#"{"hooks":{"Stop":[{"hooks":[{"type":"http","url":"http://127.0.0.1:47821/stop","timeout":5}]}]}}"#;
        std::fs::write(&f, old).unwrap();
        assert_eq!(install_into(&f), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["hooks"]["Stop"].as_array().unwrap().len(), 2); // + the wake hook
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["timeout"], STOP_TIMEOUT);
        assert_eq!(install_into(&f), Ok(false));
    }

    #[test]
    fn hooks_wake_path_follows_notchy() {
        let f = tmp("wake-move");
        assert_eq!(install_with(&f, "C:\\Old\\notchy.exe"), Ok(true));
        assert_eq!(install_with(&f, "D:\\New Place\\notchy.exe"), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let stop = v["hooks"]["Stop"].as_array().unwrap();
        assert_eq!(stop.len(), 2); // replaced, not added twice
        assert_eq!(stop[1]["hooks"][0]["command"], "D:\\New Place\\notchy.exe");
        assert_eq!(uninstall_from(&f), Ok(true));
        assert!(!std::fs::read_to_string(&f).unwrap_or_default().contains(WAKE_ARG));
    }
}
