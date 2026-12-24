//! Settings → Agents → "AI agents": one switch per coding agent (Claude Code, Codex,
//! Antigravity) that adds or removes Pipnotch's hooks for it (Codex: also its MCP entry + the
//! AGENTS.md line, the "Basic" level that needs no terminal), and `--unhook-all` (the
//! uninstaller) that removes everything Pipnotch ever added to the agents' files.
//!
//! The actual file edits live in claude_hooks.rs / codex_hooks.rs / antigravity_hooks.rs /
//! mcp.rs, all with the same safety rules: only OUR entries are touched, a broken file is
//! left alone, a backup is made before the first change, temp file + rename.
//! A switch that's off is remembered in Settings `agent_hooks_off`, so the next start
//! doesn't add the hooks again.
//!
//! PERMISSION FIRST: on the first start the notch asks "Connect your AI agents?" (main.js
//! "welcome"). Until that is answered (Settings `agents_asked`) no agent file is changed and
//! no saved sign-in is used (`limits_ok`, claude_login::allow). The privacy policy
//! (store/privacy-policy.md) promises this: keep both in step.

use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::settings::{Settings, SettingsState};

/// (id, name shown in Settings)
const AGENTS: [(&str, &str); 3] = [("claude", "Claude Code"), ("codex", "Codex"), ("antigravity", "Antigravity")];

#[derive(Serialize)]
pub struct Row {
    pub id: &'static str,
    pub name: &'static str,
    /// The agent is on this PC (its folder exists).
    pub present: bool,
    /// Pipnotch's hooks wanted for it (the switch).
    pub on: bool,
    /// Extra status line for Settings (Codex: the "Basic" level, live status over MCP), and
    /// whether it is a warning.
    pub note: Option<String>,
    /// Codex only: the "Full" level line (hooks approved in Codex → Allow/Deny + every step).
    pub full: Option<String>,
    pub warn: bool,
    /// Show the "Approve in Codex" button (codex_setup.rs): hooks are there but not trusted.
    pub fix: bool,
}

/// Codex has two levels:
/// - Basic: Pipnotch's MCP server + one line in Codex's global AGENTS.md (mcp.rs). Needs no
///   terminal and no trust step: Codex posts its steps / "done" / questions itself.
/// - Full: Pipnotch's hooks, which Codex skips (silently) until you approve them once in its
///   terminal app: then Allow/Deny in the notch and every single step.
///
/// Returns (basic line, warn, full line, fix): fix = show the "Approve in Codex" button.
fn codex_note() -> (Option<String>, bool, Option<String>, bool) {
    use crate::codex_hooks::Trust;
    let basic = crate::mcp::codex_mcp_on();
    let note = Some(if basic {
        "Basic: live status ✓ (no terminal needed)".to_string()
    } else {
        "Basic: not set up. Switch off and on again.".to_string()
    });
    let (full, fix) = match crate::codex_hooks::trust_status() {
        Trust::Trusted => ("Full ✓ (Allow/Deny + every step)".to_string(), false),
        Trust::Need(n, t) => (format!(
            "Full: Allow/Deny + every step: needs a one-time approval in Codex ({n} of {t} done)"), true),
        Trust::Off => ("Full: a Pipnotch hook is off in Codex. Open Codex, type /hooks and turn it on.".into(), true),
        Trust::NoHooks => ("Full: hooks not added yet. Switch off and on again, or restart Pipnotch.".into(), false),
    };
    (note, !basic, Some(full), fix)
}

/// The Codex switch: hooks (Full) + MCP server and AGENTS.md line (Basic).
fn codex_install() {
    crate::codex_hooks::install();
    if crate::codex_hooks::present() {
        if let Err(e) = crate::mcp::mcp_set("codex".into(), true) {
            eprintln!("notchy: couldn't add Pipnotch to Codex's config: {e}");
        }
    }
}

fn present(id: &str) -> bool {
    match id {
        "claude" => crate::mcp::claude_installed(),
        "codex" => crate::codex_hooks::present(),
        "antigravity" => crate::antigravity_hooks::present(),
        _ => false,
    }
}

fn settings(app: &AppHandle) -> Settings {
    app.state::<SettingsState>().0.lock().unwrap().clone()
}

/// Is this agent wanted? Only after the first-start question was answered.
fn wanted(s: &Settings, id: &str) -> bool {
    s.agents_asked && !s.agent_hooks_off.iter().any(|o| o == id)
}

/// The settings after the first-start question. "Not now" = every switch off, no sign-ins.
fn answered(mut s: Settings, connect: bool) -> Settings {
    s.agents_asked = true;
    s.limits_ok = connect;
    if !connect {
        s.agent_hooks_off = AGENTS.iter().map(|(id, _)| id.to_string()).collect();
    }
    s
}

/// The settings after one switch in Settings → Agents. Using a switch also answers the
/// first-start question, but only for that ONE agent: the others stay off.
fn switched(mut s: Settings, id: &str, on: bool) -> Settings {
    if !s.agents_asked {
        s = answered(s, false);
    }
    s.agent_hooks_off.retain(|o| o != id);
    if !on {
        s.agent_hooks_off.push(id.into());
    }
    s
}

/// First start: names of the AI tools found on this PC, or empty when there is nothing to
/// ask (already answered, or no such tool here; then it asks on a later start).
/// Only looks whether their folders exist.
#[tauri::command]
pub fn agents_intro(app: AppHandle) -> Vec<&'static str> {
    if settings(&app).agents_asked {
        return Vec::new();
    }
    let mut found: Vec<_> = AGENTS.iter().filter(|(id, _)| present(id)).map(|(_, name)| *name).collect();
    if !present("claude") && !crate::mcp::chat_dirs().is_empty() {
        found.push(CLAUDE_APP); // only the desktop app: no hooks, just its limits
    }
    found
}
const CLAUDE_APP: &str = "the Claude app";

/// The answer: Connect (add the hooks, use the saved sign-ins) or Not now. Saved first, so
/// it's never asked twice. "Not now" also takes out what an older version had added.
#[tauri::command]
pub async fn agents_answer(connect: bool, app: AppHandle) -> Result<(), String> {
    crate::settings::set_settings(answered(settings(&app), connect), app.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        if connect {
            at_startup(&app);
            std::thread::spawn(move || crate::claude_login::at_startup(&app));
        } else {
            remove_all();
        }
    }).await.map_err(|e| e.to_string())
}

/// A Connect button in the usage tab was clicked: that is the yes for the saved sign-ins.
/// True = it was off until now (so the caller first tries the saved sign-in).
pub fn allow_limits(app: &AppHandle) -> bool {
    let mut s = settings(app);
    if s.limits_ok {
        return false;
    }
    s.limits_ok = true;
    crate::settings::set_settings(s, app.clone()).is_ok()
}

/// App start (on its own thread): add the hooks for every agent whose switch is on.
/// Agents that aren't on this PC are skipped (picked up at a later start).
pub fn at_startup(app: &AppHandle) {
    let s = settings(app);
    let on = |id: &str| wanted(&s, id) && present(id);
    if on("claude") {
        crate::claude_hooks::install();
    }
    if on("codex") {
        codex_install();
    }
    if on("antigravity") {
        crate::antigravity_hooks::install();
    }
    crate::mcp::chat_refresh();
}

/// Take Pipnotch out of one agent: its hooks, and (Claude/Codex) the Pipnotch MCP entry.
fn remove(id: &str) -> Result<(), String> {
    match id {
        "claude" => {
            crate::claude_hooks::uninstall()?;
            crate::mcp::claude_remove()?;
        }
        "codex" => {
            crate::codex_hooks::uninstall()?;
            crate::mcp::codex_remove();
        }
        "antigravity" => {
            crate::antigravity_hooks::uninstall()?;
        }
        _ => return Err("unknown agent".into()),
    }
    Ok(())
}

/// `--unhook-all` (run by the uninstaller, src-tauri/windows/hooks.nsh): remove Pipnotch
/// from every agent. Errors are ignored: a broken file is simply left as it is.
pub fn unhook_all() {
    remove_all();
    crate::mcp::chat_remove(); // Claude chat app's config (Settings → Agents → Claude chat)
}

fn remove_all() {
    for (id, _) in AGENTS {
        if let Err(e) = remove(id) {
            eprintln!("notchy: couldn't remove {id} hooks: {e}");
        }
    }
}

#[tauri::command]
pub fn agent_hooks_status(app: AppHandle) -> Vec<Row> {
    let s = settings(&app);
    AGENTS.iter().map(|(id, name)| {
        let (present, on) = (present(id), wanted(&s, id));
        let (note, warn, full, fix) = if *id == "codex" && present && on { codex_note() } else { (None, false, None, false) };
        Row { id, name, present, on, note, warn, full, fix }
    }).collect()
}

/// The switch: on = add the hooks now (new agent sessions pick them up), off = remove
/// hooks + MCP entry now and don't add them again at the next start.
#[tauri::command]
pub fn agent_hooks_set(id: String, on: bool, app: AppHandle) -> Result<Vec<Row>, String> {
    if !AGENTS.iter().any(|(a, _)| *a == id) {
        return Err("unknown agent".into());
    }
    if on {
        match id.as_str() {
            "claude" => crate::claude_hooks::install(),
            "codex" => codex_install(),
            _ => crate::antigravity_hooks::install(),
        }
    } else {
        remove(&id)?;
    }
    crate::settings::set_settings(switched(settings(&app), &id, on), app.clone())?;
    Ok(agent_hooks_status(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consent_nothing_before_a_yes() {
        let fresh = Settings::default();
        assert!(!fresh.limits_ok);
        assert!(AGENTS.iter().all(|(id, _)| !wanted(&fresh, id)));
        // Settings saved by an older version (no such fields) count as "not asked" too.
        let old: Settings = serde_json::from_str(r#"{"theme":"frost","agent_hooks_off":[]}"#).unwrap();
        assert!(!old.agents_asked && !old.limits_ok && !wanted(&old, "claude"));
    }

    #[test]
    fn consent_answers() {
        let yes = answered(Settings::default(), true);
        assert!(yes.limits_ok && AGENTS.iter().all(|(id, _)| wanted(&yes, id)));
        let no = answered(Settings::default(), false);
        assert!(no.agents_asked && !no.limits_ok && AGENTS.iter().all(|(id, _)| !wanted(&no, id)));
        // A switch somebody had turned off stays off after a yes.
        let mut s = Settings::default();
        s.agent_hooks_off = vec!["codex".into()];
        let s = answered(s, true);
        assert!(wanted(&s, "claude") && !wanted(&s, "codex"));
    }

    #[test]
    fn consent_one_switch_is_only_that_agent() {
        let s = switched(Settings::default(), "claude", true);
        assert!(s.agents_asked && !s.limits_ok);
        assert!(wanted(&s, "claude") && !wanted(&s, "codex") && !wanted(&s, "antigravity"));
        assert!(!wanted(&switched(s, "claude", false), "claude"));
    }
}
