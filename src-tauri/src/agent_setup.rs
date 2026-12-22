//! Settings → Agents → "AI agents": one switch per coding agent (Claude Code, Codex,
//! Antigravity) that adds or removes Notchy's hooks for it (Codex: also its MCP entry + the
//! AGENTS.md line, the "Basic" level that needs no terminal), and `--unhook-all` (the
//! uninstaller) that removes everything Notchy ever added to the agents' files.
//!
//! The actual file edits live in claude_hooks.rs / codex_hooks.rs / antigravity_hooks.rs /
//! mcp.rs, all with the same safety rules: only OUR entries are touched, a broken file is
//! left alone, a backup is made before the first change, temp file + rename.
//! A switch that's off is remembered in Settings `agent_hooks_off`, so the next start
//! doesn't add the hooks again.

use serde::Serialize;
use tauri::{AppHandle, Manager};

/// (id, name shown in Settings)
const AGENTS: [(&str, &str); 3] = [("claude", "Claude Code"), ("codex", "Codex"), ("antigravity", "Antigravity")];

#[derive(Serialize)]
pub struct Row {
    pub id: &'static str,
    pub name: &'static str,
    /// The agent is on this PC (its folder exists).
    pub present: bool,
    /// Notchy's hooks wanted for it (the switch).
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
/// - Basic: Notchy's MCP server + one line in Codex's global AGENTS.md (mcp.rs). Needs no
///   terminal and no trust step: Codex posts its steps / "done" / questions itself.
/// - Full: Notchy's hooks, which Codex skips (silently) until you approve them once in its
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
        Trust::Off => ("Full: a Notchy hook is off in Codex. Open Codex, type /hooks and turn it on.".into(), true),
        Trust::NoHooks => ("Full: hooks not added yet. Switch off and on again, or restart Notchy.".into(), false),
    };
    (note, !basic, Some(full), fix)
}

/// The Codex switch: hooks (Full) + MCP server and AGENTS.md line (Basic).
fn codex_install() {
    crate::codex_hooks::install();
    if crate::codex_hooks::present() {
        if let Err(e) = crate::mcp::mcp_set("codex".into(), true) {
            eprintln!("notchy: couldn't add Notchy to Codex's config: {e}");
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

/// App start (on its own thread): add the hooks for every agent whose switch is on.
/// Each install itself skips agents that aren't on this PC (Claude's is always added:
/// its settings file is where Claude Code will look once installed).
pub fn at_startup(app: &AppHandle) {
    let off = app.state::<crate::settings::SettingsState>().0.lock().unwrap().agent_hooks_off.clone();
    let on = |id: &str| !off.iter().any(|o| o == id);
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

/// Take Notchy out of one agent: its hooks, and (Claude/Codex) the Notchy MCP entry.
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

/// `--unhook-all` (run by the uninstaller, src-tauri/windows/hooks.nsh): remove Notchy
/// from every agent. Errors are ignored: a broken file is simply left as it is.
pub fn unhook_all() {
    for (id, _) in AGENTS {
        if let Err(e) = remove(id) {
            eprintln!("notchy: couldn't remove {id} hooks: {e}");
        }
    }
    crate::mcp::chat_remove(); // Claude chat app's config (Settings → Agents → Claude chat)
}

#[tauri::command]
pub fn agent_hooks_status(app: AppHandle) -> Vec<Row> {
    let off = app.state::<crate::settings::SettingsState>().0.lock().unwrap().agent_hooks_off.clone();
    AGENTS.iter().map(|(id, name)| {
        let (present, on) = (present(id), !off.iter().any(|o| o == id));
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
    let mut s = app.state::<crate::settings::SettingsState>().0.lock().unwrap().clone();
    s.agent_hooks_off.retain(|o| *o != id);
    if !on {
        s.agent_hooks_off.push(id);
    }
    crate::settings::set_settings(s, app.clone())?;
    Ok(agent_hooks_status(app))
}
