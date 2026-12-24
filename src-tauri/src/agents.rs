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
/// An MCP-only card ("Codex:mcp…", no hooks: only the agent's own post_status calls) that
/// says nothing for this long counts as finished: the agent may simply not have said "done".
const MCP_QUIET_MS: u64 = 10 * 60 * 1000;
/// A Codex / MCP-only card that says "Thinking…" and then hears NOTHING for this long was
/// most likely stopped in the agent's own window (older Codex sends no Interrupt hook, and
/// an untrusted Interrupt hook doesn't run). Shown as "Stopped"; any later event brings the
/// same turn back (timer kept). Claude cards are never touched: Claude always sends Stop.
const THINK_QUIET_MS: u64 = 60 * 1000;
/// Prompts the Codex DESKTOP APP sends by itself in hidden background threads (e.g. to
/// suggest your next message). Seen on the owner's PC (v0.1.4); the app is closed source and
/// its hook payload has no "internal" flag (codex-rs hooks/src/schema.rs
/// UserPromptSubmitCommandInput: only session_id, turn_id, cwd, model, prompt …), so we
/// match the text. Lower-case starts, checked against the trimmed prompt.
const HIDDEN_PROMPTS: [&str; 2] = [
    "this is an app-generated request",
    "app-generated request:",
];
/// "Needs you" lasts at most this long without news (approvals::WAIT_LIMIT + a little).
pub const WAITING_MS: u64 = 310 * 1000;
/// How many finished steps to remember per turn (the "≡ 5" steps list shows them all;
/// the count on the button is `steps.len()` + the current one).
const MAX_STEPS: usize = 30;
/// How much of the end of a transcript file we read for the answer / token count.
const TAIL_BYTES: u64 = 512 * 1024;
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
    /// While "waiting": when that stops counting as "needs you" (unix ms), the time Pipnotch
    /// gives up on an approval. Past it with no news, the notch shows it as working again,
    /// so a question answered somewhere we never heard about can't leave a stuck "!".
    pub wait_until: u64,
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
    /// Pipnotch's `read_messages` tool.
    pub queued: Vec<String>,
    /// While the agent's finished turn is held open for your reply: until when (unix ms).
    /// 0 = not held (a reply can't reach it, it's back at its own prompt).
    pub hold_until: u64,
    /// Claude only (reply.rs): its finished turn can still be woken by a reply from the
    /// notch until then (unix ms); 0 = not now. Fed by the background Stop hook.
    pub wake_until: u64,
    /// This session has a working wake hook (seen once), so the turn is never held open.
    #[serde(skip)]
    pub wakeable: bool,
    /// A question the agent asked with Pipnotch's `ask_user` tool (mcp.rs), waiting for you.
    pub ask: Option<Ask>,
    /// Claude's own multiple-choice question (AskUserQuestion, question.rs), if one is open.
    pub quiz: Option<crate::question::Quiz>,
    /// The agent's final answer of the last finished turn (Stop's `last_assistant_message`,
    /// else the last text in its transcript), shortened. "" while working / unknown.
    pub answer: String,
    /// How much the conversation holds right now, in tokens (the transcript's LAST usage:
    /// input + cache + output). 0 = unknown. Not a running total.
    pub tokens: u64,
    /// The model's context size when the transcript says it (Codex), else 0.
    pub context_max: u64,
    /// Plan progress from the agent's to-do list (Claude's TodoWrite): done / all. 0/0 = none.
    pub plan_done: u32,
    pub plan_total: u32,
    /// The project folder's full path (for opening files the answer links to). Not sent.
    #[serde(skip)]
    pub cwd: String,
    /// Set when THINK_QUIET_MS marked it "Stopped": the next event resumes the same turn.
    #[serde(skip)]
    pub quiet_stopped: bool,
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
    /// Sessions that are the Codex app's hidden background turns (key → last heard, ms).
    /// Their later events (tools, Stop) are ignored too, so they never become a card.
    hidden: HashMap<String, u64>,
}

/// One of the Codex desktop app's own background prompts (not something you typed)?
pub fn is_hidden_prompt(prompt: &str) -> bool {
    let p = prompt.trim_start().to_lowercase();
    HIDDEN_PROMPTS.iter().any(|h| p.starts_with(h))
}

/// Is this session one of those hidden background turns (approvals.rs skips its pop-ups)?
pub fn is_hidden(key: &str) -> bool {
    AGENTS.lock().unwrap().as_ref().is_some_and(|a| a.hidden.contains_key(key))
}

/// When a "Thinking…" card with no news should count as stopped (None = never).
fn quiet_deadline(s: &Session) -> Option<u64> {
    let watched = s.agent == "Codex" || s.key.contains(":mcp");
    (watched && s.state == "working" && s.step == "Thinking…").then_some(s.updated + THINK_QUIET_MS)
}

/// The one quiet check: a single sleeping thread, only while some card is "Thinking…" (no
/// ticking timer; nothing runs when no card is thinking). It wakes at the earliest
/// deadline, applies it (prune), sends the list, and ends when nothing is left to watch.
static QUIET_ARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn arm_quiet_check() {
    use std::sync::atomic::Ordering;
    if QUIET_ARMED.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return; // already waiting
    }
    std::thread::spawn(|| loop {
        let next = {
            let guard = AGENTS.lock().unwrap();
            guard.as_ref().and_then(|a| a.map.values().filter_map(quiet_deadline).min())
        };
        let Some(next) = next else {
            // Checked again under the lock, so a card that started thinking meanwhile is
            // never missed (it re-arms after we let go of the flag).
            let guard = AGENTS.lock().unwrap();
            let still = guard.as_ref().is_some_and(|a| a.map.values().any(|s| quiet_deadline(s).is_some()));
            if !still {
                QUIET_ARMED.store(false, Ordering::SeqCst);
                return;
            }
            continue;
        };
        std::thread::sleep(std::time::Duration::from_millis(next.saturating_sub(now_ms()) + 200));
        let list = {
            let mut guard = AGENTS.lock().unwrap();
            let Some(a) = guard.as_mut() else { continue };
            if !a.stop_quiet(now_ms()) {
                continue;
            }
            a.list()
        };
        if let Some(app) = APP.get() {
            let _ = app.emit("agents", list);
        }
    });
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
    // Token count + final answer come from the agent's own transcript file (read outside
    // the lock: only its last 512 KB, and only after a tool step or at the end of a turn).
    let tail = match event {
        "PostToolUse" | "Stop" => input["transcript_path"].as_str().and_then(read_tail),
        _ => None,
    };
    let list = {
        let mut guard = AGENTS.lock().unwrap();
        let agents = guard.get_or_insert_with(Agents::default);
        agents.apply(key, agent, event, input, now_ms());
        if let (Some(t), Some(s)) = (tail, agents.map.get_mut(key)) {
            apply_transcript(s, &transcript_info(&t), event == "Stop");
        }
        agents.list()
    };
    if list.iter().any(|s| quiet_deadline(s).is_some()) {
        arm_quiet_check();
    }
    let _ = app.emit("agents", list);
    // A new prompt typed in Claude's own window / session closed: the last turn's wake hook
    // (reply.rs) has nothing to wait for any more.
    if matches!(event, "UserPromptSubmit" | "SessionEnd") {
        crate::reply::release_wake(key);
    }
    // A question that got answered in Claude's window (or a turn that moved on): a hook
    // still held for it in the notch lets go (question.rs).
    if matches!(event, "UserPromptSubmit" | "SessionEnd" | "Stop" | "Interrupt")
        || (event == "PostToolUse" && input["tool_name"] == "AskUserQuestion")
    {
        crate::question::done(key);
    }
}

/// The pop-up on the small pill ("Claude finished · fix login bug", main.js `claude-alert`).
/// Every alert carries its OWN agent + session key + detail, so when two agents finish at
/// once the notch can queue them and never paint one's text with the other's mark/colour.
pub fn alert(app: &AppHandle, kind: &str, agent: &str, key: Option<&str>, project: &str, message: &str) {
    let detail = key.map(alert_detail).unwrap_or_default();
    let _ = app.emit("claude-alert", alert_json(kind, agent, key, project, message, &detail));
}

/// What that session was doing: your last prompt (shortened), "" if unknown. The notch only
/// shows it when it fits on the pill's one line.
fn alert_detail(key: &str) -> String {
    let guard = AGENTS.lock().unwrap();
    guard.as_ref().and_then(|a| a.map.get(key)).map(|s| short(&s.prompt, 80)).unwrap_or_default()
}

pub(crate) fn alert_json(kind: &str, agent: &str, key: Option<&str>, project: &str, message: &str, detail: &str) -> Value {
    serde_json::json!({
        "kind": kind,
        "agent": agent,
        // no session id (e.g. an old hook): one per agent, still never mixed with another agent
        "key": key.map(str::to_string).unwrap_or_else(|| format!("{agent}:?")),
        "project": project,
        "message": message,
        "detail": detail,
    })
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
    if list.iter().any(|s| quiet_deadline(s).is_some()) {
        arm_quiet_check();
    }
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

/// The ✕ on a finished session: forget it now (it comes back if the agent sends news).
#[tauri::command]
pub fn agent_dismiss(key: String, app: AppHandle) {
    crate::reply::drafting(&key, false); // a turn held for a reply stops now
    crate::reply::release_wake(&key);
    crate::question::done(&key);
    let list = {
        let mut guard = AGENTS.lock().unwrap();
        let agents = guard.get_or_insert_with(Agents::default);
        agents.map.remove(&key);
        agents.list()
    };
    let _ = app.emit("agents", list);
}

/// A file the agent's answer links to, if Pipnotch may show it: it exists and sits inside that
/// session's project folder (relative links are read from there). Never outside it.
pub(crate) fn linked_file(cwd: &str, link: &str) -> Option<std::path::PathBuf> {
    if cwd.is_empty() {
        return None;
    }
    // file:///C:/x/y.rs → C:/x/y.rs ; file:///home/x → /home/x
    let link = match link.strip_prefix("file://") {
        Some(rest) if rest.len() > 2 && rest.as_bytes()[2] == b':' && rest.starts_with('/') => &rest[1..],
        Some(rest) => rest,
        None => link,
    };
    let link = link.split('#').next().unwrap_or("").replace("%20", " ");
    // "src/main.js:12" (line number) → "src/main.js"
    let link = match link.rsplit_once(':') {
        Some((p, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && p.len() > 2 => p.to_string(),
        _ => link,
    };
    if link.trim().is_empty() {
        return None;
    }
    let root = std::fs::canonicalize(cwd).ok()?;
    let path = std::fs::canonicalize(root.join(link.trim())).ok()?;
    path.starts_with(&root).then_some(path)
}

/// A file link in the answer was clicked: show it in Explorer (selected, never run).
#[tauri::command]
pub fn agent_reveal(key: String, path: String) -> Result<(), String> {
    let cwd = with_list(|l| l.iter().find(|s| s.key == key).map(|s| s.cwd.clone())).unwrap_or_default();
    let file = linked_file(&cwd, &path).ok_or("Not a file in this project")?;
    crate::pdf::reveal(&file).map_err(|e| e.to_string())
}

impl Agents {
    pub fn apply(&mut self, key: &str, agent: &str, event: &str, input: &Value, now: u64) {
        self.prune(now);
        // The Codex app's hidden background turns: never a card. A real prompt later in the
        // same thread (not expected, but cheap to allow) makes it a normal session again.
        if agent == "Codex" {
            let prompt = input["prompt"].as_str().unwrap_or("");
            if event == "UserPromptSubmit" {
                if is_hidden_prompt(prompt) {
                    self.map.remove(key);
                    self.hidden.insert(key.to_string(), now);
                    return;
                }
                self.hidden.remove(key);
            }
            if let Some(t) = self.hidden.get_mut(key) {
                *t = now;
                return;
            }
        }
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
                wait_until: 0,
                since: now,
                until: 0,
                updated: now,
                added: 0,
                removed: 0,
                queued: Vec::new(),
                hold_until: 0,
                wake_until: 0,
                wakeable: false,
                ask: None,
                quiz: None,
                answer: String::new(),
                tokens: 0,
                context_max: 0,
                plan_done: 0,
                plan_total: 0,
                cwd: String::new(),
                quiet_stopped: false,
            });
        }
        let s = self.map.get_mut(key).unwrap();
        s.updated = now;
        let folder = folder_name(input);
        if !folder.is_empty() {
            s.folder = folder;
        }
        if let Some(cwd) = input["cwd"].as_str().filter(|c| !c.is_empty()) {
            s.cwd = cwd.to_string();
        }
        // A turn starts (again) when work shows up while we thought it was resting.
        let wait = |s: &mut Session| {
            s.state = "waiting".into();
            s.wait_until = now + WAITING_MS;
        };
        // News after the quiet check said "Stopped": it was only thinking long. Same turn.
        if std::mem::take(&mut s.quiet_stopped) && s.state == "done"
            && !matches!(event, "UserPromptSubmit" | "Stop" | "SessionEnd" | "Interrupt" | "SessionStart")
        {
            s.state = "working".into();
            s.step = "Thinking…".into();
            s.until = 0;
        }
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
                s.answer.clear();
                s.quiz = None;
            }
            "PreToolUse" => {
                start_turn(s);
                if let Some((done, all)) = plan_progress(input) {
                    (s.plan_done, s.plan_total) = (done, all);
                }
                new_step(s, step_text(input));
                // Claude's own question: show it read-only at once; the PermissionRequest
                // that follows makes it clickable (question.rs). Covers clients that don't
                // send that request.
                if input["tool_name"] == "AskUserQuestion" {
                    s.quiz = crate::question::preview(&input["tool_input"]);
                    wait(s);
                }
            }
            "PostToolUse" => {
                start_turn(s);
                // Its question got answered (in the notch or in Claude's own window).
                if input["tool_name"] == "AskUserQuestion" {
                    s.quiz = None;
                }
                let (a, r) = changed_lines(input);
                s.added += a;
                s.removed += r;
            }
            // Asking you something (approval card, Codex/Antigravity card, Notification).
            "PermissionRequest" => {
                start_turn(s);
                wait(s);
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
                // "permission_prompt": PermissionRequest already said so, and this one can
                // come LATE (after you answered in Claude's window): it must not mark the
                // session again (owner's stuck "!").
                let kind = input["notification_type"].as_str().unwrap_or("");
                if !matches!(kind, "idle_prompt" | "permission_prompt") && s.state == "working" {
                    wait(s);
                }
            }
            // You pressed Stop in Codex (Interrupt hook): ended, but not "Finished", and
            // there's no answer to show.
            "Interrupt" => {
                if s.state != "done" && s.state != "idle" {
                    s.until = now;
                }
                if s.state != "idle" {
                    s.state = "done".into();
                    s.step = "Stopped".into();
                }
                s.quiz = None;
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
                s.quiz = None;
                // Codex and newer Claude Code send the final answer with Stop.
                if let Some(text) = input["last_assistant_message"].as_str().filter(|t| !t.trim().is_empty()) {
                    s.answer = answer_text(text);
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

    /// Thinking-and-silent cards → "Stopped" (see THINK_QUIET_MS). True if any changed.
    fn stop_quiet(&mut self, now: u64) -> bool {
        let mut changed = false;
        for s in self.map.values_mut() {
            if quiet_deadline(s).is_some_and(|d| now >= d) {
                s.state = "done".into();
                s.step = "Stopped".into();
                s.until = s.updated;
                s.quiet_stopped = true;
                changed = true;
            }
        }
        changed
    }

    fn prune(&mut self, now: u64) {
        self.stop_quiet(now);
        self.hidden.retain(|_, t| now.saturating_sub(*t) < DONE_TTL_MS);
        for s in self.map.values_mut() {
            let quiet = now.saturating_sub(s.updated) > MCP_QUIET_MS;
            if quiet && s.state == "working" && s.key.contains(":mcp") {
                s.state = "done".into();
                s.step = "Finished".into();
                s.until = s.updated;
            }
        }
        self.map.retain(|_, s| {
            let age = now.saturating_sub(s.updated);
            match s.state.as_str() {
                "working" | "waiting" => age < LOST_TTL_MS,
                _ => age < DONE_TTL_MS,
            }
        });
    }
}

/// What we learn from the end of a transcript: the last token usage and the last text the
/// agent wrote.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct TranscriptInfo {
    pub tokens: u64,
    pub context_max: u64,
    pub last_text: String,
}

/// Put what the transcript says into the session. The answer is only taken at Stop, and
/// only if Stop didn't bring one itself (`last_assistant_message` is the better source).
fn apply_transcript(s: &mut Session, t: &TranscriptInfo, stop: bool) {
    if t.tokens > 0 {
        s.tokens = t.tokens;
    }
    if t.context_max > 0 {
        s.context_max = t.context_max;
    }
    if stop && s.answer.is_empty() && !t.last_text.trim().is_empty() {
        s.answer = answer_text(&t.last_text);
    }
}

/// The last `TAIL_BYTES` of a file as text (cut lines at the start are skipped later).
fn read_tail(path: &str) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL_BYTES))).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

/// Walk the transcript lines from the end (JSONL, one event per line).
/// Claude Code: {"type":"assistant","message":{"content":[{"type":"text","text":…}],
///   "usage":{"input_tokens","cache_creation_input_tokens","cache_read_input_tokens","output_tokens"}}}
/// Codex: {"type":"event_msg","payload":{"type":"token_count","info":{"last_token_usage":
///   {"total_tokens"},"model_context_window"}}} and {"payload":{"type":"agent_message","message":…}}.
/// Lines that don't parse (the cut first line, other events) are skipped.
pub(crate) fn transcript_info(tail: &str) -> TranscriptInfo {
    let mut out = TranscriptInfo::default();
    for line in tail.lines().rev() {
        if out.tokens > 0 && !out.last_text.is_empty() {
            break;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        let msg = &v["message"];
        if v["type"] == "assistant" && !v["isSidechain"].as_bool().unwrap_or(false) {
            let u = &msg["usage"];
            if out.tokens == 0 && u.is_object() {
                out.tokens = ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens"]
                    .iter().map(|k| u[k].as_u64().unwrap_or(0)).sum();
            }
            if out.last_text.is_empty() {
                let text: Vec<&str> = msg["content"].as_array().into_iter().flatten()
                    .filter(|c| c["type"] == "text").filter_map(|c| c["text"].as_str()).collect();
                out.last_text = text.join("\n");
            }
        }
        let p = &v["payload"];
        if p["type"] == "token_count" && out.tokens == 0 {
            let info = &p["info"];
            let last = &info["last_token_usage"];
            out.tokens = last["total_tokens"].as_u64()
                .unwrap_or_else(|| last["input_tokens"].as_u64().unwrap_or(0) + last["output_tokens"].as_u64().unwrap_or(0));
            out.context_max = info["model_context_window"].as_u64().unwrap_or(0);
        }
        if p["type"] == "agent_message" && out.last_text.is_empty() {
            out.last_text = p["message"].as_str().unwrap_or("").to_string();
        }
    }
    out
}

/// The final answer for the card: markdown marks dropped, blank lines squeezed, at most
/// 600 characters (the card shows 2 lines, "Show more" up to about 8).
/// The final answer as the agent wrote it (markdown kept: the notch turns links, `code` and
/// **bold** into simple text itself, see `agentMarkdown` in main.js). Only trimmed, empty
/// lines dropped, and cut at 1200 characters (cut on a line end when possible).
pub(crate) fn answer_text(text: &str) -> String {
    let all: String = text.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join("\n");
    if all.chars().count() <= 1200 {
        return all;
    }
    let cut: String = all.chars().take(1199).collect();
    let cut = match cut.rfind('\n') { Some(i) if i > 600 => cut[..i].to_string(), _ => cut };
    cut + "…"
}

/// Claude's TodoWrite: (finished, all) items in its to-do list.
fn plan_progress(input: &Value) -> Option<(u32, u32)> {
    if input["tool_name"] != "TodoWrite" {
        return None;
    }
    let todos = input["tool_input"]["todos"].as_array()?;
    let done = todos.iter().filter(|t| t["status"] == "completed").count();
    Some((done as u32, todos.len() as u32))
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
    if input["tool_name"] == "AskUserQuestion" {
        let q = input["tool_input"]["questions"][0]["question"].as_str().unwrap_or("");
        return short(&format!("Question: {q}"), 60);
    }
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

    #[test]
    fn agents_alert_carries_its_own_agent_and_session() {
        // Two agents finishing together: each pop-up names its own agent + session, so the
        // notch (main.js pushAgentAlert) can queue them and never mix mark/colour/text.
        let c = alert_json("done", "Claude", Some("Claude:1"), "web", "Finished", "Fix the login bug");
        let x = alert_json("done", "Codex", Some("Codex:2"), "Codex · api", "Finished", "");
        assert_eq!((c["agent"].as_str(), c["key"].as_str(), c["detail"].as_str()), (Some("Claude"), Some("Claude:1"), Some("Fix the login bug")));
        assert_eq!((x["agent"].as_str(), x["key"].as_str(), x["kind"].as_str()), (Some("Codex"), Some("Codex:2"), Some("done")));
        // no session id: still one key per agent, never shared between agents
        assert_eq!(alert_json("waiting", "Codex", None, "", "", "")["key"], "Codex:?");
        assert_ne!(alert_json("waiting", "Claude", None, "", "", "")["key"], "Codex:?");
    }

    fn one(a: &Agents) -> Session {
        a.list().into_iter().next().unwrap()
    }

    #[test]
    fn agents_codex_app_hidden_turns_never_show() {
        let mut a = Agents::default();
        let k = "Codex:ghost";
        a.apply(k, "Codex", "SessionStart", &json!({ "cwd": "C:\\code\\app" }), 1);
        a.apply(k, "Codex", "UserPromptSubmit", &json!({ "prompt":
            "  This is an app-generated request for a suggested next user message. Reply with…" }), 2);
        assert!(a.list().is_empty());
        assert!(a.hidden.contains_key(k));
        // Its later events don't bring it back.
        a.apply(k, "Codex", "PreToolUse", &json!({ "tool_name": "Bash" }), 3);
        a.apply(k, "Codex", "Stop", &json!({ "last_assistant_message": "Try: add tests" }), 4);
        assert!(a.list().is_empty());
        // A real Codex chat right next to it shows as usual.
        a.apply("Codex:real", "Codex", "UserPromptSubmit", &json!({ "prompt": "fix the login bug" }), 5);
        assert_eq!(a.list().len(), 1);
        // Claude's cards never go through this filter (Claude unchanged).
        a.apply("Claude:c", "Claude", "UserPromptSubmit", &json!({ "prompt": "This is an app-generated request x" }), 6);
        assert_eq!(a.list().len(), 2);
        assert!(is_hidden_prompt("APP-GENERATED REQUEST: suggest a title"));
        assert!(!is_hidden_prompt("please handle this app-generated request bug"));
        // Forgotten after a while.
        a.apply("Codex:real", "Codex", "PreToolUse", &json!({}), 10 + DONE_TTL_MS);
        assert!(a.hidden.is_empty());
    }

    #[test]
    fn agents_codex_interrupt_stops_the_card() {
        let mut a = Agents::default();
        let k = "Codex:t";
        a.apply(k, "Codex", "UserPromptSubmit", &json!({ "prompt": "go" }), 1000);
        a.apply(k, "Codex", "Interrupt", &json!({}), 5000);
        let s = one(&a);
        assert_eq!((s.state.as_str(), s.step.as_str(), s.until), ("done", "Stopped", 5000));
        // Next prompt: a normal new turn.
        a.apply(k, "Codex", "UserPromptSubmit", &json!({ "prompt": "again" }), 6000);
        assert_eq!((one(&a).state.as_str(), one(&a).since), ("working", 6000));
    }

    #[test]
    fn agents_quiet_thinking_codex_marked_stopped() {
        let mut a = Agents::default();
        a.apply("Codex:q", "Codex", "UserPromptSubmit", &json!({ "prompt": "go" }), 1000);
        a.apply("Claude:q", "Claude", "UserPromptSubmit", &json!({ "prompt": "go" }), 1000);
        assert!(!a.stop_quiet(1000 + THINK_QUIET_MS - 1));
        assert!(a.stop_quiet(1000 + THINK_QUIET_MS));
        let codex = a.map["Codex:q"].clone();
        assert_eq!((codex.state.as_str(), codex.step.as_str(), codex.until), ("done", "Stopped", 1000));
        // Claude is never touched (it always sends Stop).
        assert_eq!(a.map["Claude:q"].state, "working");
        // A running tool is not "thinking": a long command is never cut off.
        a.apply("Codex:q", "Codex", "PreToolUse", &json!({ "tool_name": "Bash", "tool_input": { "command": "cargo test" } }), 70_000);
        let s = a.map["Codex:q"].clone();
        // ... and that late event brought the SAME turn back (timer kept).
        assert_eq!((s.state.as_str(), s.since, s.until), ("working", 1000, 0));
        assert!(!a.stop_quiet(70_000 + 10 * THINK_QUIET_MS));
        // MCP-only cards too.
        a.apply("Codex:mcp:app", "Codex", "Touch", &json!({}), 1);
        let s = a.map.get_mut("Codex:mcp:app").unwrap();
        (s.state, s.step) = ("working".into(), "Thinking…".into());
        assert!(a.stop_quiet(1 + THINK_QUIET_MS));
        assert_eq!(a.map["Codex:mcp:app"].step, "Stopped");
    }

    /// Two Claude + two Codex sessions (+ a Codex app ghost turn and an MCP-only card) with
    /// their hook events interleaved: every card keeps its own prompt / steps / state, no
    /// stuck "Thinking", no stuck "!" (waiting), Claude's flow exactly as before.
    #[test]
    fn agents_claude_and_codex_interleaved() {
        let mut a = Agents::default();
        let (c1, c2, x1, x2, g) = ("Claude:c1", "Claude:c2", "Codex:x1", "Codex:x2", "Codex:ghost");
        let bash = |cmd: &str| json!({ "tool_name": "Bash", "tool_input": { "command": cmd } });
        let shell = |cmd: &str| json!({ "tool_name": "shell", "tool_input": { "command": cmd } });
        let get = |a: &Agents, k: &str| a.map[k].clone();
        let mut t = 1000;
        let mut tick = |n: u64| { t += n; t };

        for (k, ag, dir) in [(c1, "Claude", "C:\\code\\api"), (x1, "Codex", "C:\\code\\web"),
                             (c2, "Claude", "C:\\code\\docs"), (x2, "Codex", "C:\\code\\cli")] {
            a.apply(k, ag, "SessionStart", &json!({ "cwd": dir }), tick(10));
        }
        a.apply(x1, "Codex", "UserPromptSubmit", &json!({ "prompt": "codex one" }), tick(10));
        a.apply(c1, "Claude", "UserPromptSubmit", &json!({ "prompt": "claude one" }), tick(10));
        a.apply(g, "Codex", "UserPromptSubmit", &json!({ "prompt": "This is an app-generated request for a suggested next user message" }), tick(10));
        a.apply(x2, "Codex", "UserPromptSubmit", &json!({ "prompt": "codex two" }), tick(10));
        a.apply(c2, "Claude", "UserPromptSubmit", &json!({ "prompt": "claude two" }), tick(10));
        a.apply(c1, "Claude", "PreToolUse", &bash("cargo test"), tick(10));
        a.apply(g, "Codex", "PreToolUse", &shell("ghost"), tick(10));
        a.apply(x1, "Codex", "PreToolUse", &shell("npm run build"), tick(10));
        a.apply(c1, "Claude", "PostToolUse", &bash("cargo test"), tick(10));
        a.apply(x1, "Codex", "PostToolUse", &shell("npm run build"), tick(10));
        // Both a Claude and a Codex session ask you.
        a.apply(c1, "Claude", "PermissionRequest", &bash("rm -rf target"), tick(10));
        a.apply(x2, "Codex", "PermissionRequest", &shell("git push"), tick(10));
        // MCP-only Codex card (Basic level, post_status) in its own folder.
        a.apply("Codex:mcp:lib", "Codex", "Touch", &Value::Null, tick(10));
        a.map.get_mut("Codex:mcp:lib").unwrap().step = "Running the tests".into();
        a.map.get_mut("Codex:mcp:lib").unwrap().state = "working".into();

        // 5 cards (ghost hidden), each with its own prompt / folder / step.
        assert_eq!(a.list().len(), 5);
        assert!(!a.map.contains_key(g));
        for (k, prompt, folder) in [(c1, "claude one", "api"), (c2, "claude two", "docs"), (x1, "codex one", "web"), (x2, "codex two", "cli")] {
            assert_eq!((get(&a, k).prompt.as_str(), get(&a, k).folder.as_str()), (prompt, folder), "{k}");
        }
        assert_eq!(get(&a, c1).step, "Run: rm -rf target");
        assert_eq!(get(&a, c1).steps, ["Run: cargo test"]);
        assert_eq!(get(&a, x1).steps.len(), 0);
        assert!(get(&a, x1).step.contains("npm run build"));
        assert!(!get(&a, x2).steps.iter().any(|s| s.contains("ghost")) && !get(&a, x1).step.contains("ghost"));
        // "Needs you" first: exactly the two that asked.
        let waiting: Vec<String> = a.list().iter().filter(|s| s.state == "waiting").map(|s| s.key.clone()).collect();
        assert_eq!(waiting.len(), 2);
        assert!(waiting.contains(&c1.to_string()) && waiting.contains(&x2.to_string()));

        // Claude's allowed in the notch; Codex's user presses Stop in Codex (Interrupt): no "!" left.
        a.apply(c1, "Claude", "PermissionDone", &Value::Null, tick(10));
        a.apply(x2, "Codex", "Interrupt", &json!({}), tick(10));
        assert_eq!(get(&a, c1).state, "working");
        assert_eq!((get(&a, x2).state.as_str(), get(&a, x2).step.as_str()), ("done", "Stopped"));
        assert!(a.list().iter().all(|s| s.state != "waiting"));
        // A late Claude "permission_prompt" notification must not bring the "!" back.
        a.apply(c1, "Claude", "Notification", &json!({ "notification_type": "permission_prompt" }), tick(10));
        assert_eq!(get(&a, c1).state, "working");

        // A long silence: the thinking Claude card (c2) is left alone; nothing else is thinking.
        let late = t + THINK_QUIET_MS * 3;
        a.stop_quiet(late);
        assert_eq!((get(&a, c2).state.as_str(), get(&a, c2).step.as_str()), ("working", "Thinking…"));
        assert_eq!(get(&a, x1).state, "working"); // running a tool: never cut off
        // Codex x1 thinks again after a reply, then goes silent (stopped, no hook) → Stopped.
        let mut t = late;
        a.apply(x1, "Codex", "UserPromptSubmit", &json!({ "prompt": "codex one more" }), { t += 10; t });
        assert!(a.stop_quiet(t + THINK_QUIET_MS));
        assert_eq!(get(&a, x1).step, "Stopped");
        assert_eq!(get(&a, c2).state, "working");

        // Both Claude turns and the ghost finish; answers stay with their own cards.
        a.apply(c2, "Claude", "Stop", &json!({ "last_assistant_message": "Docs done." }), { t += 10; t });
        a.apply(g, "Codex", "Stop", &json!({ "last_assistant_message": "ghost answer" }), { t += 10; t });
        a.apply(c1, "Claude", "Stop", &json!({ "last_assistant_message": "Tests pass." }), { t += 10; t });
        assert_eq!(get(&a, c1).answer, "Tests pass.");
        assert_eq!(get(&a, c2).answer, "Docs done.");
        assert_eq!(get(&a, c1).step, "Finished");
        assert!(a.list().iter().all(|s| s.answer != "ghost answer"));
        assert!(!a.map.contains_key(g));
        // x2 starts a new turn: fresh card, old "Stopped" gone.
        a.apply(x2, "Codex", "UserPromptSubmit", &json!({ "prompt": "codex two again" }), { t += 10; t });
        let s = get(&a, x2);
        assert_eq!((s.state.as_str(), s.step.as_str(), s.prompt.as_str(), s.since), ("working", "Thinking…", "codex two again", t));
        a.apply(x2, "Codex", "Stop", &json!({ "last_assistant_message": "Pushed." }), { t += 10; t });
        assert_eq!((get(&a, x2).step.as_str(), get(&a, x2).answer.as_str()), ("Finished", "Pushed."));
        assert_eq!(a.list().len(), 5);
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
    fn agents_needs_you_clears() {
        // Owner's stuck "!": permission pending → answered in Claude's window → PostToolUse.
        let mut a = Agents::default();
        let ask = json!({ "tool_name": "AskUserQuestion", "tool_input": { "questions": [
            { "question": "Color?", "options": [{ "label": "Blue" }] }] } });
        a.apply("Claude:n", "Claude", "PreToolUse", &ask, 1000);
        a.apply("Claude:n", "Claude", "PermissionRequest", &ask, 1100);
        let s = one(&a);
        assert_eq!((s.state.as_str(), s.wait_until), ("waiting", 1100 + WAITING_MS));
        assert!(s.quiz.is_some());
        a.apply("Claude:n", "Claude", "PostToolUse", &ask, 5000);
        assert_eq!((one(&a).state.as_str(), one(&a).quiz.is_none()), ("working", true));
        // A LATE "needs your permission" notification must not mark it again.
        a.apply("Claude:n", "Claude", "Notification", &json!({ "notification_type": "permission_prompt" }), 5100);
        assert_eq!(one(&a).state, "working");
        // Any later event clears a pending one too (new prompt / stop).
        for ev in ["UserPromptSubmit", "Stop"] {
            a.apply("Claude:n", "Claude", "PermissionRequest", &json!({ "tool_name": "Bash" }), 6000);
            a.apply("Claude:n", "Claude", ev, &json!({}), 6100);
            assert_ne!(one(&a).state, "waiting", "{ev}");
        }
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
        assert_eq!(s.steps, vec!["Read a.js", "Read b.js", "Read c.js", "Read d.js"]);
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
    fn agents_transcript_tokens_and_answer() {
        // Claude: cut first line, an older turn, the last assistant line wins.
        let tail = [
            "t\":1}",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"old"}],"usage":{"input_tokens":1}}}"#,
            r#"{"type":"user","message":{"content":"x"}}"#,
            r###"{"type":"assistant","message":{"content":[{"type":"text","text":"## Done\nThe **battery** shows `min`."}],"usage":{"input_tokens":200,"cache_creation_input_tokens":1000,"cache_read_input_tokens":60000,"output_tokens":0}}}"###,
        ].join("\n");
        let t = transcript_info(&tail);
        assert_eq!(t.tokens, 61200);
        // markdown kept: the notch formats it (agentMarkdown in main.js)
        assert_eq!(answer_text(&t.last_text), "## Done\nThe **battery** shows `min`.");
        let long = "line\n".repeat(400);
        assert!(answer_text(&long).ends_with("line…") && answer_text(&long).chars().count() <= 1200);
        // Codex rollout file.
        let codex = [
            r#"{"type":"event_msg","payload":{"type":"agent_message","message":"All tests pass."}}"#,
            r#"{"type":"event_msg","payload":{"type":"token_count","info":{"last_token_usage":{"total_tokens":42000},"model_context_window":272000}}}"#,
        ].join("\n");
        let c = transcript_info(&codex);
        assert_eq!((c.tokens, c.context_max, c.last_text.as_str()), (42000, 272000, "All tests pass."));
        // Stop's own answer beats the transcript; a new prompt clears it.
        let mut a = Agents::default();
        a.apply("Claude:x", "Claude", "UserPromptSubmit", &json!({ "prompt": "go" }), 1);
        a.apply("Claude:x", "Claude", "Stop", &json!({ "last_assistant_message": "Fixed it." }), 2);
        let s = a.map.get_mut("Claude:x").unwrap();
        apply_transcript(s, &t, true);
        assert_eq!((s.answer.as_str(), s.tokens), ("Fixed it.", 61200));
        a.apply("Claude:x", "Claude", "UserPromptSubmit", &json!({ "prompt": "more" }), 3);
        assert_eq!(one(&a).answer, "");
    }

    #[test]
    fn agents_plan_from_todowrite() {
        let mut a = Agents::default();
        let todos = json!({ "tool_name": "TodoWrite", "tool_input": { "todos": [
            { "content": "a", "status": "completed" }, { "content": "b", "status": "in_progress" },
            { "content": "c", "status": "pending" }] } });
        a.apply("Claude:p", "Claude", "PreToolUse", &todos, 1);
        assert_eq!((one(&a).plan_done, one(&a).plan_total), (1, 3));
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

    #[test]
    fn agents_linked_file_stays_in_project() {
        let d = std::env::temp_dir().join(format!("notchy-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src")).unwrap();
        std::fs::write(d.join("src").join("main.js"), "x").unwrap();
        std::fs::write(d.with_extension("secret"), "x").unwrap();
        let cwd = d.to_string_lossy().to_string();
        let main = std::fs::canonicalize(d.join("src").join("main.js")).unwrap();
        assert_eq!(linked_file(&cwd, "src/main.js"), Some(main.clone()));
        assert_eq!(linked_file(&cwd, "src/main.js:12"), Some(main.clone())); // line number
        assert_eq!(linked_file(&cwd, &main.to_string_lossy()), Some(main.clone())); // absolute, inside
        assert_eq!(linked_file(&cwd, &format!("file://{}", main.to_string_lossy())), Some(main));
        let outside = format!("../{}", d.with_extension("secret").file_name().unwrap().to_string_lossy());
        assert_eq!(linked_file(&cwd, &outside), None); // outside the project
        assert_eq!(linked_file(&cwd, "src/missing.js"), None);
        assert_eq!(linked_file("", "src/main.js"), None); // no project folder known
        let _ = std::fs::remove_file(d.with_extension("secret"));
    }
}
