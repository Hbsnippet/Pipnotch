// Real Claude plan % (5h + week) straight from Anthropic. Sources, best first:
//
// 1. The Claude DESKTOP app's login (Windows, claude_desktop.rs): its claude.ai
//    `sessionKey` → GET https://claude.ai/api/organizations (pick the chat org) →
//    GET /api/organizations/{uuid}/usage. Same numbers as claude.ai Settings → Usage.
// 2. Terminal Claude Code's login, ~/.claude/.credentials.json ("claudeAiOauth"):
//    GET https://api.anthropic.com/api/oauth/usage (Bearer token). An expired token is
//    renewed (POST platform.claude.com/v1/oauth/token, as Claude Code does) and saved
//    back into the same file, so Claude Code keeps working with it.
// 3. (usage.rs) the status line, then guesses from the log files.
//
// Both answers look like {"five_hour":{"utilization":26.0,"resets_at":"…Z"},"seven_day":{…}}.
// These endpoints are UNOFFICIAL; if they change, we fall back to the next source.
//
// Safety: logins are only READ from this PC and only sent to the service they belong to
// (claude.ai / anthropic.com). Secrets go to curl through stdin (`-K -`), never on the
// command line. Asked at most every 2 minutes (10 after an error).

use crate::usage::{reset_time, set_live, ClaudeLive};
use serde_json::Value;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

const EVERY: i64 = 120;
const AFTER_ERROR: i64 = 600;

/// What happened the last time we asked. Shown in the usage tab footer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Login {
    Unknown, // not tried yet
    Ok,      // real numbers from terminal Claude Code's login
    Desktop, // real numbers from the Claude desktop app's login
    Locked,  // desktop app found but its login file is busy, and no terminal login
    NoFile,  // no credentials file (terminal Claude Code never logged in here)
    Expired, // token too old: open Claude Code once to renew it
    Failed,  // offline, server said no, or the answer changed shape
}

impl Login {
    pub fn as_str(self) -> &'static str {
        match self {
            Login::Unknown => "",
            Login::Ok => "ok",
            Login::Desktop => "desktop",
            Login::Locked => "locked",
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

/// The user said yes to using the saved Claude / Codex sign-ins (Settings `limits_ok`:
/// first-start question, a Connect button, or Settings → Agents). While false nothing here
/// or in codex_login.rs reads a sign-in or goes online.
static ALLOWED: AtomicBool = AtomicBool::new(false);

pub fn allowed() -> bool {
    ALLOWED.load(Ordering::Relaxed)
}

/// Switch it on or off. On = ask right away; off = forget the live numbers we had.
pub fn allow(on: bool) {
    if ALLOWED.swap(on, Ordering::Relaxed) == on {
        return;
    }
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = State { next_try: 0, last: Login::Unknown };
    crate::codex_login::reset();
    if !on {
        crate::usage::clear_live();
    }
}

/// The latest status, without asking anyone (instant).
pub fn last() -> Login {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).last
}

/// Let the next `refresh` run right away (used after "Connect Claude").
pub fn force_soon() {
    STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try = 0;
}

/// True if `refresh` would really ask Anthropic now (not throttled).
pub fn due(now: i64) -> bool {
    allowed() && now >= STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try
}

/// Called on a background thread. Asks Anthropic if it's time to, then returns the
/// latest status. Real numbers go through `set_live`, same as the status line.
pub fn refresh(claude_dir: &Path, now: i64) -> Login {
    if !allowed() {
        return Login::NoFile; // not connected (yet)
    }
    {
        let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
        if now < s.next_try {
            return s.last;
        }
        // Claim this try, so a second tab-open while curl runs doesn't start another one.
        s.next_try = now + 30;
    }
    let (result, wait) = match ask(claude_dir, now) {
        Ok((live, from)) => {
            set_live(live);
            (from, EVERY)
        }
        Err(Login::Failed) => (Login::Failed, AFTER_ERROR),
        // Expired = our token renewal didn't take. Each renewal attempt spends the
        // single-use refresh token, so DON'T retry every 2 min (risks logging the
        // terminal CLI out, and the renewal endpoint 429s). Wait the long time.
        Err(Login::Expired) => (Login::Expired, AFTER_ERROR),
        // Locked = the desktop app has its cookie file open; cheap to try again soon.
        Err(other) => (other, EVERY),
    };
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    s.next_try = now + wait;
    s.last = result;
    result
}

/// Runs once when Pipnotch starts (its own thread), so the real % is already there when
/// you first open the usage tab. Right after Windows sign-in the network is often not up
/// yet, so a failed try is retried every 30 s for about 5 minutes (instead of waiting the
/// normal 10 minutes). No file / expired login: nothing to retry, stop.
pub fn at_startup(app: &tauri::AppHandle) {
    std::thread::sleep(std::time::Duration::from_secs(5));
    for _ in 0..10 {
        if !allowed() {
            return; // nobody said yes (or it was switched off meanwhile)
        }
        // Clear the wait so this try really asks (the tab may have tried and failed already).
        STATE.lock().unwrap_or_else(|e| e.into_inner()).next_try = 0;
        let now = crate::usage::now();
        let result = refresh(&crate::usage::claude_dir(&crate::usage::home_dir()), now);
        crate::codex_login::refresh(&crate::usage::home_dir(), now);
        let _ = tauri::Emitter::emit(app, "claude-limits", ());
        if result != Login::Failed {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(30));
    }
}

fn ask(claude_dir: &Path, now: i64) -> Result<(ClaudeLive, Login), Login> {
    // 1. Claude desktop app.
    let desk = crate::claude_desktop::session_key();
    if let Ok(key) = &desk {
        match web_usage(key) {
            Ok(live) => return Ok((live, Login::Desktop)),
            Err(true) => crate::claude_desktop::forget(), // logged out: re-read the file next time
            Err(false) => {}
        }
    }
    // 2. Terminal Claude Code.
    match oauth(claude_dir, now) {
        Ok(live) => Ok((live, Login::Ok)),
        Err(Login::NoFile) if desk == Err(crate::claude_desktop::Miss::Locked) => Err(Login::Locked),
        Err(Login::NoFile) if desk.is_ok() => Err(Login::Failed),
        Err(e) => Err(e),
    }
}

/// claude.ai with the desktop app's session key. Err(true) = the key is no longer valid.
fn web_usage(key: &str) -> Result<ClaudeLive, bool> {
    if !safe(key) {
        return Err(false);
    }
    let get = |path: &str| {
        curl(&format!(
            "url = \"https://claude.ai/api/{path}\"\n\
             header = \"Cookie: sessionKey={key}\"\n\
             header = \"Accept: application/json\"\n\
             header = \"User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36\"\n"
        ))
    };
    let (code, body) = get("organizations").ok_or(false)?;
    crate::claude_desktop::note(&format!("claude.ai organizations: HTTP {code}{}",
        if body.contains("challenge") || body.contains("cf-") { " (Cloudflare page?)" } else { "" }));
    if code == 401 || code == 403 {
        return Err(true);
    }
    let orgs: Value = serde_json::from_str(&body).map_err(|_| false)?;
    let org = pick_org(&orgs).ok_or(false)?;
    if !safe(&org) {
        return Err(false);
    }
    let (mut code, mut body) = get(&format!("organizations/{org}/usage?cedar_ember=1")).ok_or(false)?;
    if code == 400 || code == 403 {
        (code, body) = get(&format!("organizations/{org}/usage")).ok_or(false)?;
    }
    crate::claude_desktop::note(&format!("claude.ai usage: HTTP {code}"));
    if code != 200 {
        return Err(code == 401);
    }
    let v: Value = serde_json::from_str(&body).map_err(|_| false)?;
    parse_usage(&v).ok_or(false)
}

/// The organization that has the chat plan (people can also have API-only orgs).
pub fn pick_org(orgs: &Value) -> Option<String> {
    let list = orgs.as_array()?;
    let caps = |o: &Value| -> Vec<String> {
        o["capabilities"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default()
    };
    let chat = list.iter().find(|o| caps(o).iter().any(|c| c == "chat"));
    chat.or_else(|| list.first())?["uuid"].as_str().map(String::from)
}

fn oauth(claude_dir: &Path, now: i64) -> Result<ClaudeLive, Login> {
    let path = claude_dir.join(".credentials.json");
    let text = std::fs::read_to_string(&path).map_err(|_| Login::NoFile)?;
    crate::claude_desktop::note("terminal Claude Code login file found");
    let mut token = match token_from(&text, now) {
        Ok(t) => t,
        Err(Login::Expired) => renew(&path, now).ok_or(Login::Expired)?,
        Err(e) => return Err(e),
    };
    let mut renewed = false;
    loop {
        let (code, body) = fetch_oauth_usage(&token).ok_or(Login::Failed)?;
        crate::claude_desktop::note(&format!("api.anthropic.com oauth usage: HTTP {code}"));
        if code == 200 {
            let v: Value = serde_json::from_str(&body).map_err(|_| Login::Failed)?;
            return parse_usage(&v).ok_or(Login::Failed);
        }
        // Token refused although the file said it's still fresh: renew once.
        if code == 401 && !renewed {
            renewed = true;
            token = renew(&path, now).ok_or(Login::Expired)?;
            continue;
        }
        return Err(if code == 401 { Login::Expired } else { Login::Failed });
    }
}

fn fetch_oauth_usage(token: &str) -> Option<(u16, String)> {
    let get = |q: &str| {
        curl(&format!(
            "url = \"https://api.anthropic.com/api/oauth/usage{q}\"\n\
             header = \"Authorization: Bearer {token}\"\n\
             header = \"anthropic-beta: oauth-2025-04-20\"\n\
             header = \"Accept: application/json\"\n\
             header = \"User-Agent: claude-cli/2.1.0 (external, cli)\"\n"
        ))
    };
    let r = get("?cedar_ember=1")?;
    if r.0 == 400 || r.0 == 403 {
        return get("");
    }
    Some(r)
}

/// Renews an expired Claude Code login and saves the new tokens into the same file
/// (keeping everything else in it), like Claude Code itself does. Returns the new token.
fn renew(path: &Path, now: i64) -> Option<String> {
    // Read again right before: Claude Code may have renewed it a moment ago.
    let text = std::fs::read_to_string(path).ok()?;
    if let Ok(t) = token_from(&text, now) {
        return Some(t);
    }
    let mut v: Value = serde_json::from_str(&text).ok()?;
    let refresh = v["claudeAiOauth"]["refreshToken"].as_str()?.to_string();
    if !safe(&refresh) {
        return None;
    }
    let (code, body) = curl(&format!(
        "url = \"https://platform.claude.com/v1/oauth/token\"\n\
         data = \"grant_type=refresh_token&refresh_token={refresh}&client_id={CLIENT_ID}\"\n\
         header = \"Accept: application/json\"\n"
    ))?;
    crate::claude_desktop::note(&format!("Claude Code login renewal: HTTP {code}"));
    if code != 200 {
        return None;
    }
    let (access, new_refresh, expires_at) = parse_renewal(&serde_json::from_str(&body).ok()?, now)?;
    let o = &mut v["claudeAiOauth"];
    o["accessToken"] = Value::from(access.clone());
    if let Some(r) = new_refresh {
        o["refreshToken"] = Value::from(r);
    }
    o["expiresAt"] = Value::from(expires_at);
    // Write a temp file next to it, then swap, so the file is never half-written.
    let tmp = path.with_extension("json.notchy-tmp");
    std::fs::write(&tmp, serde_json::to_string(&v).ok()?).ok()?;
    std::fs::rename(&tmp, path).ok()?;
    Some(access)
}

/// Claude Code's public OAuth client id (same for every install).
const CLIENT_ID: &str = "9d1c250a-e61b-44d9-88ed-5944d1962f5e";

/// {access_token, refresh_token?, expires_in} → (token, new refresh token, expiresAt in ms).
pub fn parse_renewal(v: &Value, now: i64) -> Option<(String, Option<String>, i64)> {
    let access = v["access_token"].as_str().filter(|t| safe(t))?.to_string();
    let refresh = v["refresh_token"].as_str().filter(|t| safe(t)).map(String::from);
    let secs = v["expires_in"].as_i64().unwrap_or(3600);
    Some((access, refresh, (now + secs) * 1000))
}

/// A value we put inside a quoted curl config line must not be able to break out of it.
pub fn safe(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c))
}

/// Picks the access token out of the credentials file; Expired if it's past expiresAt
/// (milliseconds), with a minute to spare.
fn token_from(text: &str, now: i64) -> Result<String, Login> {
    let v: Value = serde_json::from_str(text).map_err(|_| Login::NoFile)?;
    let o = &v["claudeAiOauth"];
    let token = o["accessToken"].as_str().filter(|t| !t.is_empty()).ok_or(Login::NoFile)?;
    // A token with odd characters can't be put in a curl config line safely.
    if !safe(token) {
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

/// curl ships with Windows 10/11 as curl.exe.
pub const CURL: &str = if cfg!(windows) { "curl.exe" } else { "curl" };

/// Runs curl with a config given through stdin (so secrets never show on the command line).
/// Returns (HTTP status, body). Also used by codex_login.rs.
pub fn curl(config: &str) -> Option<(u16, String)> {
    let mut child = crate::system::quiet_command(CURL)
        .args(["-s", "-m", "10", "-K", "-", "-w", "\n%{http_code}"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(config.as_bytes()).ok()?; // stdin closes here
    let out = child.wait_with_output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let (body, code) = text.rsplit_once('\n')?;
    Some((code.trim().parse().ok()?, body.to_string()))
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

    #[test]
    fn login_picks_chat_org_and_renewal() {
        let orgs: Value = serde_json::from_str(
            r#"[{"uuid":"api-1","capabilities":["api"]},{"uuid":"chat-2","capabilities":["chat","claude_pro"]}]"#,
        )
        .unwrap();
        assert_eq!(pick_org(&orgs).as_deref(), Some("chat-2"));
        let r: Value = serde_json::json!({"access_token":"sk-ant-oat01-new","refresh_token":"sk-ant-ort01-r","expires_in":28800});
        assert_eq!(parse_renewal(&r, 1000), Some(("sk-ant-oat01-new".into(), Some("sk-ant-ort01-r".into()), 29_800_000)));
        assert!(parse_renewal(&serde_json::json!({"access_token":"bad\"x"}), 0).is_none());
        assert!(!safe("a b") && !safe("a\"b") && safe("sk-ant-oat01-AZ_az09"));
    }
}
