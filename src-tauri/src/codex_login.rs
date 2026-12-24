//! Real Codex limits (5h + week %) straight from OpenAI, using the login Codex already
//! saved on this PC (~/.codex/auth.json, or CODEX_HOME). Works for the Codex CLI and the
//! Codex desktop app, even when there's no recent session in the log files.
//!
//!   GET https://chatgpt.com/backend-api/wham/usage
//!   Authorization: Bearer <tokens.access_token>, ChatGPT-Account-Id: <tokens.account_id>
//!   → {"plan_type":"plus","rate_limit":{"primary_window":{"used_percent":12,
//!      "reset_at":1766000000,"limit_window_seconds":18000},"secondary_window":{…}}}
//! Unofficial (Codex's own /status uses it; open-source usage meters too).
//! We only READ auth.json; Codex renews its own login (every ~8 days).
//! Asked at most every 2 minutes (10 after an error), only when the usage tab wants it.

use crate::claude_login::{curl, safe};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// One real window: (label "5h"/"week", used %, resets at unix secs).
pub type Window = (String, f64, Option<i64>);

struct State {
    next_try: i64,
    windows: Vec<Window>,
    plan: Option<String>,
    /// Shown in the usage tab: "" (not checked yet), "live", "none" (not logged in),
    /// "expired" (OpenAI said the login is no good) or "failed" (offline / other error).
    status: &'static str,
}
static STATE: Mutex<State> =
    Mutex::new(State { next_try: 0, windows: Vec::new(), plan: None, status: "" });

/// Codex login status for the usage tab (see `State::status`).
pub fn status() -> &'static str {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).status
}

/// Ask OpenAI again on the next refresh (after "Connect Codex" finished).
pub fn force_soon() {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try = 0;
}

/// Back to "not checked yet" (claude_login::allow: the permission changed).
pub fn reset() {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) =
        State { next_try: 0, windows: Vec::new(), plan: None, status: "" };
}

pub fn codex_home(home: &Path) -> PathBuf {
    std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".codex"))
}

/// Latest real windows (instant, no network).
pub fn last() -> (Vec<Window>, Option<String>) {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    (s.windows.clone(), s.plan.clone())
}

pub fn due(now: i64) -> bool {
    crate::claude_login::allowed() && now >= STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try
}

/// Asks OpenAI if it's time to (run on a background thread).
pub fn refresh(home: &Path, now: i64) {
    if !crate::claude_login::allowed() {
        return; // the user hasn't said yes to using saved sign-ins
    }
    {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if now < s.next_try {
            return;
        }
        s.next_try = now + 30;
    }
    let got = ask(home);
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    match got {
        Ok((w, plan)) => {
            s.windows = w;
            s.plan = plan;
            s.status = "live";
            s.next_try = now + 120;
        }
        Err(why) => {
            s.status = why;
            // Logged out / expired: the old numbers are no longer "live".
            if why != "failed" {
                s.windows.clear();
            }
            s.next_try = now + 600;
        }
    }
}

/// Real windows, or why not: "none" / "expired" / "failed".
fn ask(home: &Path) -> Result<(Vec<Window>, Option<String>), &'static str> {
    let text = std::fs::read_to_string(codex_home(home).join("auth.json")).map_err(|_| "none")?;
    let auth: Value = serde_json::from_str(&text).map_err(|_| "none")?;
    let token = auth["tokens"]["access_token"].as_str().filter(|t| safe(t)).ok_or("none")?;
    let mut cfg = format!(
        "url = \"https://chatgpt.com/backend-api/wham/usage\"\n\
         header = \"Authorization: Bearer {token}\"\n\
         header = \"Accept: application/json\"\n\
         header = \"User-Agent: codex-cli\"\n"
    );
    if let Some(acc) = auth["tokens"]["account_id"].as_str().filter(|a| safe(a)) {
        cfg += &format!("header = \"ChatGPT-Account-Id: {acc}\"\n");
    }
    let (code, body) = curl(&cfg).ok_or("failed")?;
    match code {
        200 => serde_json::from_str(&body).ok().and_then(|v| parse(&v)).ok_or("failed"),
        401 | 403 => Err("expired"),
        _ => Err("failed"),
    }
}

/// "Connect Codex" button (usage tab). Runs Codex's OWN `codex login` in a small console
/// window: it opens your normal browser, you sign in to ChatGPT, Codex saves auth.json.
/// Same flow as Claude's button (cli_login.rs): we watch auth.json, fetch the live %,
/// and the notch says "Codex connected · live limits on".
/// `async` because commands that start windows/processes must not block the UI thread.
/// Returns "browser" (sign-in opened in your browser), or "nocli" when the Codex CLI isn't
/// found anywhere (cli_login::find also looks outside PATH), like `claude_connect`.
#[tauri::command]
pub async fn codex_connect(app: tauri::AppHandle) -> Result<String, String> {
    use crate::cli_login;
    // First Connect click = the yes to use the saved sign-in. It may already work.
    if crate::agent_setup::allow_limits(&app) {
        let app2 = app.clone();
        let ok = tauri::async_runtime::spawn_blocking(move || {
            refresh(&crate::usage::home_dir(), crate::usage::now());
            let ok = status() == "live";
            if ok { cli_login::emit_connected(&app2, "codex", true) }
            ok
        }).await.unwrap_or(false);
        if ok {
            return Ok("connected".into());
        }
    }
    let Some(exe) = cli_login::find("codex").or_else(|| crate::codex_setup::downloaded(&app)) else {
        return Ok("nocli".into());
    };
    connect_with(app, &exe)?;
    Ok("browser".into())
}

/// Run `<exe> login` in a console and watch auth.json (also after codex_setup's download).
pub fn connect_with(app: tauri::AppHandle, exe: &std::path::Path) -> Result<(), String> {
    let auth = codex_home(&crate::usage::home_dir()).join("auth.json");
    crate::cli_login::start(app, "codex", "Connect Codex", exe, "login", auth, || {
        force_soon();
        refresh(&crate::usage::home_dir(), crate::usage::now());
        status() == "live"
    })
}

/// rate_limit.primary_window / secondary_window → our windows. A window's length
/// decides its label (5 hours → "5h", a week → "week").
pub fn parse(v: &Value) -> Option<(Vec<Window>, Option<String>)> {
    let rl = &v["rate_limit"];
    let mut out = Vec::new();
    for key in ["primary_window", "secondary_window"] {
        let w = &rl[key];
        let Some(pct) = w["used_percent"].as_f64() else { continue };
        let secs = w["limit_window_seconds"].as_i64().unwrap_or(0);
        let label = if secs >= 24 * 3600 { "week".to_string() } else { format!("{}h", (secs / 3600).max(1)) };
        out.push((label, pct, crate::usage::reset_time(&w["reset_at"])));
    }
    let plan = v["plan_type"].as_str().map(String::from);
    (!out.is_empty()).then_some((out, plan))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_live_parses() {
        let v: Value = serde_json::from_str(
            r#"{"plan_type":"plus","rate_limit":{"primary_window":{"used_percent":12,"reset_at":1766000000,"limit_window_seconds":18000},
                "secondary_window":{"used_percent":40.5,"reset_at":1766500000,"limit_window_seconds":604800}}}"#,
        )
        .unwrap();
        let (w, plan) = parse(&v).unwrap();
        assert_eq!(w[0], ("5h".to_string(), 12.0, Some(1766000000)));
        assert_eq!(w[1].0, "week");
        assert_eq!(plan.as_deref(), Some("plus"));
        assert!(parse(&serde_json::json!({"rate_limit": null})).is_none());
    }
}
