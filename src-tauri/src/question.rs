//! Claude's built-in AskUserQuestion tool (1–4 multiple-choice questions) in the Agents card.
//!
//! How a hook answers it (Claude Code hooks docs, and tried for real with Claude Code
//! 2.1.353 in the cloud container): the PermissionRequest hook replies
//!   {"behavior": "allow", "updatedInput": <the tool's own input> + "answers": {...}}
//! where `answers` maps each question's TEXT to the chosen option label. Several labels
//! (multiSelect) are joined with ", ". Any other text is taken as a typed "other" answer.
//!
//! Claude shows its own question dialog at the same time. If you answer THERE, Claude runs
//! the tool and sends PostToolUse(AskUserQuestion) while our hook is still waiting: then
//! `done` lets the hook go (empty reply, ignored) and the question leaves the notch.
//!
//! Without a click (5 min) or with "Ask me in the notch" off, the question stays on the card
//! read-only ("answer in Claude's window") until it's answered there.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};

use crate::agents::{self, now_ms};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Quiz {
    pub id: u64,
    pub items: Vec<QuizItem>,
    /// When the notch stops waiting for a click (unix ms); 0 = read-only.
    pub until: u64,
    /// true = clicking an option answers Claude. false = read-only (answer in its window).
    pub live: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct QuizItem {
    /// The full question. Also the key of the answer Claude expects back.
    pub question: String,
    /// Claude's short chip label ("Color"), may be "".
    pub header: String,
    pub options: Vec<QuizOption>,
    /// Pick several (labels sent back joined with ", ").
    pub multi: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct QuizOption {
    pub label: String,
    /// Shown as the button's tooltip.
    pub description: String,
}

/// Open questions waiting for a click: id → (session key, wakes the held hook).
/// Some(answers) = answered in the notch; None = answered elsewhere / turn over.
type Waiters = HashMap<u64, (String, Sender<Option<HashMap<String, String>>>)>;
static WAITING: Mutex<Option<Waiters>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn waiting<R>(f: impl FnOnce(&mut Waiters) -> R) -> R {
    f(WAITING.lock().unwrap().get_or_insert_with(HashMap::new))
}

fn cut(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect()
}

/// The questions in an AskUserQuestion `tool_input` (at most 4, 6 options each, texts cut
/// so a strange input can't flood the notch). Questions without text are skipped.
/// The question text is kept whole when it fits 300 chars: it's the answer's key.
pub fn parse(tool_input: &Value) -> Vec<QuizItem> {
    let Some(list) = tool_input["questions"].as_array() else { return Vec::new() };
    list.iter()
        .filter_map(|q| {
            let question = q["question"].as_str()?.trim().to_string();
            if question.is_empty() || question.chars().count() > 300 {
                return None;
            }
            let options = q["options"].as_array().map(|o| {
                o.iter()
                    .filter_map(|x| {
                        let label = x["label"].as_str().or_else(|| x.as_str())?.trim().to_string();
                        (!label.is_empty() && label.chars().count() <= 60).then(|| QuizOption {
                            label,
                            description: cut(x["description"].as_str().unwrap_or(""), 160),
                        })
                    })
                    .take(6)
                    .collect()
            }).unwrap_or_default();
            Some(QuizItem {
                question,
                header: cut(q["header"].as_str().unwrap_or(""), 20),
                options,
                multi: q["multiSelect"].as_bool().unwrap_or(false),
            })
        })
        .take(4)
        .collect()
}

/// A read-only copy for the card (PreToolUse, before the PermissionRequest makes it live).
pub fn preview(tool_input: &Value) -> Option<Quiz> {
    let items = parse(tool_input);
    (!items.is_empty()).then(|| Quiz { id: NEXT.fetch_add(1, Ordering::Relaxed), items, until: 0, live: false })
}

/// The held PermissionRequest: show the questions on `key`'s card and wait up to `wait`.
/// Returns the `updatedInput` to send back (Some) or None = no answer from the notch.
/// `live` false: just show them read-only and return at once.
pub fn ask(key: &str, tool_input: &Value, wait: Duration, live: bool) -> Option<Value> {
    let items = parse(tool_input);
    if items.is_empty() {
        return None;
    }
    let agent = key.split(':').next().unwrap_or("Claude").to_string();
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = channel();
    if live {
        waiting(|w| {
            // One open question per session: a newer one replaces the old (Claude moved on).
            w.retain(|_, (k, _)| k != key);
            w.insert(id, (key.to_string(), tx));
        });
    }
    let quiz = Quiz { id, items, until: if live { now_ms() + wait.as_millis() as u64 } else { 0 }, live };
    agents::edit(key, &agent, |s| {
        s.quiz = Some(quiz);
        s.state = "waiting".into();
        s.wait_until = now_ms() + if live { wait.as_millis() as u64 } else { agents::WAITING_MS };
    });
    if !live {
        return None;
    }
    let got = rx.recv_timeout(wait);
    waiting(|w| { w.remove(&id); });
    let answers = match got {
        // Clicked in the notch: card shows "working" again until Claude's next step.
        Ok(Some(a)) => a,
        // Answered in Claude's window / turn over: `done` already cleared the card.
        Ok(None) => return None,
        // Nobody clicked in time (or the sender vanished): keep it, read-only.
        Err(_) => {
            agents::edit(key, &agent, |s| {
                if let Some(q) = s.quiz.as_mut().filter(|q| q.id == id) {
                    q.live = false;
                    q.until = 0;
                }
            });
            return None;
        }
    };
    agents::edit(key, &agent, |s| {
        if s.quiz.as_ref().is_some_and(|q| q.id == id) {
            s.quiz = None;
        }
        if s.state == "waiting" {
            s.state = "working".into();
        }
        s.step = "Thinking…".into();
    });
    Some(updated_input(tool_input, answers))
}

/// Claude's own input + "answers", keeping only answers to questions it really asked.
pub(crate) fn updated_input(tool_input: &Value, answers: HashMap<String, String>) -> Value {
    let asked: Vec<String> = parse(tool_input).into_iter().map(|q| q.question).collect();
    let picked: serde_json::Map<String, Value> = answers
        .into_iter()
        .map(|(q, a)| (q.trim().to_string(), a.trim().chars().take(500).collect::<String>()))
        .filter(|(q, a)| asked.contains(q) && !a.is_empty())
        .map(|(q, a)| (q, json!(a)))
        .collect();
    let mut out = tool_input.clone();
    if let Some(o) = out.as_object_mut() {
        o.insert("answers".into(), Value::Object(picked));
    }
    out
}

/// Answers from the notch (question text → label(s) or typed text). false = too late.
pub fn answer(id: u64, answers: HashMap<String, String>) -> bool {
    waiting(|w| w.remove(&id)).is_some_and(|(_, tx)| tx.send(Some(answers)).is_ok())
}

/// The reply box while a one-question quiz is open: the typed text is the answer.
/// (main.js handles several questions itself, page by page.) false = no such question.
pub fn answer_typed(key: &str, text: &str) -> bool {
    let quiz = agents::with_list(|l| l.iter().find(|s| s.key == key).and_then(|s| s.quiz.clone()));
    match quiz {
        Some(q) if q.live && q.items.len() == 1 => {
            answer(q.id, HashMap::from([(q.items[0].question.clone(), text.trim().to_string())]))
        }
        _ => false,
    }
}

/// Answered in Claude's own window, new prompt, turn over or ✕: let a held hook go.
/// (agents.rs clears the card itself.)
pub fn done(key: &str) {
    let gone: Vec<_> = waiting(|w| {
        let ids: Vec<u64> = w.iter().filter(|(_, (k, _))| k == key).map(|(id, _)| *id).collect();
        ids.into_iter().filter_map(|id| w.remove(&id)).collect()
    });
    for (_, tx) in gone {
        let _ = tx.send(None);
    }
}

#[tauri::command]
pub fn agent_quiz(id: u64, answers: HashMap<String, String>) -> bool {
    answer(id, answers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    /// The exact input real Claude Code 2.1.353 sent (two questions, one multiSelect).
    fn input() -> Value {
        json!({"questions": [
            {"question": "Favorite color?", "header": "Color", "multiSelect": false, "options": [
                {"label": "Blue", "description": "The color blue"}, {"label": "Red", "description": "The color red"}]},
            {"question": "Favorite fruit?", "header": "Fruit", "multiSelect": true, "options": [
                {"label": "Apple", "description": "The fruit apple"}, {"label": "Mango", "description": "The fruit mango"}]}]})
    }

    fn quiz(key: &str) -> Option<Quiz> {
        agents::with_list(|l| l.iter().find(|s| s.key == key).and_then(|s| s.quiz.clone()))
    }

    fn wait_quiz(key: &str) -> Quiz {
        loop {
            if let Some(q) = quiz(key).filter(|q| q.live) {
                return q;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn question_parse_and_answer_shape() {
        let items = parse(&input());
        assert_eq!(items.len(), 2);
        assert_eq!((items[0].header.as_str(), items[0].options[1].label.as_str(), items[1].multi), ("Color", "Red", true));
        let out = updated_input(&input(), HashMap::from([
            ("Favorite color?".into(), "teal, my own words".into()),
            ("Favorite fruit?".into(), "Apple, Mango".into()),
            ("Not asked?".into(), "x".into()),
        ]));
        // Claude's own questions are sent back unchanged, plus the answers it asked for.
        assert_eq!(out["questions"], input()["questions"]);
        assert_eq!(out["answers"], json!({"Favorite color?": "teal, my own words", "Favorite fruit?": "Apple, Mango"}));
        assert!(parse(&json!({"questions": "nope"})).is_empty());
    }

    #[test]
    fn question_answered_in_notch() {
        let k = "Claude:quiz-notch";
        let t = thread::spawn(move || ask(k, &input(), Duration::from_secs(5), true));
        let q = wait_quiz(k);
        assert!(answer(q.id, HashMap::from([("Favorite color?".into(), "Blue".into())])));
        let out = t.join().unwrap().unwrap();
        assert_eq!(out["answers"], json!({"Favorite color?": "Blue"}));
        assert_eq!(quiz(k), None);
        assert!(!answer(q.id, HashMap::new())); // only once
    }

    #[test]
    fn question_typed_answer_and_answered_elsewhere() {
        let k = "Claude:quiz-typed";
        let one = json!({"questions": [{"question": "Name?", "options": [{"label": "A"}, {"label": "B"}]}]});
        let o2 = one.clone();
        let t = thread::spawn(move || ask(k, &o2, Duration::from_secs(5), true));
        wait_quiz(k);
        assert!(answer_typed(k, " blue "));
        assert_eq!(t.join().unwrap().unwrap()["answers"], json!({"Name?": "blue"}));
        // Answered in Claude's window: PostToolUse → done → hook lets go with no answer.
        let t = thread::spawn(move || ask(k, &one, Duration::from_secs(5), true));
        wait_quiz(k);
        done(k);
        assert_eq!(t.join().unwrap(), None);
    }

    #[test]
    fn question_timeout_stays_read_only() {
        let k = "Claude:quiz-timeout";
        assert_eq!(ask(k, &input(), Duration::from_millis(50), true), None);
        let q = quiz(k).unwrap();
        assert!(!q.live && q.until == 0);
        assert!(!answer_typed(k, "late"));
        assert_eq!(ask(k, &input(), Duration::from_secs(5), false), None); // notch answers off
        assert!(!quiz(k).unwrap().live);
    }
}
