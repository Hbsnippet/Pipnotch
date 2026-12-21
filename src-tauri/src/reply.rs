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
//! 4. (Claude Code 2.1.345+) The turn already FINISHED: Claude's background Stop hook
//!    (`notchy.exe --claude-wake`, `asyncRewake` in ~/.claude/settings.json, claude_hooks.rs)
//!    waits here quietly for up to `WAKE_WAIT`. Claude is NOT held: it's back at its prompt
//!    and you can type there as usual. If you send a reply from the notch in that time, the
//!    hook prints it and exits with code 2, which wakes Claude up with your text as a new
//!    turn. Starting a new prompt in Claude's own window, closing the session or the ✕ on
//!    the card ends the wait.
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

/// You were typing in the reply box when the turn ended: hold it open this long for Send
/// (only for agents without the wake hook: Codex, older Claude). Short on purpose: a held
/// turn looks "stuck" in the agent's own window.
pub const DRAFT_HOLD: Duration = Duration::from_secs(30);
/// How long a finished Claude turn can be woken by a reply from the notch (same as the
/// time a finished card stays in the notch). The wake hook's own time limit is above this.
pub const WAKE_WAIT: Duration = Duration::from_secs(10 * 60);
/// Oldest Claude Code that runs the wake hook in the background (asyncRewake with a
/// working exit-code-2 message). Older ones would run it as a normal, blocking Stop hook,
/// so the helper quits at once there.
const WAKE_MIN_VERSION: (u32, u32, u32) = (2, 1, 345);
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
    /// Finished Claude turns whose background wake hook waits: key → (number, wakes it).
    wakes: HashMap<String, (u64, Sender<Option<String>>)>,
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
    s.wake_until = 0;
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
    // Codex: never held, nothing handed over (owner, v0.1.5). Its card has no reply box, and
    // a held turn looked "stuck" in Codex's own window. Codex just stops as usual.
    if agent == "Codex" {
        return None;
    }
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
    // 2. Hold the turn open only if you're typing now, or the setting asks for it. Never for a
    //    session whose wake hook works: a reply can start its next turn later anyway.
    let wakeable = agents::with_list(|l| l.iter().any(|s| s.key == key && s.wakeable));
    let wait = if wakeable {
        Duration::ZERO
    } else if waiters(|w| w.drafting.contains(key)) {
        DRAFT_HOLD.max(setting)
    } else {
        setting
    };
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

/// Claude's background wake hook arrived (the turn is over). Waits up to `wait` for a reply
/// from the notch; Some(text) = wake Claude with it, None = nothing (the hook just ends).
pub fn on_wake(key: &str, wait: Duration) -> Option<String> {
    let agent = agent_of(key).to_string();
    // Typed while it worked and not handed over yet (the normal Stop hook usually takes it
    // first; whichever comes first gets it).
    if let Some(text) = agents::edit(key, &agent, |s| {
        s.wakeable = true;
        let t = take_queued(s);
        if let Some(t) = &t {
            start_reply_turn(s, t);
        } else {
            s.wake_until = now_ms() + wait.as_millis() as u64;
        }
        t
    }) {
        return Some(text);
    }
    let (tx, rx) = channel();
    let n = NEXT_HOLD.fetch_add(1, Ordering::Relaxed);
    waiters(|w| {
        if let Some((_, old)) = w.wakes.insert(key.to_string(), (n, tx)) {
            let _ = old.send(None); // the previous turn's hook: let it end
        }
    });
    let reply = rx.recv_timeout(wait).ok().flatten();
    let mine = waiters(|w| {
        let mine = w.wakes.get(key).is_some_and(|(h, _)| *h == n);
        if mine {
            w.wakes.remove(key);
        }
        mine
    });
    if reply.is_none() && mine {
        agents::edit(key, &agent, |s| s.wake_until = 0);
    }
    reply
}

/// A new prompt in Claude's own window, the session closed, or ✕ on the card: a finished
/// turn's wake hook (if one waits) ends now.
pub fn release_wake(key: &str) {
    if let Some((_, tx)) = waiters(|w| w.wakes.remove(key)) {
        let _ = tx.send(None);
        agents::edit(key, agent_of(key), |s| s.wake_until = 0);
    }
}

/// `notchy.exe --claude-wake`: Claude Code runs this in the background after each turn
/// (claude_hooks.rs). Hands the hook input to the running Notchy and waits. A reply →
/// printed to stderr + exit code 2 (Claude wakes up and reads it). Anything else (no
/// reply, Notchy closed, too-old Claude) → exit 0 = nothing happens.
pub fn wake_cli() -> i32 {
    use std::io::Read;
    if std::env::var("AI_AGENT").ok().and_then(|a| claude_version(&a)).is_some_and(|v| v < WAKE_MIN_VERSION) {
        return 0;
    }
    let mut body = Vec::new();
    let _ = std::io::stdin().take(4_000_000).read_to_end(&mut body);
    let reply = crate::antigravity_hooks::post("/wake", &body, WAKE_WAIT + Duration::from_secs(15))
        .and_then(|r| serde_json::from_str::<Value>(&r).ok())
        .and_then(|v| v["reply"].as_str().map(str::to_string))
        .filter(|t| !t.trim().is_empty());
    match reply {
        Some(text) => {
            eprintln!("{}", wake_message(&text));
            2
        }
        None => 0,
    }
}

/// What Claude reads when it wakes up.
pub(crate) fn wake_message(text: &str) -> String {
    format!("The user replied to your last answer from the Notchy app. Treat it as their next message:\n{text}")
}

/// "claude-code_2-1-353_cli" (Claude Code's AI_AGENT variable) → (2, 1, 353).
pub(crate) fn claude_version(ai_agent: &str) -> Option<(u32, u32, u32)> {
    let rest = ai_agent.strip_prefix("claude-code_")?;
    let mut n = rest.split('_').next()?.split(['-', '.']).map(|p| p.parse::<u32>().ok());
    Some((n.next()??, n.next()??, n.next()??))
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
    /// The finished turn's wake hook takes it: Claude starts a new turn with your text.
    Woken,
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
    // Codex cards have no reply box (main.js replyMode): nothing typed can reach Codex.
    if agent == "Codex" {
        return Sent::Late;
    }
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
    // Claude's own one-question AskUserQuestion: typed text is the answer ("other"), not a
    // queued message (main.js sends several questions page by page via agent_quiz).
    if crate::question::answer_typed(key, text) {
        return Sent::Answered;
    }
    if let Some((_, tx)) = waiters(|w| w.stops.remove(key)) {
        if tx.send(Some(text.to_string())).is_ok() {
            agents::edit(key, &agent, |s| start_reply_turn(s, text));
            return Sent::Continued;
        }
    }
    // A finished Claude turn whose wake hook still waits: it starts a new turn with this.
    if let Some((_, tx)) = waiters(|w| w.wakes.remove(key)) {
        if tx.send(Some(text.to_string())).is_ok() {
            agents::edit(key, &agent, |s| start_reply_turn(s, text));
            return Sent::Woken;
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
/// else a new "<agent>:mcp" row ("<agent>:mcp:<folder>" when it names its folder, so two
/// MCP-only sessions in different projects (Codex with no approved hooks) get two cards).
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
    .unwrap_or_else(|| {
        let f = folder.trim().to_lowercase();
        if f.is_empty() { format!("{agent}:mcp") } else { format!("{agent}:mcp:{f}") }
    })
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
        s.wait_until = now_ms() + wait.as_millis() as u64;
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
/// `post_status`: the card's current step. `folder` names a card that has no project yet
/// (an MCP-only session: hooks would have told us its folder). `done` = the agent says its
/// task is finished: the card turns "Done" with `text` as the answer, like a Stop hook.
pub fn post_status(key: &str, text: &str, folder: &str, done: bool) {
    agents::edit(key, agent_of(key), |s| {
        if s.folder.is_empty() && !folder.trim().is_empty() {
            s.folder = agents::short(folder.trim(), 40);
        }
        if done {
            if s.state == "working" || s.state == "waiting" {
                s.until = now_ms();
            }
            s.state = "done".into();
            s.step = "Finished".into();
            s.ask = None;
            if !text.trim().is_empty() {
                s.answer = agents::answer_text(text);
            }
            return;
        }
        if s.state != "working" && s.state != "waiting" {
            s.since = now_ms();
            s.until = 0;
            s.state = "working".into();
            s.steps.clear(); // a new task: last task's ticked steps don't belong to it
            s.answer.clear();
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
        let k = "Claude:reply-release";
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
    fn reply_codex_never_held_or_sent() {
        // Codex (owner, v0.1.5): no reply box, so its Stop is never held (not even while
        // "typing" or with the Settings wait) and nothing typed is queued for it.
        let k = "Codex:reply-none";
        working(k);
        drafting(k, true);
        assert_eq!(on_stop_with(k, Duration::from_secs(5)), None);
        assert_eq!(session(k).hold_until, 0);
        working(k);
        assert!(matches!(send(k, "hello"), Sent::Late));
        assert!(session(k).queued.is_empty());
        drafting(k, false);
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
    fn reply_wakes_finished_turn() {
        let k = "Claude:reply-wake";
        working(k);
        agents::edit(k, "Claude", |s| s.state = "done".into());
        let hook = thread::spawn(move || on_wake(k, Duration::from_secs(5)));
        while session(k).wake_until == 0 {
            thread::sleep(Duration::from_millis(5));
        }
        // Once the wake hook was seen, a Stop is never held open, even while you type.
        drafting(k, true);
        let t = std::time::Instant::now();
        assert_eq!(on_stop_with(k, Duration::ZERO), None);
        assert!(t.elapsed() < Duration::from_millis(50));
        drafting(k, false);
        assert_eq!(send(k, "now the docs"), Sent::Woken);
        assert_eq!(hook.join().unwrap(), Some("now the docs".into()));
        let s = session(k);
        assert_eq!((s.state.as_str(), s.prompt.as_str(), s.wake_until), ("working", "now the docs", 0));
        assert!(wake_message("hi").ends_with("\nhi"));
    }

    #[test]
    fn reply_wake_released_and_timed_out() {
        let k = "Claude:reply-wake-release";
        working(k);
        let hook = thread::spawn(move || on_wake(k, Duration::from_secs(5)));
        while session(k).wake_until == 0 {
            thread::sleep(Duration::from_millis(5));
        }
        release_wake(k); // you typed a new prompt in Claude's window
        assert_eq!(hook.join().unwrap(), None);
        assert_eq!(session(k).wake_until, 0);
        assert_eq!(on_wake(k, Duration::from_millis(60)), None); // nobody replied
        assert_eq!(session(k).wake_until, 0);
        // Typed while it worked: the wake hook hands it over at once.
        working(k);
        assert_eq!(send(k, "queued one"), Sent::Queued);
        assert_eq!(on_wake(k, Duration::from_secs(5)), Some("queued one".into()));
    }

    #[test]
    fn reply_claude_version() {
        assert_eq!(claude_version("claude-code_2-1-353_cli"), Some((2, 1, 353)));
        assert_eq!(claude_version("claude-code_2-1-9"), Some((2, 1, 9)));
        assert!(claude_version("claude-code_2-1-300_cli").unwrap() < WAKE_MIN_VERSION);
        assert_eq!(claude_version("cursor"), None);
    }

    #[test]
    fn reply_pick_session_for_mcp() {
        agents::edit("Codex:pick-a", "Codex", |s| { s.state = "working".into(); s.folder = "api".into(); });
        agents::edit("Codex:pick-b", "Codex", |s| { s.state = "working".into(); s.folder = "web".into(); });
        assert_eq!(pick("Codex", "API"), "Codex:pick-a");
        assert_eq!(pick("Codex", "web"), "Codex:pick-b");
        assert_eq!(pick("Nobody", ""), "Nobody:mcp");
        assert_eq!(pick("Nobody", "My-App"), "Nobody:mcp:my-app");
    }

    #[test]
    fn reply_post_status_mcp_only_card() {
        // Codex with no approved hooks: only post_status tells us anything.
        let key = pick("Basic", "shop");
        post_status(&key, "Reading the code", "shop", false);
        post_status(&key, "Running the tests", "shop", false);
        let one = || agents::with_list(|l| l.iter().find(|s| s.key == key).cloned().unwrap());
        let s = one();
        assert_eq!((s.state.as_str(), s.folder.as_str(), s.step.as_str()), ("working", "shop", "Running the tests"));
        assert_eq!(s.steps, vec!["Reading the code".to_string()]);
        post_status(&key, "Fixed the login bug, tests pass", "", true);
        let s = one();
        assert_eq!((s.state.as_str(), s.step.as_str(), s.answer.as_str()), ("done", "Finished", "Fixed the login bug, tests pass"));
        assert!(s.until > 0);
        // Next task: fresh steps, no old answer.
        post_status(&key, "Starting", "", false);
        let s = one();
        assert_eq!((s.state.as_str(), s.steps.len(), s.answer.as_str()), ("working", 0, ""));
    }
}
