// Real Claude plan % (5h + week) straight from Anthropic, using the login that
// Claude Code already saved on this PC. Works even when you only chat in the
// desktop app, as long as terminal Claude Code was logged in once.
//
// How: read `accessToken` from ~/.claude/.credentials.json ("claudeAiOauth"), then
//   GET https://api.anthropic.com/api/oauth/usage
//   Authorization: Bearer <token>, anthropic-beta: oauth-2025-04-20
// → {"five_hour":{"utilization":26.0,"resets_at":"2026-…Z"},"seven_day":{…}}
// This endpoint is UNOFFICIAL (used by Claude Code's own /usage screen). If it
// changes, we just fall back to the status line / guesses.
//
// Safety rules:
// - We only READ the credentials file. We never refresh the token ourselves: refresh
//   tokens are single-use, so refreshing without saving would log Claude Code out.
//   When the token has expired we say so; running Claude Code once renews it.
// - The token goes to curl through stdin (`-K -`), never on the command line, so
//   other programs can't see it in the process list. Nothing else is sent.
// - Asked at most every 2 minutes (10 minutes after an error / "too many requests").

use crate::usage::{reset_time, set_live, ClaudeLive};
use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Mutex;

const EVERY: i64 = 120;
const AFTER_ERROR: i64 = 600;

/// What happened the last time we asked. Shown in the usage tab footer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Login {
    Unknown, // not tried yet
    Ok,      // real numbers from your login
    NoFile,  // no credentials file (terminal Claude Code never logged in here)
    Expired, // token too old: open Claude Code once to renew it
    Failed,  // offline, server said no, or the answer changed shape
}

impl Login {
    pub fn as_str(self) -> &'static str {
        match self {
            Login::Unknown => "",
            Login::Ok => "ok",
            Login::NoFile => "none",
            Login::Expired => "expired",
            Login::Failed => "failed",
        }
    }
}

struct State {
    next_try: i64,
    last: Login,
}
static STATE: Mutex<State> = Mutex::new(State { next_try: 0, last: Login::Unknown });

/// The latest status, without asking anyone (instant).
pub fn last() -> Login {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).last
}

/// True if `refresh` would really ask Anthropic now (not throttled).
pub fn due(now: i64) -> bool {
    now >= STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try
}

/// Called by usage_read on a background thread (off the UI thread). Asks Anthropic if it's time to, then
/// returns the latest status. Real numbers go through `set_live`, same as the status line.
pub fn refresh(claude_dir: &Path, now: i64) -> Login {
    {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if now < s.next_try {
            return s.last;
        }
        // Claim this try, so a second tab-open while curl runs doesn't start another one.
        s.next_try = now + 30;
    }
    let (result, wait) = match ask(claude_dir, now) {
        Ok(live) => {
            set_live(live);
            (Login::Ok, EVERY)
        }
        Err(Login::Failed) => (Login::Failed, AFTER_ERROR),
        Err(other) => (other, EVERY), // NoFile/Expired: cheap to re-check (just a file read)
    };
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.next_try = now + wait;
    s.last = result;
    result
}

/// Runs once when Notchy starts (its own thread), so the real % is already there when
/// you first open the usage tab. Right after Windows sign-in the network is often not up
/// yet, so a failed try is retried every 30 s for about 5 minutes (instead of waiting the
/// normal 10 minutes). No file / expired login: nothing to retry, stop.
pub fn at_startup(app: &tauri::AppHandle) {
    std::thread::sleep(std::time::Duration::from_secs(5));
    for _ in 0..10 {
        // Clear the wait so this try really asks (the tab may have tried and failed already).
        STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try = 0;
        let now = crate::usage::now();
        let result = refresh(&crate::usage::claude_dir(&crate::usage::home_dir()), now);
        let _ = tauri::Emitter::emit(app, "claude-limits", ());
        if result != Login::Failed {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}

fn ask(claude_dir: &Path, now: i64) -> Result<ClaudeLive, Login> {
    let text = std::fs::read_to_string(claude_dir.join(".credentials.json"))
        .map_err(|_| Login::NoFile)?;
    let token = token_from(&text, now)?;
    let body = fetch(&token).ok_or(Login::Failed)?;
    let v: Value = serde_json::from_str(&body).map_err(|_| Login::Failed)?;
    parse_usage(&v).ok_or(Login::Failed)
}

/// Picks the access token out of the credentials file; Expired if it's past expiresAt
/// (milliseconds), with a minute to spare.
fn token_from(text: &str, now: i64) -> Result<String, Login> {
    let v: Value = serde_json::from_str(text).map_err(|_| Login::NoFile)?;
    let o = &v["claudeAiOauth"];
    let token = o["accessToken"].as_str().filter(|t| !t.is_empty()).ok_or(Login::NoFile)?;
    // A token with odd characters can't be put in a curl config line safely.
    if token.chars().any(|c| c == '"' || c == '\\' || c.is_control() || c.is_whitespace()) {
        return Err(Login::Failed);
    }
    if let Some(ms) = o["expiresAt"].as_i64() {
        if ms / 1000 < now + 60 {
            return Err(Login::Expired);
        }
    }
    Ok(token.to_string())
}

/// "utilization" is already a percent (0–100). Windows that are null (not used yet) are skipped.
pub fn parse_usage(v: &Value) -> Option<ClaudeLive> {
    let win = |k: &str| Some((v[k]["utilization"].as_f64()?, reset_time(&v[k]["resets_at"])));
    let live = ClaudeLive { five: win("five_hour"), week: win("seven_day") };
    (live.five.is_some() || live.week.is_some()).then_some(live)
}

/// Runs curl (built into Windows 10/11, same one the status line uses). Returns the
/// body only for HTTP 200.
fn fetch(token: &str) -> Option<String> {
    let exe = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut cmd = Command::new(exe);
    cmd.args(["-s", "-m", "10", "-K", "-", "-w", "\n%{http_code}"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no black console flash
    }
    let mut child = cmd.spawn().ok()?;
    let config = format!(
        "url = \"https://api.anthropic.com/api/oauth/usage\"\n\
         header = \"Authorization: Bearer {token}\"\n\
         header = \"anthropic-beta: oauth-2025-04-20\"\n\
         header = \"Accept: application/json\"\n"
    );
    child.stdin.take()?.write_all(config.as_bytes()).ok()?; // stdin closes here
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n')?;
    (code.trim() == "200").then(|| body.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_parses_usage_answer() {
        let v: Value = serde_json::from_str(
            r#"{"five_hour":{"utilization":26.0,"resets_at":"2026-12-14T15:00:00.000000+00:00"},
                "seven_day":{"utilization":11,"resets_at":"2026-12-18T09:00:00Z"},
                "seven_day_opus":null}"#,
        )
        .unwrap();
        let l = parse_usage(&v).unwrap();
        assert_eq!(l.five.unwrap().0, 26.0);
        assert!(l.five.unwrap().1.is_some(), "reset time read");
        assert_eq!(l.week.unwrap().0, 11.0);
        assert!(parse_usage(&serde_json::json!({"five_hour": null})).is_none());
    }

    #[test]
    fn login_token_rules() {
        let now = 1_800_000_000;
        let f = |exp: i64| format!(r#"{{"claudeAiOauth":{{"accessToken":"sk-ant-oat01-abc","expiresAt":{exp}}}}}"#);
        assert_eq!(token_from(&f((now + 3600) * 1000), now).unwrap(), "sk-ant-oat01-abc");
        assert_eq!(token_from(&f((now - 10) * 1000), now), Err(Login::Expired));
        assert_eq!(token_from("{}", now), Err(Login::NoFile));
        assert_eq!(token_from(r#"{"claudeAiOauth":{"accessToken":"a\"b"}}"#, now), Err(Login::Failed));
    }
}
