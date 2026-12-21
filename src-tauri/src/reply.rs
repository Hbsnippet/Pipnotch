//! Two-way Agents card: you can talk BACK to a coding agent from the notch.
//!
//! Three ways a message you type reaches the agent (no terminal needed):
//! 1. The agent finished its turn and Notchy is holding that turn open (the Stop hook is
//!    still waiting for our answer). We answer {"decision":"block","reason": <your text>}
//!    and Claude Code / Codex keep going with your text as the next instruction.
//!    We hold a Stop only when it's useful: you're typing in the reply box right then
//!    (up to `DRAFT_HOLD`), or Settings → Agents "Wait for a reply" is on. Otherwise we
//!    answer at once (empty = stop as usual). Notchy closed = the hook fails = normal stop.
//! 2. The agent is still working: your message is queued and handed over at its next step
//!    (Claude's PostToolUse hook may add text the model reads: `additionalContext`), or at
//!    its Stop, or when it calls Notchy's `read_messages` tool (mcp.rs).
//! 3. The agent asked you with Notchy's `ask_user` tool (mcp.rs): your text (or a button)
//!    is that tool's answer.
//!
//! Antigravity's Stop hook can only say "stop" (no "keep going with this text"), so it
//! can't get replies; the notch says "Reply in Antigravity".
//!
//! Nothing here polls: waiting HTTP requests sleep on a channel until you send or time runs
//! out, so idle CPU stays ~0.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};
use tauri::Manager;

use crate::agents::{self, now_ms, Ask, Session};

/// You were typing in the reply box when the turn ended: wait this long for Send.
pub const DRAFT_HOLD: Duration = Duration::from_secs(60);
/// Longest "Wait for a reply" setting (seconds). The Stop hooks' own time limit
/// (claude_hooks.rs / codex_hooks.rs: `STOP_TIMEOUT`) must stay above this.
pub const MAX_WAIT_SECS: u64 = 60;
/// `ask_user` waits this long, then tells the agent "no answer yet". Under 2 minutes:
/// Claude Code moves longer tool calls to the background.
pub const ASK_WAIT: Duration = Duration::from_secs(110);

#[derive(Default)]
struct Waiters {
    /// Held Stop hooks: session key → (hold number, wakes it with Some(reply) or None = stop now).
    stops: HashMap<String, (u64, Sender<Option<String>>)>,
    /// Open `ask_user` questions: id → (session key, wakes it with the answer).
    asks: HashMap<u64, (String, Sender<String>)>,
    /// Sessions whose reply box you're typing in right now.
    drafting: HashSet<String>,
}

static WAITERS: Mutex<Option<Waiters>> = Mutex::new(None);
static NEXT_ASK: AtomicU64 = AtomicU64::new(1);
static NEXT_HOLD: AtomicU64 = AtomicU64::new(1);

fn waiters<R>(f: impl FnOnce(&mut Waiters) -> R) -> R {
    f(WAITERS.lock().unwrap().get_or_insert_with(Waiters::default))
}

/// "Claude:abc" → "Claude".
fn agent_of(key: &str) -> &str {
    key.split(':').next().unwrap_or("")
}

/// Your text became the agent's next instruction: show it like a new prompt.
fn start_reply_turn(s: &mut Session, text: &str) {
    s.prompt = agents::short(text, 80);
    s.state = "working".into();
    s.step = "Thinking…".into();
    s.steps.clear();
    s.since = now_ms();
    s.until = 0;
    s.hold_until = 0;
}

/// Messages queued while it worked, as one block of text (and the queue emptied).
fn take_queued(s: &mut Session) -> Option<String> {
    if s.queued.is_empty() {
        return None;
    }
    Some(std::mem::take(&mut s.queued).join("\n\n"))
}

/// "Wait for a reply" from Settings (0 = off). Tests have no app = off.
fn setting_wait() -> u64 {
    agents::APP
        .get()
        .map(|app| app.state::<crate::settings::SettingsState>().0.lock().unwrap().agent_reply_wait as u64)
        .unwrap_or(0)
        .min(MAX_WAIT_SECS)
}

/// The Stop hook of `key` arrived (after agents.rs marked it "done"). Returns the
/// "keep going" text, or None = let it stop. May wait (see top of file), never longer
/// than `MAX_WAIT_SECS` / `DRAFT_HOLD`.
pub fn on_stop(key: &str) -> Option<String> {
    on_stop_with(key, Duration::from_secs(setting_wait()))
}

pub(crate) fn on_stop_with(key: &str, setting: Duration) -> Option<String> {
    let agent = agent_of(key).to_string();
    // 1. You typed something while it was working: hand it over right away.
    if let Some(text) = agents::edit(key, &agent, |s| {
        let t = take_queued(s);
        if let Some(t) = &t {
            start_reply_turn(s, t);
        }
        t
    }) {
        return Some(text);
    }
    // 2. Hold the turn open only if you're typing now, or the setting asks for it.
    let wait = if waiters(|w| w.drafting.contains(key)) { DRAFT_HOLD.max(setting) } else { setting };
    if wait.is_zero() {
        return None;
    }
    let (tx, rx) = channel();
    let hold = NEXT_HOLD.fetch_add(1, Ordering::Relaxed);
    waiters(|w| {
        if let Some((_, old)) = w.stops.insert(key.to_string(), (hold, tx)) {
            let _ = old.send(None); // an older held stop of the same session: let it go
        }
    });
    agents::edit(key, &agent, |s| s.hold_until = now_ms() + wait.as_millis() as u64);
    let reply = rx.recv_timeout(wait).ok().flatten();
    waiters(|w| {
        if w.stops.get(key).is_some_and(|(h, _)| *h == hold) {
            w.stops.remove(key);
        }
    });
    if reply.is_none() {
        agents::edit(key, &agent, |s| s.hold_until = 0);
    }
    reply
}

/// What the Stop hook answers for that text (same shape for Claude Code and Codex).
pub fn stop_answer(reply: Option<String>) -> Option<Value> {
    reply.map(|text| json!({ "decision": "block", "reason": text }))
}

/// Claude's PostToolUse: hand over what you typed while it worked, as extra context the
/// model reads next to the tool result. None = nothing queued (empty reply, as before).
pub fn on_post_tool(key: &str) -> Option<Value> {
    let text = agents::edit(key, agent_of(key), |s| {
        let t = take_queued(s);
        if let Some(t) = &t {
            s.prompt = agents::short(t, 80);
        }
        t
    })?;
    Some(json!({ "hookSpecificOutput": {
        "hookEventName": "PostToolUse",
        "additionalContext": format!("The user sent you this message from the Notchy app while you were working:\n{text}"),
    }}))
}

/// What happened to a message you sent from the notch (shown briefly under the box).
#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sent {
    /// Answer to its `ask_user` question.
    Answered,
    /// The held turn continues with your text (shown as "sent").
    #[serde(rename = "sent")]
    Continued,
    /// It's busy: goes out at its next step / stop / read_messages.
    Queued,
    /// Too late: it's back at its own prompt (reply in the terminal).
    Late,
}

/// You pressed Send in the Agents card.
pub fn send(key: &str, text: &str) -> Sent {
    let text = text.trim();
    if text.is_empty() {
        return Sent::Late;
    }
    let agent = agent_of(key).to_string();
    // An open question from this session first, then a held stop.
    let ask = waiters(|w| {
        let id = w.asks.iter().find(|(_, (k, _))| k == key).map(|(id, _)| *id)?;
        w.asks.remove(&id).map(|(_, tx)| tx)
    });
    if let Some(tx) = ask {
        if tx.send(text.to_string()).is_ok() {
            return Sent::Answered;
        }
    }
    if let Some((_, tx)) = waiters(|w| w.stops.remove(key)) {
        if tx.send(Some(text.to_string())).is_ok() {
            agents::edit(key, &agent, |s| start_reply_turn(s, text));
            return Sent::Continued;
        }
    }
    agents::edit(key, &agent, |s| {
        if s.state == "working" || s.state == "waiting" {
            s.queued.push(text.to_string());
            Sent::Queued
        } else {
            Sent::Late
        }
    })
}

/// A quick-answer button on an `ask_user` card.
pub fn answer(id: u64, text: &str) -> bool {
    waiters(|w| w.asks.remove(&id)).is_some_and(|(_, tx)| tx.send(text.to_string()).is_ok())
}

/// The reply box of `key` got focus / text (on) or was left empty (off). Leaving it while a
/// turn is held for you lets that turn stop now instead of waiting out the clock.
pub fn drafting(key: &str, on: bool) {
    let release = waiters(|w| {
        if on {
            w.drafting.insert(key.to_string());
            None
        } else {
            w.drafting.remove(key);
            w.stops.remove(key)
        }
    });
    if let Some((_, tx)) = release {
        let _ = tx.send(None);
    }
}

/// The session an MCP call (which carries no session id) belongs to: the newest working /
/// waiting session of that agent, preferring the one in `folder`; else its newest one;
/// else a new "<agent>:mcp" row.
pub fn pick(agent: &str, folder: &str) -> String {
    agents::with_list(|list| {
        let mine: Vec<&Session> = list.iter().filter(|s| s.agent == agent).collect();
        let busy = |s: &&&Session| s.state == "working" || s.state == "waiting";
        let named = |s: &&&Session| !folder.is_empty() && s.folder.eq_ignore_ascii_case(folder);
        mine.iter().find(|s| busy(s) && named(s))
            .or_else(|| mine.iter().find(|s| named(s)))
            .or_else(|| mine.iter().find(busy))
            .or_else(|| mine.first())
            .map(|s| s.key.clone())
    })
    .unwrap_or_else(|| format!("{agent}:mcp"))
}

/// `ask_user`: show the question on that session's card and wait for your answer.
/// None = no answer within `wait` (the card goes away; anything you type later is queued).
pub fn ask(key: &str, question: &str, options: Vec<String>, wait: Duration) -> Option<String> {
    let agent = agent_of(key).to_string();
    let id = NEXT_ASK.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = channel();
    waiters(|w| {
        // One open question per session: a new one replaces the old one (whose call then
        // gets "no answer" right away, as its channel is dropped here).
        w.asks.retain(|_, (k, _)| k != key);
        w.asks.insert(id, (key.to_string(), tx));
    });
    agents::edit(key, &agent, |s| {
        s.ask = Some(Ask {
            id,
            question: question.trim().chars().take(300).collect(),
            options: options.into_iter().map(|o| o.trim().chars().take(40).collect::<String>())
                .filter(|o| !o.is_empty()).take(4).collect(),
            until: now_ms() + wait.as_millis() as u64,
        });
        if s.state != "working" {
            s.since = now_ms();
            s.until = 0;
        }
        s.state = "waiting".into();
    });
    if let Some(app) = agents::APP.get() {
        use tauri::Emitter;
        let _ = app.emit("claude-alert", json!({
            "kind": "waiting", "project": agent, "message": format!("Asks: {}", agents::short(question, 60)),
        }));
    }
    let answer = rx.recv_timeout(wait).ok();
    waiters(|w| { w.asks.remove(&id); });
    agents::edit(key, &agent, |s| {
        if s.ask.as_ref().is_some_and(|a| a.id == id) {
            s.ask = None;
            if s.state == "waiting" {
                s.state = "working".into();
            }
            if answer.is_some() {
                s.step = "Thinking…".into();
            }
        }
    });
    answer
}

/// `read_messages`: everything you typed for this session that it hasn't got yet.
pub fn read_messages(key: &str) -> Vec<String> {
    agents::edit(key, agent_of(key), |s| std::mem::take(&mut s.queued))
}

/// `post_status`: the agent tells you what it's doing; shown as its current step.
pub fn post_status(key: &str, text: &str) {
    agents::edit(key, agent_of(key), |s| {
        if s.state != "working" && s.state != "waiting" {
            s.since = now_ms();
            s.until = 0;
            s.state = "working".into();
        }
        agents::new_step(s, agents::short(text, 60));
    });
}

// ---- commands for the notch (main.js) ----

#[tauri::command]
pub fn agent_send(key: String, text: String) -> Sent {
    send(&key, &text)
}

#[tauri::command]
pub fn agent_answer(id: u64, text: String) -> bool {
    answer(id, &text)
}

#[tauri::command]
pub fn agent_drafting(key: String, on: bool) {
    drafting(&key, on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    fn session(key: &str) -> Session {
        agents::with_list(|l| l.iter().find(|s| s.key == key).cloned()).unwrap()
    }

    fn working(key: &str) {
        agents::edit(key, agent_of(key), |s| s.state = "working".into());
    }

    #[test]
    fn reply_stop_answers_at_once_when_not_typing() {
        let k = "Claude:reply-quick";
        working(k);
        agents::edit(k, "Claude", |s| s.state = "done".into()); // what agents.rs does on Stop
        let t = std::time::Instant::now();
        assert_eq!(on_stop_with(k, Duration::ZERO), None);
        assert!(t.elapsed() < Duration::from_millis(50));
        assert_eq!(send(k, "too late"), Sent::Late); // nothing is waiting any more
    }

    #[test]
    fn reply_held_stop_continues_with_text() {
        let k = "Claude:reply-held";
        working(k);
        drafting(k, true); // you're typing when the turn ends
        let stop = thread::spawn(move || stop_answer(on_stop_with(k, Duration::ZERO)));
        while session(k).hold_until == 0 {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(send(k, "  now add tests "), Sent::Continued);
        let answer = stop.join().unwrap().unwrap();
        assert_eq!(answer, json!({ "decision": "block", "reason": "now add tests" }));
        let s = session(k);
        assert_eq!((s.state.as_str(), s.prompt.as_str(), s.hold_until), ("working", "now add tests", 0));
    }

    #[test]
    fn reply_leaving_box_releases_hold() {
        let k = "Codex:reply-release";
        working(k);
        drafting(k, true);
        let stop = thread::spawn(move || on_stop_with(k, Duration::ZERO));
        while session(k).hold_until == 0 {
            thread::sleep(Duration::from_millis(5));
        }
        drafting(k, false);
        assert_eq!(stop.join().unwrap(), None);
        assert_eq!(session(k).hold_until, 0);
    }

    #[test]
    fn reply_hold_times_out() {
        let k = "Claude:reply-timeout";
        working(k);
        assert_eq!(on_stop_with(k, Duration::from_millis(80)), None);
        assert_eq!(session(k).hold_until, 0);
    }

    #[test]
    fn reply_queued_goes_out_at_next_step_or_stop() {
        let k = "Claude:reply-queue";
        working(k);
        assert_eq!(send(k, "use the blue button"), Sent::Queued);
        assert_eq!(session(k).queued, vec!["use the blue button"]);
        let ctx = on_post_tool(k).unwrap();
        assert!(ctx["hookSpecificOutput"]["additionalContext"].as_str().unwrap().ends_with("use the blue button"));
        assert_eq!(on_post_tool(k), None); // handed over once
        assert_eq!(send(k, "one"), Sent::Queued);
        assert_eq!(send(k, "two"), Sent::Queued);
        assert_eq!(on_stop_with(k, Duration::ZERO), Some("one\n\ntwo".into()));
    }

    #[test]
    fn reply_ask_user_gets_answer() {
        let k = "Claude:reply-ask";
        working(k);
        let q = thread::spawn(move || ask(k, "Which colour?", vec!["Red".into(), "Blue".into()], Duration::from_secs(5)));
        let id = loop {
            if let Some(a) = session(k).ask {
                break a.id;
            }
            thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(session(k).state, "waiting");
        assert!(answer(id, "Blue"));
        assert_eq!(q.join().unwrap(), Some("Blue".into()));
        assert_eq!((session(k).ask, session(k).state.as_str()), (None, "working"));
        // Unanswered: gives up after the wait.
        assert_eq!(ask(k, "Still there?", vec![], Duration::from_millis(50)), None);
    }

    #[test]
    fn reply_pick_session_for_mcp() {
        agents::edit("Codex:pick-a", "Codex", |s| { s.state = "working".into(); s.folder = "api".into(); });
        agents::edit("Codex:pick-b", "Codex", |s| { s.state = "working".into(); s.folder = "web".into(); });
        assert_eq!(pick("Codex", "API"), "Codex:pick-a");
        assert_eq!(pick("Codex", "web"), "Codex:pick-b");
        assert_eq!(pick("Nobody", ""), "Nobody:mcp");
    }
}
