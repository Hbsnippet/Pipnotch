//! Pipnotch as an MCP server, so coding agents can talk to you through the notch.
//!
//! Lives on the same local hook server (approvals.rs, 127.0.0.1:47821, path `/mcp`), using
//! MCP's "streamable HTTP" transport in its simplest form: each JSON-RPC request is one
//! POST and the answer is plain JSON (no event stream; GET answers 405 as the spec allows).
//!
//! Tools (the logic is in reply.rs):
//!   ask_user(question, options?, folder?)  → shows the question in the Agents card, waits
//!                                            for your answer (up to reply::ASK_WAIT)
//!   post_status(text, folder?, done?)      → "what I'm doing" line on its card; done = the
//!                                            card turns "Done" with `text` as the summary
//!   read_messages(folder?)                 → what you typed in the notch while it worked
//! Codex gets ONLY post_status + add_tasks (owner, v0.1.5): with ask_user it asked its
//! questions in the notch and its own chat just said "Posting status update" while it waited.
//! Codex asks in its own chat instead (like Claude) and puts that question in the done summary.
//! Codex is recognised two ways (either is enough): the `?agent=codex` we write into its
//! config.toml url, and its MCP clientInfo name ("codex-mcp-client", see `agent_name`).
//! MCP calls carry no agent session id, so `folder` (its working folder's name) helps pick
//! the right card when several sessions of the same agent run (reply::pick).
//!
//! `mcp_set` adds or takes out the "notchy" server in Claude Code's user config
//! (~/.claude.json → mcpServers) and Codex's ~/.codex/config.toml. The uninstaller removes
//! both (`notchy.exe --agy-unhook`).
//!
//! Time limits (checked with a real Claude Code 2.1, 2026-12-21): Claude Code gives an HTTP
//! MCP tool call only 60 s unless the server entry has its own "timeout" (ms). With
//! "timeout": 300000 an answer after 70 s arrived fine. So we write that ourselves (the
//! `claude mcp add` command can't set it). Codex: `tool_timeout_sec`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};

use crate::claude_hooks::{load_json, save_json, PORT_MARK};
use crate::reply;

pub const NAME: &str = "notchy";
/// How the Claude desktop chat app shows up in the Agents tab.
pub const CHAT: &str = "Claude chat";
/// Argument for the stdio bridge the chat app starts (`notchy.exe --mcp-stdio`).
pub const STDIO_ARG: &str = "--mcp-stdio";
/// `ask_user` wait for the chat app: under the ~60 s a desktop MCP client usually allows
/// one tool call (Claude Code / Codex are given 300 s, so they get reply::ASK_WAIT).
const CHAT_ASK_WAIT: Duration = Duration::from_secs(50);
const PROTOCOL: &str = "2025-06-18";
/// Versions we answer as-is if the client asks for them (all are fine for plain tools).
const KNOWN: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// The line users paste into their agent's instructions (Settings → Agents shows it).
pub const PASTE_LINE: &str = "When you need my input or a decision, ask me with the notchy ask_user tool (it pops up on my screen). Between steps, call notchy read_messages to see if I sent you guidance.";

/// Sent to the agent when it connects (MCP "instructions"), so it knows when to use us.
/// Codex reads this too; with no approved hooks (no terminal), post_status is the ONLY way
/// its card in the Agents tab learns anything, so it's asked for plainly.
const INSTRUCTIONS: &str = "Pipnotch shows your work on a card in a small bar at the top of the user's screen. \
For every task: call post_status when you start, at each major step (a few words, e.g. \"Running the tests\"), \
and once at the end with done: true and a one-line summary. \
When you need a decision, a choice or any input from the user, call ask_user instead of ending your turn \
with a question: the user answers right there. Call read_messages now and then during long tasks: the user \
may have sent you guidance.";

/// The same for Codex: no ask_user / read_messages (see the top of this file).
const CODEX_INSTRUCTIONS: &str = "Pipnotch shows your work on a card in a small bar at the top of the user's screen. \
For every task: call post_status when you start, at each major step (a few words, e.g. \"Running the tests\"), \
and once at the end with done: true and a one-line summary. Ask the user questions in your own chat as usual; \
if you end your turn with a question, put that question in the done summary too.";

/// Is this (agent name from `agent_name`) Codex? Codex gets the short tool list.
fn is_codex(agent: &str) -> bool {
    agent == "Codex"
}
/// Tools Codex must not see or call (asking/replying through the notch is Claude-only).
const NOT_FOR_CODEX: [&str; 2] = ["ask_user", "read_messages"];

/// MCP session id (our `Mcp-Session-Id` header) → which agent it is ("Claude", "Codex").
static CLIENTS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

pub struct Reply {
    pub status: u16,
    pub body: String,
    /// Our `Mcp-Session-Id`, sent back once on `initialize`.
    pub session: Option<String>,
}

/// "claude-code" → "Claude", "codex-mcp-client" → "Codex", "antigravity" → "Antigravity".
fn agent_name(client: &str) -> String {
    let c = client.to_ascii_lowercase();
    // The Claude desktop CHAT app ("claude-ai") comes through `notchy.exe --mcp-stdio`.
    if c == "claude-ai" || c.contains("claude-desktop") {
        return CHAT.into();
    }
    if c.contains("codex") {
        "Codex".into()
    } else if c.contains("antigravity") || c.contains("gemini") {
        "Antigravity".into()
    } else if c.contains("claude") || c.is_empty() {
        "Claude".into()
    } else {
        // Another MCP client: show its own name, first letter capital.
        let mut ch = client.chars();
        ch.next().map(|f| f.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default()
    }
}

/// Answer one HTTP request to /mcp (called by approvals.rs; the tests use it too).
pub fn respond(mut req: tiny_http::Request) {
    use std::io::Read;
    use tiny_http::{Header, Method, Response};
    let status = match req.method() {
        Method::Post => None,
        Method::Delete => Some(200), // client ends its session: nothing to clean up
        _ => Some(405),              // GET = server-sent event stream, which we don't offer
    };
    if let Some(code) = status {
        let _ = req.respond(Response::empty(code));
        return;
    }
    let sid = req.headers().iter().find(|h| h.field.equiv("Mcp-Session-Id")).map(|h| h.value.to_string());
    let mut body = String::new();
    let _ = req.as_reader().take(1_000_000).read_to_string(&mut body);
    let r = handle_for(&body, sid.as_deref(), url_agent(req.url()));
    let mut resp = Response::from_string(r.body).with_status_code(r.status);
    if r.status != 202 {
        resp.add_header(Header::from_bytes("Content-Type", "application/json").unwrap());
    }
    if let Some(s) = r.session {
        resp.add_header(Header::from_bytes("Mcp-Session-Id", s).unwrap());
    }
    let _ = req.respond(resp);
}

/// "/mcp?agent=codex" → Some("Codex") (the url we write into Codex's config.toml).
pub(crate) fn url_agent(url: &str) -> Option<&'static str> {
    let query = url.split_once('?')?.1;
    query.split('&').any(|kv| kv.eq_ignore_ascii_case("agent=codex")).then_some("Codex")
}

/// One POST /mcp. `session` = the client's `Mcp-Session-Id` header, if any.
#[cfg(test)]
pub fn handle(body: &str, session: Option<&str>) -> Reply {
    handle_for(body, session, None)
}

/// `forced` = the agent named in the url (`url_agent`); it wins over the session's name, so
/// Codex keeps its short tool list even with a session id we no longer know (Pipnotch restarted).
pub fn handle_for(body: &str, session: Option<&str>, forced: Option<&str>) -> Reply {
    let Ok(msg) = serde_json::from_str::<Value>(body) else {
        return rpc_reply(400, error(Value::Null, -32700, "Parse error"));
    };
    let id = msg.get("id").cloned();
    let method = msg["method"].as_str().unwrap_or("");
    // Notifications (no id) and client responses: nothing to answer. 202 per the spec.
    let Some(id) = id else {
        return Reply { status: 202, body: String::new(), session: None };
    };
    let agent = session
        .and_then(|s| CLIENTS.lock().unwrap().as_ref().and_then(|m| m.get(s).cloned()))
        .unwrap_or_else(|| "Claude".into());
    let agent = forced.map(String::from).unwrap_or(agent);
    match method {
        "initialize" => {
            let asked = msg["params"]["protocolVersion"].as_str().unwrap_or(PROTOCOL);
            let version = if KNOWN.contains(&asked) { asked } else { PROTOCOL };
            let client = msg["params"]["clientInfo"]["name"].as_str().unwrap_or("");
            let sid = format!("notchy-{:x}-{}", crate::agents::now_ms(), NEXT_ID.fetch_add(1, Ordering::Relaxed));
            {
                let mut guard = CLIENTS.lock().unwrap();
                let map = guard.get_or_insert_with(HashMap::new);
                if map.len() > 64 {
                    map.clear(); // old connections; they re-initialize if they come back
                }
                map.insert(sid.clone(), forced.map(String::from).unwrap_or_else(|| agent_name(client)));
            }
            let codex = forced.is_some_and(is_codex) || is_codex(&agent_name(client));
            let mut r = rpc_reply(200, ok(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": NAME, "title": "Pipnotch", "version": env!("CARGO_PKG_VERSION") },
                "instructions": if codex { CODEX_INSTRUCTIONS } else { INSTRUCTIONS },
            })));
            r.session = Some(sid);
            r
        }
        "ping" => rpc_reply(200, ok(id, json!({}))),
        "tools/list" => rpc_reply(200, ok(id, json!({ "tools": tools_for(&agent) }))),
        "tools/call" => {
            let name = msg["params"]["name"].as_str().unwrap_or("");
            let args = &msg["params"]["arguments"];
            let wait = if agent == CHAT { CHAT_ASK_WAIT } else { reply::ASK_WAIT };
            let result = call(&agent, name, args, wait);
            rpc_reply(200, ok(id, result))
        }
        _ => rpc_reply(200, error(id, -32601, "Method not found")),
    }
}

fn rpc_reply(status: u16, v: Value) -> Reply {
    Reply { status, body: v.to_string(), session: None }
}
fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}
fn error(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
fn text(t: impl Into<String>) -> Value {
    json!({ "content": [{ "type": "text", "text": t.into() }] })
}

/// The tool list this agent sees: everything, minus NOT_FOR_CODEX for Codex.
fn tools_for(agent: &str) -> Value {
    let all = tools();
    if !is_codex(agent) {
        return all;
    }
    Value::Array(all.as_array().into_iter().flatten()
        .filter(|t| !NOT_FOR_CODEX.contains(&t["name"].as_str().unwrap_or(""))).cloned().collect())
}

fn tools() -> Value {
    // MCP tool annotations: all four only talk to the notch on this PC (no files changed, no
    // internet). Codex skips its approval step for tools marked like this even without the
    // config line above (codex-rs core/src/mcp_tool_call.rs `requires_mcp_tool_approval`).
    let safe = json!({ "readOnlyHint": false, "destructiveHint": false, "openWorldHint": false });
    let folder = json!({ "type": "string",
        "description": "Name of your current working folder (e.g. \"api-server\"), so Pipnotch shows this on the right session." });
    json!([
        {
            "name": "ask_user",
            "title": "Ask the user",
            "annotations": safe.clone(),
            "description": "Ask the user a question whenever you need a decision or input, instead of ending your turn with a question. It pops up in the Pipnotch bar at the top of their screen with optional quick-answer buttons and a text box. Returns their answer. Waits up to about 2 minutes; if they don't answer in time you get a note saying so (carry on with your best judgment or ask again later).",
            "inputSchema": { "type": "object", "properties": {
                "question": { "type": "string", "description": "The question, short and clear." },
                "options": { "type": "array", "items": { "type": "string" }, "maxItems": 4,
                    "description": "Up to 4 short answers shown as buttons. The user can also type anything." },
                "folder": folder,
            }, "required": ["question"] },
        },
        {
            "name": "post_status",
            "title": "Show status",
            "annotations": safe.clone(),
            "description": "Keep your card in the user's Pipnotch bar up to date. Call it when you start a task, at each major step (e.g. \"Running the tests\"), and once when the task is finished with done: true and a one-line summary (your final answer). If you end your turn by asking the user something in your chat, put that question in the done text too, so the bar shows it. Returns right away.",
            "inputSchema": { "type": "object", "properties": {
                "text": { "type": "string", "description": "One short line: the step you're on, or (with done) what you did / the question you asked in your chat." },
                "done": { "type": "boolean", "description": "true = the task is finished; text is the summary." },
                "folder": folder,
            }, "required": ["text"] },
        },
        {
            "name": "read_messages",
            "title": "Read the user's messages",
            "annotations": safe.clone(),
            "description": "Get messages the user typed to you in Pipnotch since you last checked (guidance or corrections sent while you work). Returns them oldest first, or says there are none.",
            "inputSchema": { "type": "object", "properties": { "folder": folder } },
        },
        {
            "name": "add_tasks",
            "title": "Add to the user's to-do list",
            "annotations": safe.clone(),
            "description": "Add items to the user's own to-do list in Pipnotch (Timer tab / Tasks widget), e.g. follow-ups they must do themselves after your work (\"Restart the server\", \"Review the PR\"). Doesn't wait for the user.",
            "inputSchema": { "type": "object", "properties": {
                "titles": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 10,
                    "description": "One short line per to-do." },
            }, "required": ["titles"] },
        },
    ])
}

/// Run one tool. `wait` = how long ask_user waits (tests use a short one).
pub(crate) fn call(agent: &str, name: &str, args: &Value, wait: Duration) -> Value {
    // Codex never sees these (tools_for); a call anyway (old tool list) gets a plain no.
    if is_codex(agent) && NOT_FOR_CODEX.contains(&name) {
        return json!({ "content": [{ "type": "text", "text":
            "Not available for Codex: ask the user in your own chat instead." }], "isError": true });
    }
    let key = reply::pick(agent, args["folder"].as_str().unwrap_or(""));
    match name {
        "ask_user" => {
            let question = args["question"].as_str().unwrap_or("").trim();
            if question.is_empty() {
                return json!({ "content": [{ "type": "text", "text": "question is empty" }], "isError": true });
            }
            let options = args["options"].as_array().into_iter().flatten()
                .filter_map(|o| o.as_str().map(String::from)).collect();
            match reply::ask(&key, question, options, wait) {
                Some(answer) => text(format!("The user answered: {answer}")),
                None => text(format!(
                    "No answer yet: the user didn't reply within {} seconds. Carry on with your best judgment, or ask again later. Anything they type later reaches you via read_messages.",
                    wait.as_secs()
                )),
            }
        }
        "post_status" => {
            let done = args["done"].as_bool().unwrap_or(false);
            reply::post_status(&key, args["text"].as_str().unwrap_or(""), args["folder"].as_str().unwrap_or(""), done);
            text("Shown.")
        }
        "read_messages" => {
            let msgs = reply::read_messages(&key);
            if msgs.is_empty() {
                text("No new messages from the user.")
            } else {
                text(format!("Messages from the user (oldest first):\n{}", msgs.join("\n---\n")))
            }
        }
        "add_tasks" => {
            let titles = task_titles(&args["titles"]);
            if titles.is_empty() {
                return json!({ "content": [{ "type": "text", "text": "titles is empty" }], "isError": true });
            }
            // The to-do list lives in the notch page (main.js "add-tasks" saves it).
            if let Some(app) = crate::agents::APP.get() {
                use tauri::Emitter;
                let _ = app.emit("add-tasks", json!({ "titles": titles, "agent": agent }));
            }
            text(format!("Added {} to the user's to-do list.", titles.len()))
        }
        _ => json!({ "content": [{ "type": "text", "text": format!("Unknown tool: {name}") }], "isError": true }),
    }
}

/// add_tasks input: non-empty lines, first line only, at most 120 characters, max 10.
fn task_titles(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str)
        .map(|t| crate::agents::short(t, 120)).filter(|t| !t.is_empty()).take(10).collect()
}

// ---------- adding Pipnotch to Claude Code / Codex ----------

pub fn url() -> String {
    format!("http://{PORT_MARK}/mcp")
}

fn claude_config() -> PathBuf {
    // Claude Code keeps user-scope MCP servers in ~/.claude.json (or $CLAUDE_CONFIG_DIR/.claude.json).
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(|d| PathBuf::from(d).join(".claude.json"))
        .unwrap_or_else(|| crate::usage::home_dir().join(".claude.json"))
}

fn codex_home() -> PathBuf {
    std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| crate::usage::home_dir().join(".codex"))
}
fn codex_config() -> PathBuf {
    codex_home().join("config.toml")
}

// ---------- Codex's global AGENTS.md: one short Pipnotch block ----------
//
// Checked in openai/codex (codex-rs/codex-home/src/instructions/mod.rs, 2026-12): every
// Codex (terminal CLI, and app-server = desktop app / IDE) reads $CODEX_HOME/AGENTS.override.md
// if it has text, else $CODEX_HOME/AGENTS.md, as the user's global instructions for every
// chat. Unlike hooks this needs no "trust" step, so it's how Codex learns to call
// post_status with no terminal. Only the text between our two markers is ever touched.

const MD_START: &str = "<!-- notchy:start -->";
const MD_END: &str = "<!-- notchy:end -->";
const MD_BLOCK: &str = "Pipnotch (a status bar on my screen) is connected as the `notchy` MCP server. \
In every task, call notchy post_status when you start, at each major step, and once at the end with done: true \
and a one-line summary (if you end by asking me something, put that question in the summary). \
Ask me questions in this chat as usual; use notchy post_status only for status.";

/// The file Codex actually reads: the override file when it has text of its own.
fn codex_md_file() -> PathBuf {
    let over = codex_home().join("AGENTS.override.md");
    let own = std::fs::read_to_string(&over).map(|t| !md_edit(&t, false).trim().is_empty()).unwrap_or(false);
    if own { over } else { codex_home().join("AGENTS.md") }
}

/// The text with our block added (on, at the end) or removed. The rest stays byte for byte.
pub(crate) fn md_edit(text: &str, on: bool) -> String {
    let mut rest = text.to_string();
    if let (Some(a), Some(b)) = (rest.find(MD_START), rest.find(MD_END)) {
        if a < b {
            let mut end = b + MD_END.len();
            if rest[end..].starts_with("\r\n") { end += 2 } else if rest[end..].starts_with('\n') { end += 1 }
            // Also the blank line we put before it.
            let mut start = a;
            if rest[..start].ends_with("\n\n") { start -= 1 }
            rest.replace_range(start..end, "");
        }
    }
    if on {
        if !rest.is_empty() && !rest.ends_with('\n') {
            rest.push('\n');
        }
        if !rest.is_empty() {
            rest.push('\n');
        }
        rest.push_str(&format!("{MD_START}\n{MD_BLOCK}\n{MD_END}\n"));
    }
    rest
}

/// Add / remove our block. Removing looks in both files (the override may have changed).
fn codex_md_set(on: bool) -> Result<(), String> {
    let home = codex_home();
    let files = if on { vec![codex_md_file()] } else { vec![home.join("AGENTS.md"), home.join("AGENTS.override.md")] };
    for f in files {
        let old = std::fs::read_to_string(&f).unwrap_or_default();
        let new = md_edit(&old, on);
        if new == old {
            continue;
        }
        if new.trim().is_empty() && f.exists() {
            // Only our block was in it (we made the file): take the file away again.
            std::fs::remove_file(&f).map_err(|e| e.to_string())?;
        } else {
            let tmp = f.with_extension("md.notchy-tmp");
            std::fs::write(&tmp, new).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &f).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Claude Code's time limit for our tool calls (ms). Above reply::ASK_WAIT (110 s).
const CLAUDE_TIMEOUT_MS: u64 = 300_000;

/// Is "notchy" in this Claude config file's user-level `mcpServers`?
pub(crate) fn claude_has(file: &Path) -> bool {
    load_json(file).is_ok_and(|(v, _)| v["mcpServers"][NAME].is_object())
}

/// Add (on) or remove (off) our entry in a Claude config file. Ok(true) = changed.
pub(crate) fn claude_edit(file: &Path, on: bool) -> Result<bool, String> {
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or(".claude.json isn't a JSON object, left alone")?;
    let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or("\"mcpServers\" isn't an object, left alone")?;
    let changed = if on {
        let want = json!({ "type": "http", "url": url(), "timeout": CLAUDE_TIMEOUT_MS });
        if servers.get(NAME) == Some(&want) {
            false
        } else {
            servers.insert(NAME.into(), want);
            true
        }
    } else {
        servers.remove(NAME).is_some()
    };
    if changed {
        save_json(file, &root, existed)?;
    }
    Ok(changed)
}

const CODEX_HEADER: &str = "[mcp_servers.notchy]";

pub(crate) fn codex_has(text: &str) -> bool {
    text.lines().any(|l| l.trim() == CODEX_HEADER)
}

/// config.toml with our table added / removed, as text (keeps the user's comments and
/// layout; a TOML library would rewrite the whole file).
pub(crate) fn codex_edit(text: &str, on: bool) -> String {
    // Remove our table: from its header to the next table header (or the end).
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let t = line.trim();
        if t == CODEX_HEADER {
            inside = true;
            continue;
        }
        if inside && t.starts_with('[') {
            inside = false;
        }
        if !inside {
            out.push(line);
        }
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    let mut s = out.join("\n");
    if on {
        if !s.is_empty() {
            s.push_str("\n\n");
        }
        // url ends in ?agent=codex: Pipnotch then hides ask_user / read_messages from Codex
        // (`url_agent`). tool_timeout_sec: Codex's default anyway, kept as before.
        // default_tools_approval_mode = "approve": Pipnotch's own tools never need an
        // Allow/Deny (openai/codex config/src/mcp_types.rs, AppToolApproval::Approve). Without
        // it Codex asked "Codex wants to use post_status" in the notch itself (owner, v0.1.4).
        // Only for THIS server; the agent's shell commands / edits still ask as usual.
        s.push_str(&format!("{CODEX_HEADER}\n# Added by Pipnotch (status in the notch)\nurl = \"{}?agent=codex\"\ntool_timeout_sec = 300\ndefault_tools_approval_mode = \"approve\"", url()));
    }
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

/// Which agents are installed, and whether Pipnotch is added to them (Settings → Agents).
#[derive(serde::Serialize)]
pub struct Status {
    pub claude: Option<bool>,
    /// The Claude desktop chat app (None = not installed).
    pub chat: Option<bool>,
    pub codex: Option<bool>,
    pub paste: &'static str,
}

pub(crate) fn claude_installed() -> bool {
    crate::usage::home_dir().join(".claude").is_dir()
}
fn codex_installed() -> bool {
    codex_config().parent().is_some_and(|d| d.is_dir())
}

#[tauri::command]
pub fn mcp_status() -> Status {
    Status {
        claude: claude_installed().then(|| claude_has(&claude_config())),
        chat: (!chat_dirs().is_empty()).then(chat_has),
        codex: codex_installed().then(|| codex_has(&std::fs::read_to_string(codex_config()).unwrap_or_default())),
        paste: PASTE_LINE,
    }
}

/// Settings button: add (on) or remove Pipnotch for "claude" or "codex".
#[tauri::command]
pub fn mcp_set(who: String, on: bool) -> Result<Status, String> {
    match who.as_str() {
        "claude" => {
            // Edit the file ourselves: `claude mcp add` can't set the "timeout" we need.
            // Claude Code reads it when a session starts (so: new sessions only).
            claude_edit(&claude_config(), on)?;
        }
        "codex" => {
            let file = codex_config();
            let old = std::fs::read_to_string(&file).unwrap_or_default();
            let new = codex_edit(&old, on);
            if new != old {
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                let backup = file.with_extension("toml.notchy-backup");
                if file.exists() && !backup.exists() {
                    let _ = std::fs::copy(&file, &backup);
                }
                let tmp = file.with_extension("toml.notchy-tmp");
                std::fs::write(&tmp, new).map_err(|e| e.to_string())?;
                std::fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
            }
            // The tools alone: Codex rarely calls post_status by itself. The global
            // AGENTS.md line asks it to, in every chat (no terminal / trust step needed).
            codex_md_set(on)?;
        }
        "chat" => {
            // The chat app reads this file when it starts: the user restarts it (Settings says so).
            // Store build: the stable alias path (msix.rs), not the versioned package folder.
            let exe = crate::msix::exe_string();
            // Two Claude apps can be installed (normal + Store): adding to one of them is enough.
            let results: Vec<_> = chat_files().iter().map(|f| chat_edit(f, &exe, on)).collect();
            if !(on && results.iter().any(|r| r.is_ok())) {
                results.into_iter().collect::<Result<Vec<_>, _>>()?;
            }
        }
        _ => return Err("unknown agent".into()),
    }
    Ok(mcp_status())
}

// ---------- the Claude desktop CHAT app (no hooks, MCP over stdio only) ----------
//
// Its claude_desktop_config.json only starts local programs that talk JSON-RPC on stdin /
// stdout. So we add `notchy.exe --mcp-stdio` there: a tiny bridge (`stdio_cli`) that
// passes each line to the running Pipnotch's /mcp and prints the answer. Same tools.

/// Where the chat app keeps its config: %APPDATA%\Claude (normal install) and, for the
/// Microsoft Store version, %LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude.
/// Only folders that exist (= the app is installed). Elsewhere: ~/.config/Claude (tests, Linux).
pub(crate) fn chat_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(d).join("Claude"));
    } else {
        dirs.push(crate::usage::home_dir().join(".config").join("Claude"));
    }
    if let Some(pk) = std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Packages")) {
        for e in std::fs::read_dir(pk).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().starts_with("Claude_") {
                dirs.push(e.path().join("LocalCache").join("Roaming").join("Claude"));
            }
        }
    }
    dirs.retain(|d| d.is_dir());
    dirs
}

fn chat_files() -> Vec<PathBuf> {
    chat_dirs().into_iter().map(|d| d.join("claude_desktop_config.json")).collect()
}

/// Add (on) or remove (off) our stdio entry in one chat config file. Ok(true) = changed.
/// Same safety as claude_edit: only our "notchy" key, a broken file is left alone, backup first.
pub(crate) fn chat_edit(file: &Path, exe: &str, on: bool) -> Result<bool, String> {
    let packaged = crate::msix::packaged();
    if packaged {
        crate::msix::drop_private_copy(file);
    }
    chat_edit_as(file, exe, on, packaged)
}

/// `in_place` = the Store build: Windows lets it change this file but not create it (msix.rs, 5).
fn chat_edit_as(file: &Path, exe: &str, on: bool, in_place: bool) -> Result<bool, String> {
    if !on && !file.exists() {
        return Ok(false);
    }
    if in_place && !file.exists() {
        return Err("In the Claude app open Settings → Developer → Edit Config once, then try again".into());
    }
    let (mut root, existed) = load_json(file)?;
    let obj = root.as_object_mut().ok_or("claude_desktop_config.json isn't a JSON object, left alone")?;
    let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or("\"mcpServers\" isn't an object, left alone")?;
    let changed = if on {
        let want = json!({ "command": exe, "args": [STDIO_ARG] });
        if servers.get(NAME) == Some(&want) {
            false
        } else {
            servers.insert(NAME.into(), want);
            true
        }
    } else {
        // Only if it's really ours (a "notchy" entry someone else made is left alone).
        let ours = servers.get(NAME).is_some_and(|v| v["args"].as_array().is_some_and(|a| a.iter().any(|x| x == STDIO_ARG)));
        ours && servers.remove(NAME).is_some()
    };
    if changed && in_place {
        let text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
        crate::msix::edit_in_place(file, &(text + "\n"))?;
    } else if changed {
        save_json(file, &root, existed)?;
    }
    Ok(changed)
}

/// App start: if our chat-app entry is there, point it at the current exe path again
/// (Pipnotch moved, or the Store build: alias path). Never adds it if the user hasn't.
pub fn chat_refresh() {
    let exe = crate::msix::exe_string();
    if exe.is_empty() {
        return;
    }
    for f in chat_files() {
        let ours = load_json(&f).is_ok_and(|(v, _)| {
            v["mcpServers"][NAME]["args"].as_array().is_some_and(|a| a.iter().any(|x| x == STDIO_ARG))
        });
        if ours {
            let _ = chat_edit(&f, &exe, true);
        }
    }
}

fn chat_has() -> bool {
    chat_files().iter().any(|f| load_json(f).is_ok_and(|(v, _)| v["mcpServers"][NAME].is_object()))
}

/// Settings switch / uninstaller: take Pipnotch out of the chat app's config(s).
pub fn chat_remove() {
    for f in chat_files() {
        let _ = chat_edit(&f, "", false);
    }
}

/// `notchy.exe --mcp-stdio` (started by the Claude chat app): one JSON-RPC message per line
/// on stdin → POST to the running Pipnotch's /mcp → its answer as one line on stdout. Ends
/// when the app closes stdin. Pipnotch not running → requests get a polite error.
pub fn stdio_cli() -> i32 {
    use std::io::{BufRead, Write};
    let mut session: Option<String> = None;
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let answer = match http_mcp(&line, session.as_deref()) {
            Some((status, sid, body)) => {
                if sid.is_some() {
                    session = sid;
                }
                (status != 202 && !body.trim().is_empty()).then_some(body)
            }
            None => serde_json::from_str::<Value>(&line).ok().and_then(|v| v.get("id").cloned()).map(|id| {
                error(id, -32000, "Pipnotch isn't running. Start Pipnotch, then try again.").to_string()
            }),
        };
        if let Some(a) = answer {
            let _ = writeln!(out, "{}", a.replace('\n', " "));
            let _ = out.flush();
        }
    }
    0
}

/// POST one message to 127.0.0.1:47821/mcp. Returns (status, Mcp-Session-Id, body).
fn http_mcp(body: &str, session: Option<&str>) -> Option<(u16, Option<String>, String)> {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    let addr: SocketAddr = PORT_MARK.parse().ok()?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(500)).ok()?;
    s.set_read_timeout(Some(reply::ASK_WAIT + Duration::from_secs(20))).ok()?;
    let sid = session.map(|v| format!("Mcp-Session-Id: {v}\r\n")).unwrap_or_default();
    let head = format!(
        "POST /mcp HTTP/1.1\r\nHost: {PORT_MARK}\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\n{sid}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    s.write_all(head.as_bytes()).ok()?;
    s.write_all(body.as_bytes()).ok()?;
    let mut resp = Vec::new();
    let _ = s.read_to_end(&mut resp);
    let text = String::from_utf8_lossy(&resp);
    let (head, rest) = text.split_once("\r\n\r\n")?;
    let status = head.split_whitespace().nth(1)?.parse().ok()?;
    let sid = head.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case("mcp-session-id").then(|| v.trim().to_string())
    });
    Some((status, sid, rest.to_string()))
}

/// Settings switch / uninstaller: take Pipnotch out of Claude Code's ~/.claude.json.
pub fn claude_remove() -> Result<bool, String> {
    claude_edit(&claude_config(), false)
}

/// Same for Codex's config.toml (only our [mcp_servers.notchy] table).
pub fn codex_remove() {
    let file = codex_config();
    if let Ok(old) = std::fs::read_to_string(&file) {
        if codex_has(&old) {
            let _ = std::fs::write(&file, codex_edit(&old, false));
        }
    }
    let _ = codex_md_set(false);
}

/// Is Pipnotch's MCP server in Codex's config.toml (= the "Basic" level works)?
pub(crate) fn codex_mcp_on() -> bool {
    codex_has(&std::fs::read_to_string(codex_config()).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    /// A tiny copy of the real server: /mcp only, on a free port.
    fn serve() -> u16 {
        serve_on("127.0.0.1:0")
    }

    /// Manual check with a REAL agent (the full app can't start on a headless Linux box):
    /// `cargo test --lib mcp_serve_for_real -- --ignored` serves /mcp on 47821 for 60 s, then
    /// `claude mcp list` (with Pipnotch added) should say "notchy … ✓ Connected".
    #[test]
    #[ignore]
    fn mcp_serve_for_real() {
        serve_on("127.0.0.1:47821");
        // Answer any ask_user question after NOTCHY_ANSWER_AFTER seconds (default 70: longer
        // than the 60 s HTTP timeout Claude Code shows in its debug log).
        let after: u64 = std::env::var("NOTCHY_ANSWER_AFTER").ok().and_then(|v| v.parse().ok()).unwrap_or(70);
        for _ in 0..200 {
            std::thread::sleep(Duration::from_secs(1));
            let asks: Vec<_> = crate::agents::with_list(|l| l.iter().filter_map(|s| s.ask.clone()).collect());
            for a in asks {
                let asked = a.until - reply::ASK_WAIT.as_millis() as u64;
                if crate::agents::now_ms() >= asked + after * 1000 {
                    eprintln!("answering ask {} after {after} s", a.id);
                    reply::answer(a.id, "Yes");
                }
            }
        }
    }

    /// Manual check of the Stop-hook reply: like approvals.rs /stop, but "you" type a reply
    /// 3 s after the first stop of each session (a later stop is let through).
    fn fake_stop(mut req: tiny_http::Request) {
        let mut body = String::new();
        let _ = req.as_reader().read_to_string(&mut body);
        let input: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
        let key = format!("Claude:{}", input["session_id"].as_str().unwrap_or("?"));
        crate::agents::edit(&key, "Claude", |s| s.state = "done".into());
        if input["stop_hook_active"] != true {
            reply::drafting(&key, true);
            let k = key.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(3));
                eprintln!("reply: {:?}", reply::send(&k, "Now also say the word PINEAPPLE."));
            });
        } else {
            reply::drafting(&key, false);
        }
        let answer = reply::stop_answer(reply::on_stop_with(&key, Duration::ZERO));
        eprintln!("stop answered: {answer:?}");
        let text = answer.map(|v| v.to_string()).unwrap_or_default();
        let _ = req.respond(tiny_http::Response::from_string(text)
            .with_header(tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap()));
    }

    fn serve_on(addr: &str) -> u16 {
        let server = tiny_http::Server::http(addr).unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        std::thread::spawn(move || {
            for req in server.incoming_requests() {
                if req.url() == "/stop" {
                    std::thread::spawn(move || fake_stop(req));
                } else {
                    std::thread::spawn(move || respond(req));
                }
            }
        });
        port
    }

    /// POST like an MCP client does. Returns (status, Mcp-Session-Id, JSON body).
    fn post(port: u16, body: &Value, sid: Option<&str>) -> (u16, Option<String>, Value) {
        post_to(port, "/mcp", body, sid)
    }
    fn post_to(port: u16, path: &str, body: &Value, sid: Option<&str>) -> (u16, Option<String>, Value) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let b = body.to_string();
        let sid = sid.map(|v| format!("Mcp-Session-Id: {v}\r\n")).unwrap_or_default();
        write!(s, "POST {path} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\n{sid}Content-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        let status = head[9..12].parse().unwrap();
        if status == 200 {
            assert!(head.contains("Content-Type: application/json"), "MCP clients need the JSON type");
        }
        let sid = head.lines().find_map(|l| l.strip_prefix("Mcp-Session-Id: ").map(String::from));
        (status, sid, serde_json::from_str(body).unwrap_or(Value::Null))
    }

    #[test]
    fn mcp_handshake_and_tools_over_http() {
        let port = serve();
        let init = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": { "name": "mcp-probe", "version": "1" } } });
        let (st, sid, v) = post(port, &init, None);
        assert_eq!(st, 200);
        assert_eq!(v["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(v["result"]["serverInfo"]["name"], "notchy");
        assert_eq!(st, 200);
        let sid = sid.expect("session id header");
        let (st, _, _) = post(port, &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }), Some(&sid));
        assert_eq!(st, 202);
        let (_, _, v) = post(port, &json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }), Some(&sid));
        let names: Vec<&str> = v["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["ask_user", "post_status", "read_messages", "add_tasks"]);
        // Marked harmless, so agents (Codex) don't ask the user to allow them.
        for t in v["result"]["tools"].as_array().unwrap() {
            assert_eq!(t["annotations"]["destructiveHint"], false);
            assert_eq!(t["annotations"]["openWorldHint"], false);
        }

        // post_status: lands on a card named after the client.
        let call = |id: u64, name: &str, args: Value| json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": args } });
        let (_, _, v) = post(port, &call(3, "post_status", json!({ "text": "Running the tests", "folder": "mcp-test" })), Some(&sid));
        assert_eq!(v["result"]["content"][0]["text"], "Shown.");
        let key = reply::pick("Mcp-probe", "");
        assert_eq!(key, "Mcp-probe:mcp:mcp-test"); // its own card, named after the folder

        // read_messages: what you typed in the notch while it worked.
        assert_eq!(reply::send(&key, "skip the slow tests"), reply::Sent::Queued);
        let (_, _, v) = post(port, &call(9, "add_tasks", json!({ "titles": ["Restart the server\nnow", " "] })), Some(&sid));
        assert_eq!(v["result"]["content"][0]["text"], "Added 1 to the user's to-do list.");
        let (_, _, v) = post(port, &call(4, "read_messages", json!({})), Some(&sid));
        assert!(v["result"]["content"][0]["text"].as_str().unwrap().ends_with("skip the slow tests"));
        let (_, _, v) = post(port, &call(5, "read_messages", json!({})), Some(&sid));
        assert_eq!(v["result"]["content"][0]["text"], "No new messages from the user.");

        // ask_user: held open until you answer in the notch.
        let asker = std::thread::spawn(move || {
            post(port, &call(6, "ask_user", json!({ "question": "Ship it?", "options": ["Yes", "No"] })), Some(&sid)).2
        });
        let k2 = key.clone();
        let id = loop {
            if let Some(a) = crate::agents::with_list(|l| l.iter().find(|s| s.key == k2).and_then(|s| s.ask.clone())) {
                break a.id;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(reply::answer(id, "Yes"));
        let v = asker.join().unwrap();
        assert_eq!(v["id"], 6);
        assert_eq!(v["result"]["content"][0]["text"], "The user answered: Yes");

        // Unknown method → JSON-RPC error, broken JSON → parse error.
        let (_, _, v) = post(port, &json!({ "jsonrpc": "2.0", "id": 7, "method": "nope" }), None);
        assert_eq!(v["error"]["code"], -32601);
    }

    #[test]
    fn mcp_chat_config_add_remove() {
        let d = std::env::temp_dir().join(format!("notchy-chat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("claude_desktop_config.json");
        let original = r#"{"mcpServers":{"files":{"command":"npx","args":["fs"]}},"globalShortcut":"Ctrl+Space"}"#;
        std::fs::write(&f, original).unwrap();
        assert_eq!(chat_edit(&f, "C:\\Pipnotch\\notchy.exe", true), Ok(true));
        assert_eq!(chat_edit(&f, "C:\\Pipnotch\\notchy.exe", true), Ok(false));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["notchy"], json!({ "command": "C:\\Pipnotch\\notchy.exe", "args": [STDIO_ARG] }));
        assert_eq!(v["mcpServers"]["files"]["command"], "npx"); // theirs kept
        assert_eq!(chat_edit(&f, "", false), Ok(true));
        let back: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(back, serde_json::from_str::<Value>(original).unwrap());
        // Someone else's "notchy" entry is not ours: left alone.
        std::fs::write(&f, r#"{"mcpServers":{"notchy":{"command":"other"}}}"#).unwrap();
        assert_eq!(chat_edit(&f, "", false), Ok(false));
        // Broken file: left alone. Missing file + remove: nothing to do.
        std::fs::write(&f, "{ oops").unwrap();
        assert!(chat_edit(&f, "x", true).is_err());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{ oops");
        assert_eq!(chat_edit(&d.join("none.json"), "", false), Ok(false));
        // The Store build changes the file where it is, and never makes a new one.
        let e = chat_edit_as(&d.join("none.json"), "x", true, true).unwrap_err();
        assert!(e.contains("Edit Config") && !d.join("none.json").exists());
        std::fs::write(&f, original).unwrap();
        assert_eq!(chat_edit_as(&f, "notchy.exe", true, true), Ok(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!((&v["mcpServers"]["notchy"]["command"], &v["mcpServers"]["files"]["command"]), (&json!("notchy.exe"), &json!("npx")));
        assert_eq!(chat_edit_as(&f, "", false, true), Ok(true));
        assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string(&f).unwrap()).unwrap(), serde_json::from_str::<Value>(original).unwrap());
        assert!(!f.with_extension("json.notchy-tmp").exists());
    }

    #[test]
    fn mcp_agent_names() {
        assert_eq!(agent_name("claude-code"), "Claude");
        assert_eq!(agent_name("codex-mcp-client"), "Codex");
        assert_eq!(agent_name("antigravity"), "Antigravity");
        assert_eq!(agent_name("cursor"), "Cursor");
    }

    #[test]
    fn mcp_ask_user_times_out_politely() {
        let v = call("Tester", "ask_user", &json!({ "question": "Anyone?" }), Duration::from_millis(30));
        assert!(v["result"].is_null() && v["content"][0]["text"].as_str().unwrap().starts_with("No answer yet"));
        let v = call("Tester", "ask_user", &json!({ "question": " " }), Duration::from_millis(30));
        assert_eq!(v["isError"], true);
    }

    #[test]
    fn mcp_claude_config_add_remove() {
        let d = std::env::temp_dir().join(format!("notchy-mcp-claude-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join(".claude.json");
        std::fs::write(&f, r#"{"numStartups":3,"mcpServers":{"other":{"type":"stdio","command":"x"}}}"#).unwrap();
        assert!(!claude_has(&f));
        assert_eq!(claude_edit(&f, true), Ok(true));
        assert_eq!(claude_edit(&f, true), Ok(false)); // already there
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["notchy"], json!({ "type": "http", "url": "http://127.0.0.1:47821/mcp", "timeout": 300000 }));
        assert_eq!(v["mcpServers"]["other"]["command"], "x"); // theirs kept
        assert_eq!(v["numStartups"], 3);
        assert!(claude_has(&f));
        assert_eq!(claude_edit(&f, false), Ok(true));
        assert!(!claude_has(&f));
        // Broken file: left alone.
        std::fs::write(&f, "{oops").unwrap();
        assert!(claude_edit(&f, true).is_err());
    }

    #[test]
    fn mcp_codex_config_add_remove() {
        let original = "model = \"o4\"\n\n[mcp_servers.docs]\ncommand = \"docs\"\n";
        let added = codex_edit(original, true);
        assert!(codex_has(&added));
        assert!(added.starts_with(original.trim_end()));
        // ?agent=codex: Codex gets the short tool list (no ask_user / read_messages).
        assert!(added.contains("url = \"http://127.0.0.1:47821/mcp?agent=codex\""));
        // Pipnotch's own tools are pre-approved (no "Codex wants to use post_status" card).
        assert!(added.contains("default_tools_approval_mode = \"approve\""));
        // An older Pipnotch's table (no approval line) is brought up to date.
        let old_table = format!("{original}\n{CODEX_HEADER}\nurl = \"{}\"\n", url());
        assert!(codex_edit(&old_table, true).contains("default_tools_approval_mode"));
        assert!(codex_edit(&old_table, true).contains("/mcp?agent=codex\""), "v0.1.5 url brought up to date");
        assert_eq!(codex_edit(&added, true), added); // adding twice = same file
        // Our table in the middle of the file: only it goes.
        let middle = format!("{added}\n[profiles.fast]\nmodel = \"mini\"\n");
        let removed = codex_edit(&middle, false);
        assert!(!codex_has(&removed));
        assert!(removed.contains("[mcp_servers.docs]\ncommand = \"docs\"") && removed.contains("[profiles.fast]\nmodel = \"mini\""));
        assert_eq!(codex_edit("", true).lines().next(), Some(CODEX_HEADER));
        assert_eq!(codex_edit(&codex_edit("", true), false), "");
    }

    /// Manual: write Pipnotch's Codex setup (config.toml + AGENTS.md) into $CODEX_HOME, or with
    /// NOTCHY_OFF=1 take it out again. Then e.g. `codex mcp list` / `codex debug prompt-input`.
    #[test]
    #[ignore]
    fn mcp_codex_setup_for_real() {
        assert!(std::env::var_os("CODEX_HOME").is_some(), "set CODEX_HOME to a test folder");
        mcp_set("codex".into(), std::env::var_os("NOTCHY_OFF").is_none()).unwrap();
    }

    /// Owner, v0.1.5: Codex must ask in its own chat, never through the notch. Its tool list
    /// has no ask_user / read_messages, whether we know it by the url flag or by its client
    /// name; calls anyway are refused. Claude (and any other client) keeps every tool.
    #[test]
    fn mcp_codex_gets_no_ask_user() {
        let port = serve();
        let names = |v: &Value| -> Vec<String> {
            v["result"]["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
        };
        let init = |client: &str| json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": client, "version": "1" } } });
        let list = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
        // (path, client name, is Codex)
        for (path, client, codex) in [
            ("/mcp?agent=codex", "codex-mcp-client", true),
            ("/mcp?agent=codex", "something-else", true), // url flag alone is enough
            ("/mcp", "codex-mcp-client", true),           // client name alone is enough
            ("/mcp", "claude-code", false),
            ("/mcp", "mcp-probe", false),
        ] {
            let (st, sid, v) = post_to(port, path, &init(client), None);
            assert_eq!(st, 200, "{path} {client}");
            let instr = v["result"]["instructions"].as_str().unwrap();
            assert_eq!(instr.contains("ask_user"), !codex, "{path} {client}: instructions");
            let (_, _, v) = post_to(port, path, &list, sid.as_deref());
            let want: &[&str] = if codex { &["post_status", "add_tasks"] } else { &["ask_user", "post_status", "read_messages", "add_tasks"] };
            assert_eq!(names(&v), want, "{path} {client}");
        }
        // A Codex session id we don't know (Pipnotch restarted): the url flag still holds.
        let (_, _, v) = post_to(port, "/mcp?agent=codex", &list, Some("notchy-gone-1"));
        assert_eq!(names(&v), ["post_status", "add_tasks"]);
        // Old tool list in Codex's memory: ask_user / read_messages are refused, not shown.
        for tool in NOT_FOR_CODEX {
            let call = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": tool, "arguments": { "question": "Ship?" } } });
            let (_, _, v) = post_to(port, "/mcp?agent=codex", &call, None);
            assert_eq!(v["result"]["isError"], true, "{tool}");
            assert!(v["result"]["content"][0]["text"].as_str().unwrap().contains("own chat"));
        }
        assert!(agents::with_list(|l| l.iter().all(|s| !(s.agent == "Codex" && s.ask.is_some()))), "no Codex question card");
        assert_eq!(url_agent("/mcp?agent=CODEX&x=1"), Some("Codex"));
        assert_eq!(url_agent("/mcp"), None);
        // The tool description asks for the final answer / question in the done text.
        let post = tools().as_array().unwrap().iter().find(|t| t["name"] == "post_status").cloned().unwrap();
        assert!(post["description"].as_str().unwrap().contains("question"));
    }

    #[test]
    fn mcp_codex_agents_md_block() {
        // The user's own text stays byte for byte; adding twice = once; removing = back.
        for user in ["", "Always answer in English.", "# Mine\r\n\r\nUse tabs.\r\n", "a\n\n\n"] {
            let on = md_edit(user, true);
            assert_eq!(on.matches(MD_START).count(), 1, "{user:?}");
            assert_eq!(md_edit(&on, true), on);
            assert!(on.contains("post_status") && on.starts_with(user.trim_end_matches('\n')));
            assert_eq!(md_edit(&on, false), if user.is_empty() { "".to_string() } else if user.ends_with('\n') { user.to_string() } else { format!("{user}\n") });
        }
        // User text after our block survives too.
        let mid = format!("{}More rules.\n", md_edit("Top.\n", true));
        assert_eq!(md_edit(&mid, false), "Top.\nMore rules.\n");
    }
}
