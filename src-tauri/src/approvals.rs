//! Approvals and "finished" pop-ups from coding agents, via a tiny web server
//! on 127.0.0.1 (only reachable from this PC).
//!
//! Claude Code `http` hooks (claude_hooks.rs):
//!   PermissionRequest -> POST /permission  (Claude wants to run something)
//!   Notification      -> POST /notify      (Claude is waiting for you)
//!   Stop              -> POST /stop        (Claude finished its turn)
//!   status line       -> POST /statusline  (plan limits for the AI usage tab)
//!   SessionStart, UserPromptSubmit, PreToolUse, PostToolUse, SessionEnd
//!                     -> POST /event       (live Agents tab, agents.rs; never blocks)
//! Codex CLI (codex_hooks.rs, curl): /codex/permission, /codex/stop. Same reply format,
//! but no "Always" (Codex rejects it).
//! Antigravity (antigravity_hooks.rs, runs `notchy.exe --agy-hook`): /agy/pretool, /agy/stop.
//! Its shapes differ (camelCase in, {"decision": ...} out): see `agy_pretool`.
//!
//! For a permission we hold the HTTP request open, show a card in the notch, and
//! answer only when you click. Ignored or "Terminal" = empty reply, so the agent
//! shows its normal prompt. If Notchy isn't running, the agent falls back too.

use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Header, Method, Response, Server};

pub const PORT: u16 = 47821;

/// How long a card waits for your click. After that Notchy gives up and answers "no
/// decision", so the question goes back to the agent's own window (terminal / app), where
/// you can still answer it. The hooks themselves may wait 600 s; 5 minutes is plenty for
/// the notch and doesn't leave the agent stuck if you walked away.
pub(crate) const WAIT_LIMIT: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Allow,
    Always,
    Deny,
    /// "All edits" (Claude, file-edit requests only): allow this one, and let Claude edit
    /// files without asking for the rest of THIS session. Commands still ask.
    Edits,
    /// Let the normal terminal prompt handle it.
    Terminal,
}

/// What the frontend shows on the card.
#[derive(Clone, Debug, Serialize)]
pub struct ApprovalCard {
    pub id: u64,
    /// Who is asking: "Claude" or "Codex".
    pub agent: String,
    pub project: String,
    pub tool: String,
    /// One line describing the action, e.g. "Run: cargo test --workspace".
    pub summary: String,
    pub can_always: bool,
    /// Show "All edits" instead of "Always" (Claude asking to edit a file).
    pub can_edits: bool,
    /// The agent session asking ("Claude:abc"), so the Agents tab can show Allow/Deny in
    /// that session's block. "" when the agent sends no session id.
    pub key: String,
}

/// One card waiting for a click: its agent session ("Claude:abc123", None if the agent
/// sends no session id) and the channel that wakes the waiting HTTP request.
struct Waiting {
    session: Option<String>,
    /// tool_name + tool_input of the request, to spot it finishing elsewhere (PostToolUse).
    call: Value,
    tx: Sender<Decision>,
}

#[derive(Default)]
pub struct Approvals {
    next_id: AtomicU64,
    waiting: Mutex<HashMap<u64, Waiting>>,
}

impl Approvals {
    /// How many requests are waiting for a click.
    pub fn pending(&self) -> usize {
        self.waiting.lock().unwrap().len()
    }

    /// The agent moved on (new question or finished turn), so its older cards are stale:
    /// e.g. you pressed Esc in the terminal. Answer them "no decision" (as the timeout
    /// would); each waiting `ask` then removes its card and emits "approval-closed".
    fn drop_session(&self, session: &str) {
        self.drop_where(|w| w.session.as_deref() == Some(session));
    }

    /// Claude ran the very tool a card is waiting for (PostToolUse with the same name and
    /// input): you answered it in Claude's own window, so the card goes away. Other cards of
    /// the session stay (Claude can run tools side by side).
    fn drop_finished(&self, session: &str, call: &Value) {
        self.drop_where(|w| w.session.as_deref() == Some(session) && &w.call == call);
    }

    fn drop_where(&self, gone: impl Fn(&Waiting) -> bool) {
        self.waiting.lock().unwrap().retain(|_, w| {
            if gone(w) {
                let _ = w.tx.send(Decision::Terminal);
                false
            } else {
                true
            }
        });
    }
}

/// "Claude:abc123": agent + the hook JSON's `session_id` (Claude Code and Codex send it).
/// The agent is part of it so two different agents can never clash.
/// What identifies one tool call in a hook's JSON: its name and input.
fn tool_call(input: &Value) -> Value {
    json!([input["tool_name"], input["tool_input"]])
}

fn session_key(agent: &str, input: &Value) -> Option<String> {
    input["session_id"].as_str().filter(|s| !s.is_empty()).map(|s| format!("{agent}:{s}"))
}

#[tauri::command]
pub fn resolve_approval(id: u64, decision: Decision, app: AppHandle) {
    let approvals = app.state::<Approvals>();
    let w = approvals.waiting.lock().unwrap().remove(&id);
    if let Some(w) = w {
        let _ = w.tx.send(decision);
    }
}

pub fn start(app: AppHandle) {
    let _ = crate::agents::APP.set(app.clone());
    std::thread::spawn(move || {
        let server = match Server::http(("127.0.0.1", PORT)) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("notchy: can't listen on port {PORT}: {e}");
                return;
            }
        };
        for request in server.incoming_requests() {
            let app = app.clone();
            // One thread per request, because /permission waits for a click.
            std::thread::spawn(move || handle(app, request));
        }
    });
}

fn handle(app: AppHandle, mut req: tiny_http::Request) {
    // Web pages in a browser can send simple POSTs to 127.0.0.1 too (fake approval
    // cards, fake limits). Browsers always add an `Origin` header to those; Claude
    // Code's http hooks, curl and our --agy-hook client never do. So refuse them.
    if req.headers().iter().any(|h| h.field.equiv("Origin")) {
        let _ = req.respond(Response::empty(403));
        return;
    }
    let path = req.url().to_string();
    let is_post = *req.method() == Method::Post;

    // MCP (mcp.rs): Notchy's own tools for agents (ask_user, post_status, read_messages).
    // "/mcp?agent=codex" too: Codex's url (mcp.rs url_agent = its short tool list).
    if path == "/mcp" || path.starts_with("/mcp?") {
        crate::mcp::respond(req);
        return;
    }

    let mut body = String::new();
    let _ = req.as_reader().take(1_000_000).read_to_string(&mut body);
    let input: Value = serde_json::from_str(&body).unwrap_or(Value::Null);

    let reply: Option<Value> = match (is_post, path.as_str()) {
        (true, "/permission") => permission(&app, &input, "Claude"),
        (true, "/codex/permission") => permission(&app, &input, "Codex"),
        // Live Agents tab. Answer at once: this hook must never block Claude or decide a
        // permission (PreToolUse comes through here too). Empty body = "no opinion". The one
        // exception: after a tool (PostToolUse), hand over what you typed in the notch while
        // it worked, as extra context (reply.rs). Still instant.
        // Codex's live Agents feed (codex_hooks.rs). Instant, empty answer = no opinion.
        // "Interrupt" = you pressed Stop in Codex (codex-rs hooks/src/events/interrupt.rs):
        // no Stop hook comes then, so this one ends the card ("Stopped") and drops any
        // Allow/Deny card still open for that turn. No pop-up: you stopped it yourself.
        (true, "/codex/event") => {
            let event = input["hook_event_name"].as_str().unwrap_or("");
            if let Some(key) = session_key("Codex", &input) {
                if event == "Interrupt" {
                    app.state::<Approvals>().drop_session(&key);
                }
                crate::agents::update(&app, &key, "Codex", event, &input);
            }
            None
        }
        (true, "/event") => {
            let event = input["hook_event_name"].as_str().unwrap_or("");
            if matches!(event, "SessionStart" | "UserPromptSubmit") {
                debug_log(&input);
            }
            match session_key("Claude", &input) {
                Some(key) => {
                    crate::agents::update(&app, &key, "Claude", event, &input);
                    match event {
                        "PostToolUse" => app.state::<Approvals>().drop_finished(&key, &tool_call(&input)),
                        "UserPromptSubmit" | "SessionEnd" => app.state::<Approvals>().drop_session(&key),
                        _ => {}
                    }
                    if event == "PostToolUse" { crate::reply::on_post_tool(&key) } else { None }
                }
                None => None,
            }
        }
        (true, "/agy/pretool") => Some(agy_pretool(&app, &input)),
        (true, "/agy/stop") => {
            // Stop also fires while background commands still run (fullyIdle false):
            // only a fully idle agent is really "finished".
            if input["fullyIdle"].as_bool() != Some(false) {
                let cwd = agy_cwd(&input);
                let key = crate::agents::folder_key("Antigravity", &cwd);
                crate::agents::update(&app, &key, "Antigravity", "Stop", &cwd);
                let _ = app.emit("claude-alert", json!({
                    "kind": "done",
                    "project": project_name(&agy_cwd(&input), "Antigravity"),
                    "message": "Finished",
                }));
            }
            Some(json!({ "decision": "stop" })) // = let the turn end normally
        }
        (true, "/notify") => {
            let msg = input["message"].as_str().unwrap_or("Claude needs you").to_string();
            if let Some(key) = session_key("Claude", &input) {
                crate::agents::update(&app, &key, "Claude", "Notification", &input);
            }
            let _ = app.emit("claude-alert", json!({
                "kind": "waiting",
                "project": project_name(&input, "Claude"),
                "message": msg,
            }));
            None
        }
        (true, "/stop") | (true, "/codex/stop") => {
            let agent = if path.starts_with("/codex") { "Codex" } else { "Claude" };
            // The turn is over: any card still open for it was abandoned.
            let key = session_key(agent, &input);
            // The Codex app's own hidden background turns (agents::is_hidden_prompt): no
            // card, no "Finished" pop-up, never held for a reply.
            if key.as_deref().is_some_and(crate::agents::is_hidden) {
                return finish(req, None);
            }
            if let Some(key) = &key {
                app.state::<Approvals>().drop_session(key);
                crate::agents::update(&app, key, agent, "Stop", &input);
            }
            let _ = app.emit("claude-alert", json!({
                "kind": "done",
                "project": project_name(&input, agent),
                "message": "Finished",
            }));
            // Reply from the notch (reply.rs): usually answers at once (= stop as usual);
            // holds the turn open only while you type a reply / if Settings asks for it.
            key.and_then(|k| crate::reply::stop_answer(crate::reply::on_stop(&k)))
        }
        (true, "/wake") => {
            // Claude's background Stop hook (`notchy.exe --claude-wake`, reply.rs): waits
            // quietly for a reply from the notch, which then starts Claude's next turn.
            session_key("Claude", &input)
                .and_then(|k| crate::reply::on_wake(&k, crate::reply::WAKE_WAIT))
                .map(|text| json!({ "reply": text }))
        }
        // Debug builds only: press "Send" without the UI (end-to-end tests with a real agent).
        #[cfg(debug_assertions)]
        (true, "/debug/send") => Some(json!(crate::reply::send(
            input["key"].as_str().unwrap_or(""), input["text"].as_str().unwrap_or("")))),
        (false, "/health") => Some(json!({ "ok": true })),
        (true, "/statusline") => {
            // Claude Code's status line JSON: keep the plan limits for the usage tab and
            // reply with the short text shown under its prompt. The last limits are also
            // saved to %TEMP%\notchy-limits.json for checking (no personal data).
            let _ = std::fs::write(
                std::env::temp_dir().join("notchy-limits.json"),
                input["rate_limits"].to_string(),
            );
            if let Some(live) = crate::usage::parse_live(&input) {
                crate::usage::set_live(live);
                let _ = app.emit("claude-limits", ());
            }
            let _ = req.respond(Response::from_string(status_text(&input)));
            return;
        }
        _ => {
            let _ = req.respond(Response::empty(404));
            return;
        }
    };

    finish(req, reply);
}

/// Empty 200 = "no decision", which Claude Code treats as "carry on normally".
fn finish(req: tiny_http::Request, reply: Option<Value>) {
    let text = reply.map(|v| v.to_string()).unwrap_or_default();
    let header = Header::from_bytes("Content-Type", "application/json").unwrap();
    let _ = req.respond(Response::from_string(text).with_header(header));
}

/// The owner's "folder is empty" report: some clients send the folder elsewhere. Keep the
/// last SessionStart/UserPromptSubmit's shape in %TEMP%\notchy-agents-debug.json: the
/// field names, the folder fields and what we made of them. Never the prompt text.
fn debug_log(input: &Value) {
    let keys: Vec<&String> = input.as_object().map(|o| o.keys().collect()).unwrap_or_default();
    let info = json!({
        "event": input["hook_event_name"], "keys": keys, "cwd": input["cwd"],
        "workspace": input["workspace"], "folder": crate::agents::folder_name(input),
        "prompt_starts_with_tag": input["prompt"].as_str().is_some_and(|p| p.trim_start().starts_with('<')),
    });
    let _ = std::fs::write(std::env::temp_dir().join("notchy-agents-debug.json"), info.to_string());
}

/// Tools whose real question isn't "yes or no", so a notch click can't answer it:
/// computer use's `request_access` (the Claude app shows its own app picker) and
/// `AskUserQuestion` (pick one of Claude's options).
///
/// For these we skip the Allow/Deny card and just show a "go answer in Claude" pop-up.
fn needs_own_dialog(tool: &str) -> bool {
    tool.ends_with("request_access") || tool == "AskUserQuestion"
}

/// Pop-up text for `needs_own_dialog` tools, e.g. "Wants File Explorer · answer in Claude".
fn own_dialog_message(input: &Value, agent: &str) -> String {
    let tool = input["tool_name"].as_str().unwrap_or("");
    if tool == "AskUserQuestion" {
        return format!("Has a question · answer in {agent}");
    }
    // request_access lists the apps; each entry may be a plain name or {"name": ...}.
    let apps: Vec<String> = input["tool_input"]["apps"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| {
                    v.as_str()
                        .or_else(|| v["displayName"].as_str())
                        .or_else(|| v["name"].as_str())
                        .map(String::from)
                })
                .collect()
        })
        .unwrap_or_default();
    if apps.is_empty() {
        format!("Wants your computer · answer in {agent}")
    } else {
        format!("Wants {} · answer in {agent}", apps.join(", "))
    }
}

/// Notchy's OWN MCP tools (ask_user, post_status, read_messages, add_tasks). Both agents
/// name an MCP tool "mcp__<server>__<tool>" in their hooks: Claude Code, and Codex
/// (codex-rs core/src/tools/handlers/mcp.rs `hook_tool_name_for`: "mcp__" + server + "__" +
/// tool). Our server is always called "notchy" (mcp.rs NAME).
pub(crate) fn is_own_tool(tool: &str) -> bool {
    tool.strip_prefix("mcp__")
        .and_then(|rest| rest.strip_prefix(crate::mcp::NAME))
        .is_some_and(|rest| rest.starts_with("__"))
}

fn permission(app: &AppHandle, input: &Value, agent: &str) -> Option<Value> {
    let tool = input["tool_name"].as_str().unwrap_or("");
    // Notchy asking you to allow Notchy makes no sense (owner: "Codex wants to use
    // post_status · Deny / Allow"): allow at once, no card, the session isn't "waiting".
    // Config already pre-approves them (mcp.rs codex_edit, claude_hooks allow_own_tools);
    // this catches agents/versions that still ask.
    if is_own_tool(tool) {
        return permission_answer(agent, Decision::Allow, Vec::new());
    }
    // Agents tab: this session now waits for you (Codex only tells us this much).
    let key = session_key(agent, input);
    // The Codex app's hidden background turn: not yours, no card; Codex decides itself.
    if key.as_deref().is_some_and(crate::agents::is_hidden) {
        return None;
    }
    if let Some(k) = &key {
        crate::agents::update(app, k, agent, "PermissionRequest", input);
    }
    // Claude's own multiple-choice question: the options become buttons in the Agents card
    // and a click answers it (question.rs). Claude's window shows it too; answer either.
    // No big approval card and nothing pinned: the notch closes as usual meanwhile.
    if let (true, Some(k)) = (tool == "AskUserQuestion" && agent == "Claude", &key) {
        let first = input["tool_input"]["questions"][0]["question"].as_str().unwrap_or("");
        let _ = app.emit("claude-alert", json!({
            "kind": "waiting",
            "project": project_name(input, agent),
            "message": format!("Asks: {}", crate::agents::short(first, 60)),
        }));
        let live = app.state::<crate::settings::SettingsState>().0.lock().unwrap().approvals_in_notch;
        let updated = crate::question::ask(k, &input["tool_input"], WAIT_LIMIT, live)?;
        return Some(json!({
            "hookSpecificOutput": {
                "hookEventName": "PermissionRequest",
                "decision": { "behavior": "allow", "updatedInput": updated },
            }
        }));
    }
    if needs_own_dialog(tool) {
        // Empty reply = "no decision": the Claude app shows its own dialog as usual.
        let _ = app.emit("claude-alert", json!({
            "kind": "waiting",
            "project": project_name(input, agent),
            "message": own_dialog_message(input, agent),
        }));
        return None;
    }

    // Codex sends no suggestions (and treats "updatedPermissions" as a deny), so no Always.
    let suggestions = input["permission_suggestions"].as_array().cloned().unwrap_or_default();
    let decision = ask(app, agent, project_name(input, agent),
        input["tool_name"].as_str().unwrap_or("Tool"), summarize(input), !suggestions.is_empty(),
        agent == "Claude" && EDIT_TOOLS.contains(&tool), key.clone(), tool_call(input));
    // Answered in the notch: the agent carries on (Terminal = still waiting there).
    if let (Some(k), true) = (&key, decision != Decision::Terminal) {
        crate::agents::update(app, k, agent, "PermissionDone", input);
    }

    permission_answer(agent, decision, suggestions)
}

/// The reply body for a PermissionRequest hook. None = empty reply = "no decision": the
/// agent asks in its own window. Codex (codex-rs/hooks, permission-request.command.output
/// schema, checked 2026-12-21) accepts ONLY `behavior` ("allow"/"deny") and `message`
/// inside `decision`; `updatedPermissions`, `updatedInput` or `interrupt` make Codex treat
/// the hook as FAILED (fail closed), so Codex never gets those, whatever button was clicked.
fn permission_answer(agent: &str, decision: Decision, suggestions: Vec<Value>) -> Option<Value> {
    let claude = agent == "Claude";
    let decision_json = match decision {
        Decision::Allow => json!({ "behavior": "allow" }),
        // "Always" = accept the rule Claude Code itself suggested,
        // e.g. "always allow `npm run lint` in this project".
        Decision::Always if claude => json!({ "behavior": "allow", "updatedPermissions": suggestions }),
        Decision::Always => json!({ "behavior": "allow" }),
        Decision::Edits => edits_answer(agent),
        Decision::Deny => json!({ "behavior": "deny", "message": "Denied from the notch." }),
        Decision::Terminal => return None,
    };
    Some(json!({
        "hookSpecificOutput": {
            "hookEventName": "PermissionRequest",
            "decision": decision_json,
        }
    }))
}

/// Claude's file-editing tools ("All edits" covers exactly these, never Bash).
const EDIT_TOOLS: [&str; 4] = ["Edit", "Write", "MultiEdit", "NotebookEdit"];

/// "All edits": allow, plus session-only allow rules for the edit tools (destination
/// "session" = kept in memory, gone when the session ends; nothing written to settings).
/// NOT Claude's acceptEdits mode, which also auto-approves some file commands (mkdir, mv…).
/// Codex never gets the button; if it ever came, a plain allow.
fn edits_answer(agent: &str) -> Value {
    if agent != "Claude" {
        return json!({ "behavior": "allow" });
    }
    let rules: Vec<Value> = EDIT_TOOLS.iter().map(|t| json!({ "toolName": t })).collect();
    json!({ "behavior": "allow", "updatedPermissions": [
        { "type": "addRules", "rules": rules, "behavior": "allow", "destination": "session" }
    ] })
}

/// Show a card in the notch and wait for a click (or WAIT_LIMIT → Terminal).
/// `session`: see `session_key`; a newer card from the same session replaces older ones.
#[allow(clippy::too_many_arguments)] // all plain card fields; a struct would only rename them
fn ask(app: &AppHandle, agent: &str, project: String, tool: &str, summary: String,
       can_always: bool, can_edits: bool, session: Option<String>, call: Value) -> Decision {
    // Settings → Agents → "Ask me in the notch" off: answer in the agent's own window.
    if !app.state::<crate::settings::SettingsState>().0.lock().unwrap().approvals_in_notch {
        return Decision::Terminal;
    }
    let approvals = app.state::<Approvals>();
    let id = approvals.next_id.fetch_add(1, Ordering::Relaxed);
    // The card already shows the agent's name: "Codex · api" -> "api", "Codex" -> "".
    let project = project.strip_prefix(&format!("{agent} · ")).unwrap_or(&project).to_string();
    let project = if project == agent { String::new() } else { project };
    let card = ApprovalCard {
        id,
        agent: agent.to_string(),
        project,
        tool: tool.to_string(),
        summary,
        can_always: can_always && !can_edits,
        can_edits,
        key: session.clone().unwrap_or_default(),
    };

    let (tx, rx) = channel();
    // An agent asks one thing at a time: a new question means it gave up on the old one.
    if let Some(key) = &session {
        approvals.drop_session(key);
    }
    approvals.waiting.lock().unwrap().insert(id, Waiting { session, call, tx });
    let _ = app.emit("approval", &card);

    let decision = rx.recv_timeout(WAIT_LIMIT).unwrap_or(Decision::Terminal);
    // Whatever happened, make sure the card goes away.
    approvals.waiting.lock().unwrap().remove(&id);
    let _ = app.emit("approval-closed", id);
    decision
}

/// Antigravity's PreToolUse. Input (camelCase): {cwd, workspacePaths, toolCall:{name, args}}.
/// Only terminal commands (`run_command`, args.CommandLine) get a card; anything else is
/// handed straight back ("allow" = Antigravity decides as it normally would).
/// Allow → "auto_approve" (runs now), Deny → "deny", "In app"/ignored → "allow"
/// (Antigravity's own prompt, or its auto-run setting).
fn agy_pretool(app: &AppHandle, input: &Value) -> Value {
    let call = &input["toolCall"];
    if call["name"].as_str() != Some("run_command") {
        return json!({ "decision": "allow" });
    }
    let args = &call["args"];
    let cmd = args["CommandLine"].as_str().or_else(|| args["command"].as_str()).unwrap_or("");
    // Reuse the Claude summary code ("Run: npm test", one line, max 120 chars).
    let summary = summarize(&json!({ "tool_name": "Bash", "tool_input": { "command": cmd } }));
    let cwd = agy_cwd(input);
    let project = project_name(&cwd, "Antigravity");
    // Agents tab: no session id from Antigravity, so one row per folder.
    let key = crate::agents::folder_key("Antigravity", &cwd);
    let mut step = json!({ "tool_name": "Bash", "tool_input": { "command": cmd } });
    step["cwd"] = cwd["cwd"].clone();
    crate::agents::update(app, &key, "Antigravity", "PermissionRequest", &step);
    // No session id from Antigravity, so its cards only close by click or timeout.
    let decision = ask(app, "Antigravity", project, "run_command", summary, false, false, None, Value::Null);
    if decision != Decision::Terminal {
        crate::agents::update(app, &key, "Antigravity", "PermissionDone", &cwd);
    }
    match decision {
        Decision::Allow | Decision::Always | Decision::Edits => json!({ "decision": "auto_approve" }),
        Decision::Deny => json!({ "decision": "deny", "reason": "The user denied this command." }),
        Decision::Terminal => json!({ "decision": "allow" }),
    }
}

/// Antigravity sends `cwd` and/or `workspacePaths`; make it look like Claude's {cwd}.
fn agy_cwd(input: &Value) -> Value {
    let cwd = input["cwd"].as_str().filter(|c| !c.is_empty())
        .or_else(|| input["workspacePaths"][0].as_str())
        .unwrap_or("");
    json!({ "cwd": cwd })
}

/// The line Claude Code shows under its prompt, e.g. "Opus · 5h 23% · week 41%".
fn status_text(input: &Value) -> String {
    let mut parts = Vec::new();
    if let Some(m) = input["model"]["display_name"].as_str() {
        parts.push(m.to_string());
    }
    for (key, label) in [("five_hour", "5h"), ("seven_day", "week")] {
        if let Some(p) = input["rate_limits"][key]["used_percentage"].as_f64() {
            parts.push(format!("{label} {}%", p.round()));
        }
    }
    parts.join(" · ")
}

/// "C:\\code\\api-server" -> "api-server". `agent` ("Claude"/"Codex") is used when the
/// folder name is just noise.
/// For Codex a real folder becomes "Codex · api-server" so the pop-up says who finished.
fn project_name(input: &Value, agent: &str) -> String {
    let cwd = input["cwd"].as_str().unwrap_or("");
    let name = cwd.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or("");
    // The desktop app runs plain chats in throwaway folders named like
    // "scratch-2026-12-14-0ac972": that's noise in a pop-up, so just say "Claude".
    // Same for the home folder (terminal Claude started in C:\Users\<name>).
    let home = crate::usage::home_dir();
    let is_home = !cwd.is_empty() && std::path::Path::new(cwd) == home;
    if name.is_empty() || name.starts_with("scratch-") || is_home {
        agent.into()
    } else if agent == "Claude" {
        name.to_string()
    } else {
        format!("{agent} · {name}")
    }
}

/// Turn the tool call into one readable line (approval cards + Agents tab steps).
pub(crate) fn summarize(input: &Value) -> String {
    let tool = input["tool_name"].as_str().unwrap_or("");
    let ti = &input["tool_input"];
    let s = |k: &str| ti[k].as_str().unwrap_or("").to_string();
    let file = |k: &str| {
        let p = s(k);
        p.rsplit(['/', '\\']).next().unwrap_or(&p).to_string()
    };
    let line = match tool {
        "Bash" | "PowerShell" => format!("Run: {}", s("command")),
        // Codex's own shell tool names; its command may be a list ["bash", "-lc", "cargo test"].
        "shell" | "exec_command" | "local_shell" | "container.exec" => format!("Run: {}", match &ti["command"] {
            Value::Array(a) => a.iter().rev().find_map(Value::as_str).unwrap_or("").to_string(),
            _ => [s("command"), s("cmd")].into_iter().find(|c| !c.is_empty()).unwrap_or_default(),
        }),
        // Codex file edits: tool_input.command is the whole patch; show the first file.
        "apply_patch" => patch_file(&s("command")),
        "Write" => format!("Create {}", file("file_path")),
        "Edit" | "MultiEdit" => format!("Edit {}", file("file_path")),
        "Read" => format!("Read {}", file("file_path")),
        "WebFetch" => format!("Open {}", s("url")),
        "WebSearch" => format!("Search: {}", s("query")),
        "Grep" => format!("Search: {}", s("pattern")),
        "Glob" => format!("Find files: {}", s("pattern")),
        "Task" | "Agent" => format!("Subagent: {}", s("description")),
        "TodoWrite" => "Update to-do list".into(),
        // "mcp__github__create_issue" -> "create_issue"
        _ if tool.starts_with("mcp__") => tool.rsplit("__").next().unwrap_or(tool).to_string(),
        _ => tool.to_string(),
    };
    // Keep it to one line in the notch.
    let line = line.lines().next().unwrap_or("").to_string();
    if line.chars().count() > 120 {
        line.chars().take(117).collect::<String>() + "..."
    } else {
        line
    }
}

/// Codex patch text -> "Edit main.rs" (or "Create …"/"Delete …"), from its first file line:
/// "*** Update File: src/main.rs" / "*** Add File: …" / "*** Delete File: …".
fn patch_file(patch: &str) -> String {
    for line in patch.lines() {
        for (mark, verb) in [("*** Update File: ", "Edit"), ("*** Add File: ", "Create"),
                             ("*** Delete File: ", "Delete")] {
            if let Some(p) = line.trim().strip_prefix(mark) {
                return format!("{verb} {}", p.rsplit(['/', '\\']).next().unwrap_or(p));
            }
        }
    }
    "Edit files".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approvals_notchys_own_tools_never_ask() {
        // Claude Code and Codex both name MCP tools "mcp__<server>__<tool>".
        for t in ["mcp__notchy__post_status", "mcp__notchy__ask_user", "mcp__notchy__read_messages", "mcp__notchy__add_tasks"] {
            assert!(is_own_tool(t), "{t}");
        }
        // Real work, other servers and look-alikes still ask.
        for t in ["Bash", "shell", "apply_patch", "Edit", "mcp__notchyx__post_status", "mcp__other__post_status",
                  "mcp__notchy", "post_status", "mcp__github__notchy__x"] {
            assert!(!is_own_tool(t), "{t}");
        }
        // The answer is a plain allow in each agent's own format (Codex: behavior only).
        let a = permission_answer("Codex", Decision::Allow, Vec::new()).unwrap();
        assert_eq!(a["hookSpecificOutput"]["decision"], json!({ "behavior": "allow" }));
    }

    #[test]
    fn approvals_own_dialog_tools() {
        assert!(needs_own_dialog("mcp__computer-use__request_access"));
        assert!(needs_own_dialog("AskUserQuestion"));
        assert!(!needs_own_dialog("Bash"));
        let input = json!({
            "tool_name": "mcp__computer-use__request_access",
            "tool_input": { "apps": ["File Explorer", { "name": "Cap" }] }
        });
        assert_eq!(own_dialog_message(&input, "Claude"), "Wants File Explorer, Cap · answer in Claude");
        let none = json!({ "tool_name": "mcp__computer-use__request_access" });
        assert_eq!(own_dialog_message(&none, "Claude"), "Wants your computer · answer in Claude");
    }

    #[test]
    fn approvals_drop_stale_session() {
        let a = Approvals::default();
        let card = |session: Option<&str>| {
            let (tx, rx) = channel();
            (Waiting { session: session.map(String::from), call: json!(["Bash", {"command": "ls"}]), tx }, rx)
        };
        let (w1, rx1) = card(Some("Claude:s1"));
        let (w2, rx2) = card(Some("Codex:s1")); // same id, other agent: kept
        let (w3, rx3) = card(None);
        a.waiting.lock().unwrap().extend([(1, w1), (2, w2), (3, w3)]);
        a.drop_session("Claude:s1");
        assert_eq!(rx1.try_recv(), Ok(Decision::Terminal));
        assert!(rx2.try_recv().is_err() && rx3.try_recv().is_err());
        assert_eq!(a.pending(), 2);
        assert_eq!(session_key("Claude", &json!({ "session_id": "s1" })).as_deref(), Some("Claude:s1"));
        assert_eq!(session_key("Claude", &json!({})), None);
    }

    #[test]
    fn approvals_answered_elsewhere_drops_only_that_card() {
        // Permission pending → you answer in Claude's window → PostToolUse for that same call.
        let a = Approvals::default();
        let ls = json!({ "tool_name": "Bash", "tool_input": { "command": "ls" } });
        let rm = json!({ "tool_name": "Bash", "tool_input": { "command": "rm x" } });
        let (tx1, rx1) = channel();
        let (tx2, rx2) = channel();
        a.waiting.lock().unwrap().extend([
            (1, Waiting { session: Some("Claude:s".into()), call: tool_call(&ls), tx: tx1 }),
            (2, Waiting { session: Some("Claude:s".into()), call: tool_call(&rm), tx: tx2 }),
        ]);
        a.drop_finished("Claude:s", &tool_call(&ls));
        assert_eq!(rx1.try_recv(), Ok(Decision::Terminal));
        assert!(rx2.try_recv().is_err()); // a different call of the same session stays
        a.drop_finished("Claude:other", &tool_call(&rm));
        assert_eq!(a.pending(), 1);
    }

    #[test]
    fn approvals_all_edits_only_edit_tools() {
        let v = edits_answer("Claude");
        assert_eq!(v["behavior"], "allow");
        let p = &v["updatedPermissions"][0];
        assert_eq!((p["type"].as_str(), p["destination"].as_str(), p["behavior"].as_str()),
            (Some("addRules"), Some("session"), Some("allow")));
        let tools: Vec<&str> = p["rules"].as_array().unwrap().iter().map(|r| r["toolName"].as_str().unwrap()).collect();
        assert_eq!(tools, EDIT_TOOLS);
        assert!(!tools.contains(&"Bash"));
        assert_eq!(edits_answer("Codex"), json!({ "behavior": "allow" }));
        assert_eq!(serde_json::from_str::<Decision>("\"edits\"").unwrap(), Decision::Edits);
    }

    #[test]
    fn approvals_codex_shell_summary() {
        let run = |ti: Value| summarize(&json!({ "tool_name": "shell", "tool_input": ti }));
        assert_eq!(run(json!({ "command": ["bash", "-lc", "cargo test"] })), "Run: cargo test");
        assert_eq!(run(json!({ "cmd": "npm run build" })), "Run: npm run build");
        assert_eq!(summarize(&json!({ "tool_name": "exec_command", "tool_input": { "command": "dir" } })), "Run: dir");
    }

    /// Codex's exact output rules (see `permission_answer`): top level only
    /// hookSpecificOutput; inside only hookEventName + decision; decision only behavior
    /// (+ message). Anything else and Codex fails the hook instead of using it.
    #[test]
    fn approvals_codex_answer_matches_codex_schema() {
        let sugg = vec![json!({ "type": "addRules", "rules": [{ "toolName": "Bash" }] })];
        for d in [Decision::Allow, Decision::Always, Decision::Edits, Decision::Deny] {
            let v = permission_answer("Codex", d, sugg.clone()).unwrap();
            let top: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
            assert_eq!(top, ["hookSpecificOutput"]);
            let hso = v["hookSpecificOutput"].as_object().unwrap();
            assert_eq!(hso["hookEventName"], "PermissionRequest");
            assert!(hso.keys().all(|k| k == "hookEventName" || k == "decision"), "{d:?}");
            let dec = hso["decision"].as_object().unwrap();
            assert!(dec.keys().all(|k| k == "behavior" || k == "message"), "{d:?}: {dec:?}");
            let want = if d == Decision::Deny { "deny" } else { "allow" };
            assert_eq!(dec["behavior"], want);
            if d == Decision::Deny {
                assert!(dec["message"].is_string());
            }
        }
        // "Terminal" = empty body: Codex shows its own prompt (empty stdout = no decision).
        assert_eq!(permission_answer("Codex", Decision::Terminal, vec![]), None);
        // Claude still gets its rules for Always.
        let c = permission_answer("Claude", Decision::Always, sugg.clone()).unwrap();
        assert_eq!(c["hookSpecificOutput"]["decision"]["updatedPermissions"], json!(sugg));
    }
}
