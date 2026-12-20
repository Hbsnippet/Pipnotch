//! "Reply from the notch": when a Claude Code turn finishes, its Stop hook (approvals.rs
//! /stop) is held open for a moment so you can type a follow-up in the notch. If you do,
//! the hook answers {"decision":"block","reason":"<your text>"} and Claude carries on in the
//! same session, as if you had typed it in the terminal.
//!
//! The hold is short so a normal finish never feels slower:
//!   - HOLD_SHORT (4 s) by default; the frontend lets go at once if the notch is hidden
//!     or the Agents tab is off.
//!   - HOLD_LONG (110 s) once you click into the reply box (the Stop hook's timeout is
//!     120 s, claude_hooks.rs, so we always answer before Claude gives up on us).
//!   - Esc / empty reply / timeout = empty answer = Claude stops normally.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

const HOLD_SHORT: Duration = Duration::from_secs(4);
const HOLD_LONG: Duration = Duration::from_secs(110);

pub enum ReplyMsg {
    /// The reply box got focus: wait longer.
    Hold,
    Send(String),
    /// Let Claude stop now.
    Release,
}

#[derive(Default)]
pub struct Replies {
    next_id: AtomicU64,
    waiting: Mutex<HashMap<u64, Sender<ReplyMsg>>>,
}

/// From the frontend: action = "hold" | "send" | "release".
#[tauri::command]
pub fn stop_reply(id: u64, action: String, text: Option<String>, app: AppHandle) {
    let msg = match action.as_str() {
        "hold" => ReplyMsg::Hold,
        "send" => ReplyMsg::Send(text.unwrap_or_default()),
        _ => ReplyMsg::Release,
    };
    if let Some(tx) = app.state::<Replies>().waiting.lock().unwrap().get(&id) {
        let _ = tx.send(msg);
    }
}

/// Offer a reply box for this finished session and wait. Returns the text to send back
/// to Claude, or None to let it stop. `key` = agents.rs session key, so the Agents tab
/// knows which row gets the box.
pub fn offer(app: &AppHandle, key: &str, project: &str) -> Option<String> {
    let replies = app.state::<Replies>();
    let id = replies.next_id.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = channel();
    replies.waiting.lock().unwrap().insert(id, tx);
    let _ = app.emit("stop-reply", json!({ "id": id, "key": key, "project": project }));
    let out = wait(&rx, HOLD_SHORT, HOLD_LONG);
    replies.waiting.lock().unwrap().remove(&id);
    let _ = app.emit("stop-reply-closed", id);
    out
}

/// The waiting itself, kept separate so tests can drive it with a plain channel.
fn wait(rx: &Receiver<ReplyMsg>, short: Duration, long: Duration) -> Option<String> {
    let mut deadline = Instant::now() + short;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(ReplyMsg::Hold) => deadline = Instant::now() + long,
            Ok(ReplyMsg::Send(t)) => {
                let t = t.trim();
                return (!t.is_empty()).then(|| t.to_string());
            }
            Ok(ReplyMsg::Release) | Err(_) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn reply_times_out_quickly_without_focus() {
        let (_tx, rx) = channel();
        let t = Instant::now();
        assert_eq!(wait(&rx, 30 * MS, 5000 * MS), None);
        assert!(t.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn reply_sends_trimmed_text_and_ignores_empty() {
        let (tx, rx) = channel();
        tx.send(ReplyMsg::Hold).unwrap();
        tx.send(ReplyMsg::Send("  also add tests \n".into())).unwrap();
        assert_eq!(wait(&rx, 30 * MS, 5000 * MS).as_deref(), Some("also add tests"));
        let (tx, rx) = channel();
        tx.send(ReplyMsg::Send("   ".into())).unwrap();
        assert_eq!(wait(&rx, 30 * MS, 5000 * MS), None);
    }

    #[test]
    fn reply_hold_extends_and_release_ends() {
        let (tx, rx) = channel();
        tx.send(ReplyMsg::Hold).unwrap();
        let h = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(80)); // past the short hold
            tx.send(ReplyMsg::Send("go".into())).unwrap();
        });
        assert_eq!(wait(&rx, 30 * MS, 5000 * MS).as_deref(), Some("go"));
        h.join().unwrap();
        let (tx, rx) = channel();
        tx.send(ReplyMsg::Release).unwrap();
        assert_eq!(wait(&rx, 5000 * MS, 5000 * MS), None);
    }
}
