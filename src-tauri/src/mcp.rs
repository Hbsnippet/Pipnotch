//! Notchy as an MCP server, so coding agents can talk to you through the notch.
//!
//! Lives on the same local hook server (approvals.rs, 127.0.0.1:47821, path `/mcp`), using
//! MCP's "streamable HTTP" transport in its simplest form: each JSON-RPC request is one
//! POST and the answer is plain JSON (no event stream; GET answers 405 as the spec allows).
//!
//! Tools (the logic is in reply.rs):
//!   ask_user(question, options?, folder?)  → shows the question in the Agents card, waits
//!                                            for your answer (up to reply::ASK_WAIT)
//!   post_status(text, folder?)             → "what I'm doing" line on its card
//!   read_messages(folder?)                 → what you typed in the notch while it worked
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
const PROTOCOL: &str = "2025-06-18";
/// Versions we answer as-is if the client asks for them (all are fine for plain tools).
const KNOWN: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

/// The line users paste into their agent's instructions (Settings → Agents shows it).
pub const PASTE_LINE: &str = "When you need my input or a decision, ask me with the notchy ask_user tool (it pops up on my screen). Between steps, call notchy read_messages to see if I sent you guidance.";

/// Sent to the agent when it connects (MCP "instructions"), so it knows when to use us.
const INSTRUCTIONS: &str = "Notchy shows your work in a small bar at the top of the user's screen. \
When you need a decision, a choice or any input from the user, call ask_user instead of ending your turn \
with a question: the user answers right there. Call read_messages now and then during long tasks: the user \
may have sent you guidance. post_status is optional.";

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
    let r = handle(&body, sid.as_deref());
    let mut resp = Response::from_string(r.body).with_status_code(r.status);
    if r.status != 202 {
        resp.add_header(Header::from_bytes("Content-Type", "application/json").unwrap());
    }
    if let Some(s) = r.session {
        resp.add_header(Header::from_bytes("Mcp-Session-Id", s).unwrap());
    }
    let _ = req.respond(resp);
}

/// One POST /mcp. `session` = the client's `Mcp-Session-Id` header, if any.
pub fn handle(body: &str, session: Option<&str>) -> Reply {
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
                map.insert(sid.clone(), agent_name(client));
            }
            let mut r = rpc_reply(200, ok(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": NAME, "title": "Notchy", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS,
            })));
            r.session = Some(sid);
            r
        }
        "ping" => rpc_reply(200, ok(id, json!({}))),
        "tools/list" => rpc_reply(200, ok(id, json!({ "tools": tools() }))),
        "tools/call" => {
            let name = msg["params"]["name"].as_str().unwrap_or("");
            let args = &msg["params"]["arguments"];
            let result = call(&agent, name, args, reply::ASK_WAIT);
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

fn tools() -> Value {
    let folder = json!({ "type": "string",
        "description": "Name of your current working folder (e.g. \"api-server\"), so Notchy shows this on the right session." });
    json!([
        {
            "name": "ask_user",
            "title": "Ask the user",
            "description": "Ask the user a question. It pops up in the Notchy bar at the top of their screen with optional quick-answer buttons and a text box. Returns their answer. Waits up to about 2 minutes; if they don't answer in time you get a note saying so (carry on with your best judgment or ask again later).",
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
            "description": "Show a short line about what you're doing now (e.g. \"Running the tests\") on your card in Notchy. Doesn't wait for the user.",
            "inputSchema": { "type": "object", "properties": {
                "text": { "type": "string", "description": "One short line." },
                "folder": folder,
            }, "required": ["text"] },
        },
        {
            "name": "read_messages",
            "title": "Read the user's messages",
            "description": "Get messages the user typed to you in Notchy since you last checked (guidance or corrections sent while you work). Returns them oldest first, or says there are none.",
            "inputSchema": { "type": "object", "properties": { "folder": folder } },
        },
        {
            "name": "add_tasks",
            "title": "Add to the user's to-do list",
            "description": "Add items to the user's own to-do list in Notchy (Timer tab / Tasks widget), e.g. follow-ups they must do themselves after your work (\"Restart the server\", \"Review the PR\"). Doesn't wait for the user.",
            "inputSchema": { "type": "object", "properties": {
                "titles": { "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 10,
                    "description": "One short line per to-do." },
            }, "required": ["titles"] },
        },
    ])
}

/// Run one tool. `wait` = how long ask_user waits (tests use a short one).
pub(crate) fn call(agent: &str, name: &str, args: &Value, wait: Duration) -> Value {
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
            reply::post_status(&key, args["text"].as_str().unwrap_or(""));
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

// ---------- adding Notchy to Claude Code / Codex ----------

pub fn url() -> String {
    format!("http://{PORT_MARK}/mcp")
}

fn claude_config() -> PathBuf {
    // Claude Code keeps user-scope MCP servers in ~/.claude.json (or $CLAUDE_CONFIG_DIR/.claude.json).
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(|d| PathBuf::from(d).join(".claude.json"))
        .unwrap_or_else(|| crate::usage::home_dir().join(".claude.json"))
}

fn codex_config() -> PathBuf {
    std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::usage::home_dir().join(".codex"))
        .join("config.toml")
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
        // tool_timeout_sec: ask_user may wait ~2 minutes for you (Codex's default is 300 s
        // anyway; written out so it's clear and stays enough).
        s.push_str(&format!("{CODEX_HEADER}\n# Added by Notchy (ask_user / read_messages in the notch)\nurl = \"{}\"\ntool_timeout_sec = 300", url()));
    }
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

/// Which agents are installed, and whether Notchy is added to them (Settings → Agents).
#[derive(serde::Serialize)]
pub struct Status {
    pub claude: Option<bool>,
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
        codex: codex_installed().then(|| codex_has(&std::fs::read_to_string(codex_config()).unwrap_or_default())),
        paste: PASTE_LINE,
    }
}

/// Settings button: add (on) or remove Notchy for "claude" or "codex".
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
        }
        _ => return Err("unknown agent".into()),
    }
    Ok(mcp_status())
}

/// Settings switch / uninstaller: take Notchy out of Claude Code's ~/.claude.json.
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpStream;

    /// A tiny copy of the real server: /mcp only, on a free port.
    fn serve() -> u16 {
        serve_on("127.0.0.1:0")
    }

    /// Manual check with a REAL agent (the full app can't start on a headless Linux box):
    /// `cargo test --lib mcp_serve_for_real -- --ignored` serves /mcp on 47821 for 60 s, then
    /// `claude mcp list` (with Notchy added) should say "notchy … ✓ Connected".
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
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let b = body.to_string();
        let sid = sid.map(|v| format!("Mcp-Session-Id: {v}\r\n")).unwrap_or_default();
        write!(s, "POST /mcp HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\n{sid}Content-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len()).unwrap();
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

        // post_status: lands on a card named after the client.
        let call = |id: u64, name: &str, args: Value| json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": { "name": name, "arguments": args } });
        let (_, _, v) = post(port, &call(3, "post_status", json!({ "text": "Running the tests", "folder": "mcp-test" })), Some(&sid));
        assert_eq!(v["result"]["content"][0]["text"], "Shown.");
        let key = reply::pick("Mcp-probe", "");
        assert_eq!(key, "Mcp-probe:mcp");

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
        assert!(added.contains("url = \"http://127.0.0.1:47821/mcp\""));
        assert_eq!(codex_edit(&added, true), added); // adding twice = same file
        // Our table in the middle of the file: only it goes.
        let middle = format!("{added}\n[profiles.fast]\nmodel = \"mini\"\n");
        let removed = codex_edit(&middle, false);
        assert!(!codex_has(&removed));
        assert!(removed.contains("[mcp_servers.docs]\ncommand = \"docs\"") && removed.contains("[profiles.fast]\nmodel = \"mini\""));
        assert_eq!(codex_edit("", true).lines().next(), Some(CODEX_HEADER));
        assert_eq!(codex_edit(&codex_edit("", true), false), "");
    }
}
