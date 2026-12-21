//! Live "Agents" view: what each coding agent session is doing right now.
//!
//! Fed by the hook server in approvals.rs. Claude Code sends NON-blocking http hooks
//! (SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, SessionEnd → POST /event)
//! plus the existing /permission, /notify and /stop. Codex and Antigravity only feed
//! what their existing hooks already send (asking you → "waiting", stop → "done").
//!
//! Everything lives in memory: a small map  session → Session  that is sent to the
//! notch as the `agents` event after every change. No timers here: old sessions are
//! dropped the next time any event arrives (the notch also hides stale "done" rows).

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

/// "done"/"idle" sessions disappear after 10 minutes without news.
const DONE_TTL_MS: u64 = 10 * 60 * 1000;
/// A "working" session that went silent for an hour probably crashed.
const LOST_TTL_MS: u64 = 60 * 60 * 1000;
/// How many finished steps to remember per turn (the notch has room for about 3).
const MAX_STEPS: usize = 3;
/// Never keep more than this many sessions (oldest go first).
const MAX_SESSIONS: usize = 12;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Session {
    /// "Claude:<session_id>" (agent + id, so two agents never clash).
    pub key: String,
    /// "Claude", "Codex" or "Antigravity".
    pub agent: String,
    /// Project folder name ("api-server"), "" for home/scratch folders.
    pub folder: String,
    /// Your last prompt, first line, shortened.
    pub prompt: String,
    /// What it's doing: "Read main.js", "Run: cargo test", "Thinking…".
    pub step: String,
    /// Steps finished earlier in this turn, oldest first (at most `MAX_STEPS`). The Agents
    /// tab ticks them off above the current `step`. Cleared when you send a new prompt.
    pub steps: Vec<String>,
    /// "working", "waiting" (needs you), "done" (turn finished) or "idle" (just opened).
    pub state: String,
    /// When the current turn started (unix ms). The notch shows elapsed time from here.
    pub since: u64,
    /// When the turn finished (unix ms), 0 while it's still running.
    pub until: u64,
    /// Last news from this session (unix ms), for dropping old ones.
    pub updated: u64,
    /// Lines added / removed by file edits in this session.
    pub added: u32,
    pub removed: u32,
    /// Two-way (reply.rs): messages you typed in the notch that the agent hasn't got yet.
    /// They go out at its next step (Claude, PostToolUse), when it stops, or when it calls
    /// Notchy's `read_messages` tool.
    pub queued: Vec<String>,
    /// While the agent's finished turn is held open for your reply: until when (unix ms).
    /// 0 = not held (a reply can't reach it, it's back at its own prompt).
    pub hold_until: u64,
    /// A question the agent asked with Notchy's `ask_user` tool (mcp.rs), waiting for you.
    pub ask: Option<Ask>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Ask {
    pub id: u64,
    pub question: String,
    /// Up to 4 quick answers shown as buttons (may be empty: type the answer).
    pub options: Vec<String>,
    /// When we stop waiting (unix ms), for the countdown.
    pub until: u64,
}

#[derive(Default)]
pub struct Agents {
    map: HashMap<String, Session>,
}

/// Move the current step into the "done" list (if it was a real tool step) and show `next`.
/// The same step twice in a row (PreToolUse then its PermissionRequest) is kept once.
pub(crate) fn new_step(s: &mut Session, next: String) {
    if s.step == next {
        return;
    }
    let old = std::mem::replace(&mut s.step, next);
    if !matches!(old.as_str(), "Ready" | "Thinking…" | "Finished") {
        s.steps.push(old);
        if s.steps.len() > MAX_STEPS {
            s.steps.remove(0);
        }
    }
}

static AGENTS: Mutex<Option<Agents>> = Mutex::new(None);
/// Set once at start (approvals::start), so reply.rs / mcp.rs can send the new list to the
/// notch without carrying an AppHandle around (and tests can run without one).
pub static APP: OnceLock<AppHandle> = OnceLock::new();

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Change the map, then send the new list to the notch.
/// `event`: a Claude hook name ("PreToolUse", ...) or our own ("PermissionDone").
pub fn update(app: &AppHandle, key: &str, agent: &str, event: &str, input: &Value) {
    let list = {
        let mut guard = AGENTS.lock().unwrap();
        let agents = guard.get_or_insert_with(Agents::default);
        agents.apply(key, agent, event, input, now_ms());
        agents.list()
    };
    let _ = app.emit("agents", list);
}

/// Change one session (made if missing) with `f`, then send the new list to the notch.
/// Used by reply.rs / mcp.rs. Returns what `f` returns.
pub fn edit<R>(key: &str, agent: &str, f: impl FnOnce(&mut Session) -> R) -> R {
    let (r, list) = {
        let mut guard = AGENTS.lock().unwrap();
        let agents = guard.get_or_insert_with(Agents::default);
        agents.apply(key, agent, "Touch", &Value::Null, now_ms());
        let r = f(agents.map.get_mut(key).unwrap());
        (r, agents.list())
    };
    if let Some(app) = APP.get() {
        let _ = app.emit("agents", list);
    }
    r
}

/// Look at the sessions without changing them (reply.rs picks the one an MCP call is for).
pub fn with_list<R>(f: impl FnOnce(&[Session]) -> R) -> R {
    let guard = AGENTS.lock().unwrap();
    let list = guard.as_ref().map(|a| a.list()).unwrap_or_default();
    f(&list)
}

/// The notch asks once at start (and after a reload) for the current list.
#[tauri::command]
pub fn agents_list() -> Vec<Session> {
    AGENTS.lock().unwrap().as_ref().map(|a| a.list()).unwrap_or_default()
}

impl Agents {
    pub fn apply(&mut self, key: &str, agent: &str, event: &str, input: &Value, now: u64) {
        self.prune(now);
        if !self.map.contains_key(key) {
            if self.map.len() >= MAX_SESSIONS {
                if let Some(old) = self.map.values().min_by_key(|s| s.updated).map(|s| s.key.clone()) {
                    self.map.remove(&old);
                }
            }
            self.map.insert(key.to_string(), Session {
                key: key.to_string(),
                agent: agent.to_string(),
                folder: String::new(),
                prompt: String::new(),
                step: "Ready".into(),
                steps: Vec::new(),
                state: "idle".into(),
                since: now,
                until: 0,
                updated: now,
                added: 0,
                removed: 0,
                queued: Vec::new(),
                hold_until: 0,
                ask: None,
            });
        }
        let s = self.map.get_mut(key).unwrap();
        s.updated = now;
        let folder = folder_name(input);
        if !folder.is_empty() {
            s.folder = folder;
        }
        // A turn starts (again) when work shows up while we thought it was resting.
        let start_turn = |s: &mut Session| {
            if s.state == "idle" || s.state == "done" {
                s.since = now;
                s.until = 0;
            }
            s.state = "working".into();
        };
        match event {
            "SessionStart" => {
                // "resume"/"clear"/"compact" also land here: keep a running turn as is.
                if s.state == "done" || s.state == "idle" {
                    s.state = "idle".into();
                    s.step = "Ready".into();
                }
            }
            "UserPromptSubmit" => {
                // Some clients put hidden <system-reminder>…</system-reminder> blocks in
                // front of your text: never show those. Nothing real left = keep the old one.
                let p = clean_prompt(input["prompt"].as_str().unwrap_or(""));
                if !p.is_empty() {
                    s.prompt = short(&p, 80);
                }
                s.state = "idle".into(); // force a fresh turn timer
                start_turn(s);
                s.step = "Thinking…".into();
                s.steps.clear();
            }
            "PreToolUse" => {
                start_turn(s);
                new_step(s, step_text(input));
            }
            "PostToolUse" => {
                start_turn(s);
                let (a, r) = changed_lines(input);
                s.added += a;
                s.removed += r;
            }
            // Asking you something (approval card, Codex/Antigravity card, Notification).
            "PermissionRequest" => {
                start_turn(s);
                s.state = "waiting".into();
                new_step(s, step_text(input));
            }
            // You answered the card in the notch: back to work.
            "PermissionDone" => {
                if s.state == "waiting" {
                    s.state = "working".into();
                }
            }
            "Notification" => {
                // "idle_prompt" = Claude reminds you it's waiting for a NEW prompt after
                // finishing: that's not "needs you now", so a done turn stays done.
                let kind = input["notification_type"].as_str().unwrap_or("");
                if kind != "idle_prompt" && s.state == "working" {
                    s.state = "waiting".into();
                }
            }
            // SessionEnd = the terminal was closed: same as finished (dropped later).
            "Stop" | "SessionEnd" => {
                if s.state != "done" && s.state != "idle" {
                    s.until = now;
                }
                if s.state != "idle" {
                    s.state = "done".into();
                    s.step = "Finished".into();
                }
            }
            _ => {}
        }
    }

    /// Sessions for the notch: "waiting" first (needs you), then "working", then the rest;
    /// newest first inside each group.
    pub fn list(&self) -> Vec<Session> {
        let rank = |s: &Session| match s.state.as_str() { "waiting" => 0, "working" => 1, _ => 2 };
        let mut v: Vec<Session> = self.map.values().cloned().collect();
        v.sort_by(|a, b| rank(a).cmp(&rank(b)).then(b.updated.cmp(&a.updated)));
        v
    }

    fn prune(&mut self, now: u64) {
        self.map.retain(|_, s| {
            let age = now.saturating_sub(s.updated);
            match s.state.as_str() {
                "working" | "waiting" => age < LOST_TTL_MS,
                _ => age < DONE_TTL_MS,
            }
        });
    }
}

/// Session key for an agent that sends no session id (Antigravity): one per folder.
pub fn folder_key(agent: &str, input: &Value) -> String {
    format!("{agent}:{}", input["cwd"].as_str().unwrap_or(""))
}

/// "C:\\code\\api-server" -> "api-server". Home folder and the desktop app's throwaway
/// "scratch-…" folders -> "" (the notch then names the row after your prompt, main.js).
/// Worktrees the desktop app makes ("…\\api-server\\.claude\\worktrees\\brave-otter" or
/// "…\\.claude-worktrees\\api-server\\brave-otter") -> the project, "api-server".
/// Some clients send the folder elsewhere, so also try `workspace.current_dir` /
/// `workspace_roots[0]` (Antigravity's) when `cwd` is missing.
pub(crate) fn folder_name(input: &Value) -> String {
    let cwd = ["cwd", "current_dir"].iter().find_map(|k| input[k].as_str().filter(|c| !c.is_empty()))
        .or_else(|| input["workspace"]["current_dir"].as_str())
        .or_else(|| input["workspace_roots"][0].as_str())
        .unwrap_or("");
    let parts: Vec<&str> = cwd.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    let name = match parts.iter().rposition(|p| *p == "worktrees" || *p == ".claude-worktrees") {
        Some(i) if parts[i] == ".claude-worktrees" => parts.get(i + 1).copied(),
        Some(i) if i >= 2 && parts[i - 1] == ".claude" => Some(parts[i - 2]),
        _ => parts.last().copied(),
    }
    .unwrap_or("");
    let is_home = !cwd.is_empty() && std::path::Path::new(cwd) == crate::usage::home_dir();
    if name.starts_with("scratch-") || is_home { String::new() } else { name.to_string() }
}

/// Your words without the hidden blocks some clients put in front: drops leading
/// `<tag …>…</tag>` blocks (e.g. <system-reminder>, <ide_selection>). A slash command
/// (<command-name>/review</command-name>) is shown as "/review". An unclosed tag at the
/// start = nothing real left ("").
pub(crate) fn clean_prompt(text: &str) -> String {
    let mut rest = text.trim_start();
    let mut command = "";
    while rest.starts_with('<') {
        let name: String = rest[1..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            break; // "<3 this" or "< 5": real text
        }
        let close = format!("</{name}>");
        let Some(end) = rest.find(&close) else { return command.to_string() };
        if name == "command-name" {
            let inner = &rest[..end];
            command = inner.rsplit('>').next().unwrap_or("").trim();
        }
        rest = rest[end + close.len()..].trim_start();
    }
    if rest.is_empty() { command.to_string() } else { rest.to_string() }
}

/// One short line for the current step, e.g. "Edit hover.rs" (same wording as the
/// approval cards, see approvals::summarize), max 60 characters.
fn step_text(input: &Value) -> String {
    short(&crate::approvals::summarize(input), 60)
}

/// First line, at most `max` characters ("…" when cut).
pub(crate) fn short(text: &str, max: usize) -> String {
    let line = text.trim().lines().next().unwrap_or("").trim();
    if line.chars().count() > max {
        line.chars().take(max - 1).collect::<String>() + "…"
    } else {
        line.to_string()
    }
}

/// Lines added/removed by one finished file tool (PostToolUse).
/// Best source: Claude's own diff in tool_response.structuredPatch (hunks whose lines
/// start with "+" or "-"). Without it: compare old/new text ourselves.
fn changed_lines(input: &Value) -> (u32, u32) {
    let tool = input["tool_name"].as_str().unwrap_or("");
    if !matches!(tool, "Edit" | "MultiEdit" | "Write") {
        return (0, 0);
    }
    if let Some(hunks) = input["tool_response"]["structuredPatch"].as_array() {
        if !hunks.is_empty() {
            let (mut a, mut r) = (0, 0);
            for line in hunks.iter().filter_map(|h| h["lines"].as_array()).flatten() {
                match line.as_str().and_then(|l| l.chars().next()) {
                    Some('+') => a += 1,
                    Some('-') => r += 1,
                    _ => {}
                }
            }
            return (a, r);
        }
    }
    let ti = &input["tool_input"];
    let s = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
    match tool {
        "Edit" => diff_lines(&s(ti, "old_string"), &s(ti, "new_string")),
        "MultiEdit" => ti["edits"].as_array().into_iter().flatten().fold((0, 0), |(a, r), e| {
            let (da, dr) = diff_lines(&s(e, "old_string"), &s(e, "new_string"));
            (a + da, r + dr)
        }),
        // A brand-new file: every line is added. (Overwrites come with a structuredPatch.)
        _ => (s(ti, "content").lines().count() as u32, 0),
    }
}

/// Rough line diff: drop the lines both texts share at the start and end; what's
/// left over is removed (old) / added (new). Good enough for a "+12 −3" badge.
fn diff_lines(old: &str, new: &str) -> (u32, u32) {
    let o: Vec<&str> = old.lines().collect();
    let n: Vec<&str> = new.lines().collect();
    let pre = o.iter().zip(&n).take_while(|(a, b)| a == b).count();
    let suf = o[pre..].iter().rev().zip(n[pre..].iter().rev()).take_while(|(a, b)| a == b).count();
    ((n.len() - pre - suf) as u32, (o.len() - pre - suf) as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn one(a: &Agents) -> Session {
        a.list().into_iter().next().unwrap()
    }

    #[test]
    fn agents_turn_flow() {
        let mut a = Agents::default();
        let k = "Claude:s1";
        a.apply(k, "Claude", "SessionStart", &json!({ "cwd": "C:\\code\\api-server" }), 1000);
        assert_eq!((one(&a).state.as_str(), one(&a).folder.as_str()), ("idle", "api-server"));
        a.apply(k, "Claude", "UserPromptSubmit", &json!({ "prompt": "fix the login bug\nmore" }), 2000);
        let s = one(&a);
        assert_eq!((s.state.as_str(), s.prompt.as_str(), s.since), ("working", "fix the login bug", 2000));
        a.apply(k, "Claude", "PreToolUse",
            &json!({ "tool_name": "Read", "tool_input": { "file_path": "/x/src/main.js" } }), 3000);
        assert_eq!(one(&a).step, "Read main.js");
        a.apply(k, "Claude", "PermissionRequest",
            &json!({ "tool_name": "Bash", "tool_input": { "command": "cargo test" } }), 4000);
        assert_eq!((one(&a).state.as_str(), one(&a).step.as_str()), ("waiting", "Run: cargo test"));
        // The finished step moved into the ticked-off list.
        assert_eq!(one(&a).steps, vec!["Read main.js".to_string()]);
        a.apply(k, "Claude", "PermissionDone", &json!({}), 5000);
        assert_eq!(one(&a).state, "working");
        a.apply(k, "Claude", "Stop", &json!({}), 9000);
        let s = one(&a);
        assert_eq!((s.state.as_str(), s.since, s.until), ("done", 2000, 9000));
        // Claude's "still waiting for your prompt" reminder doesn't wake a done turn.
        a.apply(k, "Claude", "Notification", &json!({ "notification_type": "idle_prompt" }), 9500);
        assert_eq!(one(&a).state, "done");
        // Gone 10 minutes after the last news (checked when the next event comes in).
        a.apply("Claude:s2", "Claude", "SessionStart", &json!({}), 9500 + DONE_TTL_MS);
        assert_eq!(a.list().len(), 1);
    }

    #[test]
    fn agents_waiting_sorted_first() {
        let mut a = Agents::default();
        a.apply("Claude:a", "Claude", "PreToolUse", &json!({ "tool_name": "Grep" }), 1);
        a.apply("Codex:b", "Codex", "PermissionRequest", &json!({ "tool_name": "Bash" }), 0);
        assert_eq!(a.list()[0].key, "Codex:b");
    }

    #[test]
    fn agents_count_lines() {
        let patch = json!({ "tool_name": "Edit", "tool_response": { "structuredPatch": [
            { "lines": [" keep", "-old", "+new", "+more"] }] } });
        assert_eq!(changed_lines(&patch), (2, 1));
        let edit = json!({ "tool_name": "Edit", "tool_input": {
            "old_string": "a\nb\nc", "new_string": "a\nB\nB2\nc" } });
        assert_eq!(changed_lines(&edit), (2, 1));
        let multi = json!({ "tool_name": "MultiEdit", "tool_input": { "edits": [
            { "old_string": "x", "new_string": "y" }, { "old_string": "", "new_string": "z" }] } });
        assert_eq!(changed_lines(&multi), (2, 1));
        let write = json!({ "tool_name": "Write", "tool_input": { "content": "1\n2\n3\n" } });
        assert_eq!(changed_lines(&write), (3, 0));
        assert_eq!(changed_lines(&json!({ "tool_name": "Read" })), (0, 0));
        assert_eq!(diff_lines("same", "same"), (0, 0));
    }

    #[test]
    fn agents_keep_last_steps() {
        let mut a = Agents::default();
        let k = "Claude:s2";
        a.apply(k, "Claude", "UserPromptSubmit", &json!({ "prompt": "go" }), 1000);
        for (i, f) in ["a.js", "b.js", "c.js", "d.js", "e.js"].iter().enumerate() {
            let t = json!({ "tool_name": "Read", "tool_input": { "file_path": f } });
            a.apply(k, "Claude", "PreToolUse", &t, 2000 + i as u64);
        }
        let s = one(&a);
        assert_eq!(s.step, "Read e.js");
        assert_eq!(s.steps, vec!["Read b.js", "Read c.js", "Read d.js"]);
        // A new prompt starts a fresh list.
        a.apply(k, "Claude", "UserPromptSubmit", &json!({ "prompt": "again" }), 9000);
        assert!(one(&a).steps.is_empty());
    }

    #[test]
    fn agents_prompt_without_hidden_tags() {
        let wrapped = "<system-reminder>\nYou are in the desktop app.\n</system-reminder>\n<ide_selection a=\"1\">x</ide_selection>  fix the login bug\nmore";
        assert_eq!(short(&clean_prompt(wrapped), 80), "fix the login bug");
        assert_eq!(clean_prompt("<system-reminder>only this</system-reminder>"), "");
        assert_eq!(clean_prompt("<system-reminder>never closed"), "");
        assert_eq!(clean_prompt("<command-name>/review</command-name>\n<command-message>review</command-message>"), "/review");
        assert_eq!(clean_prompt("<3 this app"), "<3 this app"); // not a tag
        // Nothing real left: the card keeps the previous prompt, never shows a tag.
        let mut a = Agents::default();
        a.apply("Claude:t", "Claude", "UserPromptSubmit", &json!({ "prompt": "first" }), 1);
        a.apply("Claude:t", "Claude", "UserPromptSubmit", &json!({ "prompt": "<system-reminder>x</system-reminder>" }), 2);
        assert_eq!(one(&a).prompt, "first");
    }

    #[test]
    fn agents_folder_fallbacks() {
        let f = |v: Value| folder_name(&v);
        assert_eq!(f(json!({ "cwd": "C:\\code\\api-server\\" })), "api-server");
        assert_eq!(f(json!({ "cwd": "C:\\code\\api-server\\.claude\\worktrees\\brave-otter" })), "api-server");
        assert_eq!(f(json!({ "cwd": "/home/me/.claude-worktrees/web/zen-lake" })), "web");
        assert_eq!(f(json!({ "cwd": "C:\\Users\\me\\scratch-1234" })), "");
        assert_eq!(f(json!({ "workspace": { "current_dir": "/x/notchy" } })), "notchy");
        assert_eq!(f(json!({ "cwd": "" , "workspace_roots": ["/y/site"] })), "site");
        assert_eq!(f(json!({})), "");
    }
}
