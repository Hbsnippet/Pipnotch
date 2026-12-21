//! Settings → Agents → "AI agents": one switch per coding agent (Claude Code, Codex,
//! Antigravity) that adds or removes Notchy's hooks for it, and `--unhook-all` (the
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
        crate::codex_hooks::install();
    }
    if on("antigravity") {
        crate::antigravity_hooks::install();
    }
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
    AGENTS.iter().map(|(id, name)| Row { id, name, present: present(id), on: !off.iter().any(|o| o == id) }).collect()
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
            "codex" => crate::codex_hooks::install(),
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
