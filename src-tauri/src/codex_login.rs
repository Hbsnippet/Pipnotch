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
}
static STATE: Mutex<State> = Mutex::new(State { next_try: 0, windows: Vec::new(), plan: None });

pub fn codex_home(home: &Path) -> PathBuf {
    std::env::var_os("CODEX_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".codex"))
}

/// Latest real windows (instant, no network).
pub fn last() -> (Vec<Window>, Option<String>) {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    (s.windows.clone(), s.plan.clone())
}

pub fn due(now: i64) -> bool {
    now >= STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try
}

/// Asks OpenAI if it's time to (run on a background thread).
pub fn refresh(home: &Path, now: i64) {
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
        Some((w, plan)) => {
            s.windows = w;
            s.plan = plan;
            s.next_try = now + 120;
        }
        None => s.next_try = now + 600,
    }
}

fn ask(home: &Path) -> Option<(Vec<Window>, Option<String>)> {
    let auth: Value = serde_json::from_str(&std::fs::read_to_string(codex_home(home).join("auth.json")).ok()?).ok()?;
    let token = auth["tokens"]["access_token"].as_str().filter(|t| safe(t))?;
    let mut cfg = format!(
        "url = \"https://chatgpt.com/backend-api/wham/usage\"\n\
         header = \"Authorization: Bearer {token}\"\n\
         header = \"Accept: application/json\"\n\
         header = \"User-Agent: codex-cli\"\n"
    );
    if let Some(acc) = auth["tokens"]["account_id"].as_str().filter(|a| safe(a)) {
        cfg += &format!("header = \"ChatGPT-Account-Id: {acc}\"\n");
    }
    let (code, body) = curl(&cfg)?;
    if code != 200 {
        return None;
    }
    parse(&serde_json::from_str(&body).ok()?)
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
