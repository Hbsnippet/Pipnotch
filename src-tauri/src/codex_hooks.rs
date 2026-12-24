// Codex CLI hook setup, done for the user (the Codex twin of claude_hooks.rs).
//
// Codex has hooks like Claude Code, but they can only RUN A COMMAND (no "send to this URL"
// type). So each hook is a tiny curl command that forwards the JSON Codex gives it (stdin)
// to Pipnotch, and prints Pipnotch's reply (stdout) back to Codex:
//   PermissionRequest -> 127.0.0.1:47821/codex/permission  (waits for Allow/Deny in the notch)
//   Stop              -> 127.0.0.1:47821/codex/stop        ("Codex · Finished" pop-up)
//   SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, Interrupt -> /codex/event (live Agents tab:
//                        prompt, current step; answered at once, never blocks or decides)
// File: %USERPROFILE%\.codex\hooks.json (or $CODEX_HOME\hooks.json).
//
// If Pipnotch isn't running, curl fails, and Codex treats a failed hook as "no answer":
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

/// (event, Pipnotch path, timeout seconds). 600 s = how long an approval may wait.
/// Without the four /codex/event ones the Agents tab only learned about Codex when it asked
/// for permission or finished (nothing at all with "Approve for me" on).
/// Interrupt = you pressed Stop in Codex (Codex ≥ 0.170; older versions ignore the key).
/// Without it a stopped Codex card kept saying "Thinking… 1:01" (owner, v0.1.4). A NEW hook,
/// so Codex asks once to trust it ("6 of 7" in Settings until then).
const HOOKS: [(&str, &str, u32); 7] = [
    ("PermissionRequest", "/codex/permission", 600),
    ("Stop", "/codex/stop", crate::claude_hooks::STOP_TIMEOUT), // may wait for your reply (reply.rs)
    ("SessionStart", "/codex/event", 5),
    ("UserPromptSubmit", "/codex/event", 5),
    ("PreToolUse", "/codex/event", 5),
    ("PostToolUse", "/codex/event", 5),
    ("Interrupt", "/codex/event", 5),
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

/// Has the user approved Pipnotch's hooks in Codex? Codex SKIPS an untrusted hook without a
/// word (the owner saw "nothing shows" in the Codex app), so Settings → Agents says so.
/// We only READ Codex's record; approving is Codex's own safety step, never ours.
#[derive(Debug, PartialEq)]
pub enum Trust {
    /// Pipnotch's hooks aren't in hooks.json (Codex missing, switch off, or a broken file).
    NoHooks,
    /// Every Pipnotch hook has a trusted_hash and none is switched off.
    Trusted,
    /// (approved, total): some still need approving once in Codex's hooks review.
    Need(usize, usize),
    /// Approved, but the user switched one of ours off in Codex's hooks review.
    Off,
}

pub fn trust_status() -> Trust {
    let dir = codex_dir();
    let Ok(text) = std::fs::read_to_string(dir.join("hooks.json")) else { return Trust::NoHooks };
    let Ok(hooks) = serde_json::from_str::<serde_json::Value>(&text) else { return Trust::NoHooks };
    let config = std::fs::read_to_string(dir.join("config.toml")).unwrap_or_default();
    trust_from(&hooks, &config)
}

/// Codex's state key for a hook (codex-rs/hooks/src/lib.rs `hook_key`):
/// "<path of hooks.json>:<event in snake_case>:<group index>:<handler index>", stored in
/// config.toml as `[hooks.state."<key>"]` with `trusted_hash = "sha256:…"` (and
/// `enabled = false` when switched off). We can't recompute Codex's hash, but Pipnotch never
/// edits its hooks once written, so "has a trusted_hash" = approved.
pub fn trust_from(hooks: &serde_json::Value, config_toml: &str) -> Trust {
    let state = hook_states(config_toml);
    let (mut total, mut trusted, mut off) = (0, 0, false);
    for (event, _, _) in HOOKS {
        let label = snake(event);
        let Some(groups) = hooks["hooks"][event].as_array() else { continue };
        for (g, group) in groups.iter().enumerate() {
            let Some(list) = group["hooks"].as_array() else { continue };
            for (h, hook) in list.iter().enumerate() {
                let ours = hook["command"].as_str().is_some_and(|c| c.contains(crate::claude_hooks::PORT_MARK));
                if !ours {
                    continue;
                }
                total += 1;
                let tail = format!(":{label}:{g}:{h}");
                // The path part must be a hooks.json (Codex writes the full path, which we
                // don't need to match exactly: Windows/Unix slashes, CODEX_HOME…).
                let st = state.iter().find(|(k, _, _)| {
                    k.strip_suffix(&tail).is_some_and(|p| p.to_ascii_lowercase().ends_with("hooks.json"))
                });
                if let Some((_, has_hash, enabled)) = st {
                    trusted += *has_hash as usize;
                    off |= *has_hash && !enabled;
                }
            }
        }
    }
    match (total, trusted, off) {
        (0, _, _) => Trust::NoHooks,
        (_, _, true) => Trust::Off,
        (t, n, _) if n == t => Trust::Trusted,
        (t, n, _) => Trust::Need(n, t),
    }
}

/// "PermissionRequest" -> "permission_request" (Codex's `hook_event_key_label`).
fn snake(event: &str) -> String {
    let mut out = String::new();
    for (i, c) in event.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// A tiny read-only look at config.toml's hook states (no TOML library for this one job):
/// (key, has trusted_hash, enabled). Understands both shapes Codex/users may write:
///   [hooks.state."C:\\Users\\me\\.codex\\hooks.json:stop:0:0"]   (then key = value lines)
///   [hooks.state]  +  "…hooks.json:stop:0:0" = { trusted_hash = "…", enabled = false }
fn hook_states(toml: &str) -> Vec<(String, bool, bool)> {
    let mut out: Vec<(String, bool, bool)> = Vec::new();
    // Some(true) = inside one hook's own table; Some(false) = inside [hooks.state].
    let mut table: Option<bool> = None;
    for line in toml.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            table = None;
            if let Some(rest) = line.strip_prefix("[hooks.state.") {
                if let Some(key) = toml_string(rest) {
                    out.push((key, false, true));
                    table = Some(true);
                }
            } else if line.replace(' ', "") == "[hooks.state]" {
                table = Some(false);
            }
            continue;
        }
        let flat = line.replace(' ', "");
        match table {
            Some(true) => {
                let last = out.last_mut().unwrap();
                if flat.starts_with("trusted_hash=") {
                    last.1 = true;
                }
                if flat.starts_with("enabled=false") {
                    last.2 = false;
                }
            }
            Some(false) if line.starts_with(['"', '\'']) => {
                if let Some(key) = toml_string(line) {
                    out.push((key, flat.contains("trusted_hash="), !flat.contains("enabled=false")));
                }
            }
            _ => {}
        }
    }
    out
}

/// The first TOML string at the start of `s`: "basic" (\\ and \" unescaped) or 'literal'.
fn toml_string(s: &str) -> Option<String> {
    let s = s.trim_start();
    if let Some(rest) = s.strip_prefix('\'') {
        return rest.find('\'').map(|end| rest[..end].to_string());
    }
    let rest = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => out.push(match chars.next()? {
                'n' => '\n',
                't' => '\t',
                other => other,
            }),
            c => out.push(c),
        }
    }
    None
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
    fn codex_trust_read_from_config() {
        let f = tmp("trust");
        std::fs::write(&f, r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"beep"}]}]}}"#).unwrap();
        install_into(&f).unwrap();
        let hooks: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        // Nothing approved yet.
        assert_eq!(trust_from(&hooks, ""), Trust::Need(0, 7));
        // Windows path, basic string with \\ (Pipnotch's Stop hook is group 1: the user's beep is 0).
        let keys = ["permission_request:0:0", "stop:1:0", "session_start:0:0", "user_prompt_submit:0:0", "pre_tool_use:0:0"];
        let mut toml = String::from("model = \"x\"\n[features]\nhooks = true\n");
        for k in keys {
            toml += &format!("\n[hooks.state.\"C:\\\\Users\\\\me\\\\.codex\\\\hooks.json:{k}\"]\ntrusted_hash = \"sha256:aa\"\n");
        }
        assert_eq!(trust_from(&hooks, &toml), Trust::Need(5, 7));
        // The user's own hook at stop:0:0 doesn't count for us.
        let user_only = "[hooks.state.'/home/me/.codex/hooks.json:stop:0:0']\ntrusted_hash = \"sha256:bb\"\n";
        assert_eq!(trust_from(&hooks, user_only), Trust::Need(0, 7));
        // Six of seven: the new Interrupt hook (stopping Codex) still needs approving once.
        let six = format!("{toml}\n[hooks.state]\n\"/home/me/.codex/hooks.json:post_tool_use:0:0\" = {{ trusted_hash = \"sha256:cc\" }}\n");
        assert_eq!(trust_from(&hooks, &six), Trust::Need(6, 7));
        // All seven, the last two in the inline-table shape.
        let all = format!("{six}\"/home/me/.codex/hooks.json:interrupt:0:0\" = {{ trusted_hash = \"sha256:dd\" }}\n");
        assert_eq!(trust_from(&hooks, &all), Trust::Trusted);
        // One switched off in Codex's review screen.
        let off = all.replacen("trusted_hash = \"sha256:aa\"", "trusted_hash = \"sha256:aa\"\nenabled = false", 1);
        assert_eq!(trust_from(&hooks, &off), Trust::Off);
        // No Pipnotch hooks in the file at all.
        assert_eq!(trust_from(&serde_json::json!({}), &all), Trust::NoHooks);
        assert_eq!(snake("UserPromptSubmit"), "user_prompt_submit");
    }

    #[test]
    fn codex_broken_file_left_alone() {
        let f = tmp("broken");
        std::fs::write(&f, "{ oops").unwrap();
        assert!(install_into(&f).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
    }
}
