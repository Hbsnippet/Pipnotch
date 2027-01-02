// AI usage tab: how much of your coding-assistant limits you've used.
//
// Everything here is OFFLINE: we only read the log files that each tool
// already writes on your PC. No logins, no internet, nothing is sent anywhere.
//
//   Claude Code: %USERPROFILE%\.claude\projects\**\*.jsonl
//                Every reply line has "usage" (token counts). Claude Code doesn't
//                write your plan's "% used" to disk, so the bars are guesses
//                from your own history (guess_meters).
//   Codex CLI:   %USERPROFILE%\.codex\sessions\YYYY\MM\DD\rollout-*.jsonl
//                "token_count" lines carry the REAL rate-limit % and reset time.
//   OpenCode:    %USERPROFILE%\.local\share\opencode\storage\message\<session>\*.json
//                One file per message with tokens + cost. No plan limits on disk,
//                so the same guessed bars as Claude.
//
// Every tool gets the same two bars: "5h" and "week".
//
// The page calls `usage_read` when the Usage tab opens and once a minute while
// it stays open. Only files changed in the last 35 days are read (HISTORY).

use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HOUR: i64 = 3600;
const BLOCK: i64 = 5 * HOUR; // Claude/Codex short window = 5 hours
const WEEK: i64 = 7 * 24 * HOUR;
const DAY: i64 = 24 * HOUR;
// The week estimate needs older history (busiest earlier week), so logs are
// read 35 days back. Claude Code keeps ~30 days of logs by default.
const HISTORY: i64 = 35 * DAY;

/// One bar in the tab.
#[derive(Serialize, Default, Debug, Clone)]
pub struct Meter {
    pub label: String,          // "5h" or "week"
    pub pct: f64,               // 0..100 (how full the bar is)
    pub real: bool,             // true = the tool's own limit %, false = our estimate
    pub resets_in: Option<i64>, // seconds until this window resets
    // What the bar means when it isn't a % of a limit (Claude only):
    //   ""         normal: pct = % used (real or our estimate)
    //   "time"     not enough history to guess: pct = how much of the 5h window has passed
    //   "learning" week bar before 2 weeks of history: empty bar, "learning"
    pub kind: String,
    pub tokens: u64, // tokens used in this window (shown next to the bar)
}

/// One row (one tool) in the tab.
#[derive(Serialize, Default, Debug, Clone)]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub found: bool,               // its log folder exists on this PC
    pub block_resets_in: Option<i64>, // seconds until the current 5h block ends (Claude)
    pub meters: Vec<Meter>,        // 0, 1 or 2 bars
    pub block_tokens: u64,         // tokens in the last 5 hours / current block
    pub week_tokens: u64,          // tokens in the last 7 days
    pub week_cost: Option<f64>,    // USD, only when the tool logs it (OpenCode)
    pub last_active: Option<i64>,  // unix seconds of the newest message
}

#[derive(Serialize, Debug)]
pub struct Usage {
    pub now: i64,
    pub tools: Vec<Tool>,
    /// Claude login check (claude_login.rs): "ok", "desktop", "locked", "none", "expired", "failed" or "".
    pub login: &'static str,
    /// Codex login check (codex_login.rs): "live", "none", "expired", "failed" or "".
    pub codex_login: &'static str,
}

#[tauri::command]
pub async fn usage_read(app: tauri::AppHandle) -> Usage {
    // The online Claude/Codex checks can take up to 10 s, so they must NOT hold up the
    // tab. Show the log numbers now; when a check is done, "claude-limits" makes the tab
    // read again.
    if crate::claude_login::due(now()) || crate::codex_login::due(now()) {
        let app = app.clone();
        std::thread::spawn(move || {
            crate::claude_login::refresh(&claude_dir(&home_dir()), now());
            crate::codex_login::refresh(&home_dir(), now());
            let _ = tauri::Emitter::emit(&app, "claude-limits", ());
        });
    }
    // File reading can take a moment: keep it off the UI thread.
    tauri::async_runtime::spawn_blocking(move || {
        // Not allowed to use the saved sign-ins (yet): "none" = the tab offers Connect.
        let (login, codex_login) = if crate::claude_login::allowed() {
            (crate::claude_login::last().as_str(), crate::codex_login::status())
        } else {
            ("none", "none")
        };
        let mut u = Usage { login, codex_login, ..read_all(&home_dir(), now()) };
        // Old Codex files but no Codex: no row, no "Connect", no download offer.
        let has_cli = || crate::cli_login::find("codex").is_some() || crate::codex_setup::downloaded(&app).is_some();
        let now = u.now;
        for t in u.tools.iter_mut().filter(|t| t.id == "codex") {
            t.found = t.found && !codex_left_over(codex_login, t.last_active, now, has_cli);
        }
        u
    })
    .await
    .unwrap_or(Usage { now: now(), tools: vec![], login: "", codex_login: "" })
}

pub fn read_all(home: &Path, now: i64) -> Usage {
    let live = *CLAUDE_LIVE.lock().unwrap_or_else(|e| e.into_inner());
    read_with(home, now, live)
}

fn read_with(home: &Path, now: i64, live: ClaudeLive) -> Usage {
    let mut c = claude(home, now);
    apply_live(&mut c, live, now);
    Usage { now, tools: vec![c, codex(home, now), opencode(home, now)], login: "", codex_login: "" }
}

/// ~/.claude, or wherever CLAUDE_CONFIG_DIR moves it.
pub fn claude_dir(home: &Path) -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| home.join(".claude"))
}

// ---------- Claude Code ----------

fn claude(home: &Path, now: i64) -> Tool {
    let mut t = Tool { id: "claude".into(), name: "Claude Code".into(), ..Default::default() };
    let root = claude_dir(home).join("projects");
    if !root.is_dir() {
        return t;
    }
    t.found = true;

    // (time, tokens) for every reply. Claude Code can write the same reply
    // several times while streaming, so skip repeats (message id + request id).
    let mut seen = HashSet::new();
    let mut items: Vec<(i64, u64)> = Vec::new();
    for file in recent_files(&root, "jsonl", now, HISTORY) {
        for_each_line(&file, "\"usage\"", |v| {
            let msg = &v["message"];
            let u = &msg["usage"];
            if !u.is_object() {
                return;
            }
            let key = format!("{}:{}", msg["id"].as_str().unwrap_or(""), v["requestId"].as_str().unwrap_or(""));
            if key != ":" && !seen.insert(key) {
                return;
            }
            let Some(ts) = v["timestamp"].as_str().and_then(parse_time) else { return };
            let n = ["input_tokens", "output_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"]
                .iter()
                .map(|k| u[*k].as_u64().unwrap_or(0))
                .sum();
            items.push((ts, n));
        });
    }
    guess_meters(&mut t, items, now);
    t
}

// ---------- Shared: 5h + week bars from your own history ----------
// Used by every tool, so all rows look the same. Claude and OpenCode never
// write their real limits to disk; Codex does, and its real numbers replace
// these guesses (see codex()). `items` = (unix time, tokens) per reply.
fn guess_meters(t: &mut Tool, mut items: Vec<(i64, u64)>, now: i64) {
    items.sort_unstable();

    // 5-hour blocks, the same way Claude's limits count them: a block starts at
    // the first message (rounded down to the hour) and lasts 5 hours. A message
    // after that starts a new block.
    let mut blocks: Vec<(i64, i64, u64)> = Vec::new(); // (start, last message, tokens)
    for &(ts, n) in &items {
        match blocks.last_mut() {
            Some(b) if ts - b.0 < BLOCK => {
                b.1 = ts;
                b.2 += n;
            }
            _ => blocks.push((ts - ts.rem_euclid(HOUR), ts, n)),
        }
        if now - ts < WEEK {
            t.week_tokens += n;
        }
    }
    t.last_active = items.last().map(|x| x.0);

    // Real limits aren't on disk (except Codex), so both bars are guesses
    // made from your own history ("~" in the tab):
    //   5h:   this block vs your busiest FINISHED block (needs MIN_PAST of them).
    //         Before that the bar shows how much of the 5h window has passed.
    //   week: last 7 days vs your busiest earlier 7 days (needs 2 weeks of logs).
    //         Before that the bar says "learning".
    const MIN_PAST: usize = 3;
    let current = blocks.last().filter(|b| now - b.0 < BLOCK).copied();
    let past = &blocks[..blocks.len() - current.is_some() as usize];
    let mut five = Meter { label: "5h".into(), ..Default::default() };
    if let Some(b) = current {
        t.block_tokens = b.2;
        t.block_resets_in = Some(b.0 + BLOCK - now);
        five.resets_in = t.block_resets_in;
        five.tokens = b.2;
    }
    let busiest = past.iter().map(|b| b.2).max().unwrap_or(0);
    if past.len() >= MIN_PAST && busiest > 0 {
        // a new record block can go past the old busiest: cap at 100
        five.pct = (five.tokens as f64 * 100.0 / busiest as f64).min(100.0);
    } else {
        five.kind = "time".into();
        five.pct = current.map_or(0.0, |b| (now - b.0) as f64 * 100.0 / BLOCK as f64);
    }
    t.meters.push(five);

    let mut week = Meter { label: "week".into(), tokens: t.week_tokens, ..Default::default() };
    let first = items.first().map(|x| x.0);
    match first.filter(|f| now - f >= 2 * WEEK) {
        Some(f) => {
            // tokens per day (day 0 = today), then the busiest 7-day run that
            // ended before the current 7 days began
            let days = ((now - f) / DAY + 1) as usize;
            let mut per_day = vec![0u64; days];
            for &(ts, n) in &items {
                let d = ((now - ts).max(0) / DAY) as usize;
                if d < days {
                    per_day[d] += n;
                }
            }
            let best = (7..=days.saturating_sub(7))
                .map(|start| per_day[start..start + 7].iter().sum::<u64>())
                .max()
                .unwrap_or(0);
            if best > 0 {
                week.pct = (t.week_tokens as f64 * 100.0 / best as f64).min(100.0);
            } else {
                week.kind = "learning".into();
            }
        }
        None => week.kind = "learning".into(),
    }
    t.meters.push(week);
}

// ---------- Codex CLI ----------

fn codex(home: &Path, now: i64) -> Tool {
    let mut t = Tool { id: "codex".into(), name: "Codex".into(), ..Default::default() };
    let codex_dir = crate::codex_login::codex_home(home);
    let root = codex_dir.join("sessions");
    // Logged-in Codex (auth.json) counts as installed even before its first session.
    if !root.is_dir() && !codex_dir.join("auth.json").is_file() {
        return t;
    }
    t.found = true;

    // Newest rate-limit snapshot over all sessions: (time, rate_limits).
    let mut newest: Option<(i64, Value)> = None;
    let mut items: Vec<(i64, u64)> = Vec::new(); // (time, tokens) per turn
    for file in recent_files(&root, "jsonl", now, HISTORY) {
        for_each_line(&file, "token_count", |v| {
            let p = &v["payload"];
            if p["type"] != "token_count" {
                return;
            }
            let Some(ts) = v["timestamp"].as_str().and_then(parse_time) else { return };
            if let Some(n) = p["info"]["last_token_usage"]["total_tokens"].as_u64() {
                items.push((ts, n));
            }
            if p["rate_limits"].is_object() && newest.as_ref().is_none_or(|(t0, _)| ts >= *t0) {
                newest = Some((ts, p["rate_limits"].clone()));
            }
        });
    }
    // Same 5h + week bars as the other tools first...
    guess_meters(&mut t, items, now);

    if let Some((ts, rl)) = newest {
        for key in ["primary", "secondary"] {
            let w = &rl[key];
            let Some(pct) = w["used_percent"].as_f64() else { continue };
            let mins = w["window_minutes"].as_i64().unwrap_or(0);
            // Older versions write "resets_in_seconds" (from that line's time),
            // newer ones "resets_at" (unix seconds).
            let reset_at = w["resets_at"].as_i64().or_else(|| w["resets_in_seconds"].as_i64().map(|s| ts + s));
            let label = if mins >= 24 * 60 { "week".into() } else { format!("{}h", (mins / 60).max(1)) };
            put_real(&mut t, label, pct, reset_at, now);
        }
    }
    // Live numbers from OpenAI (codex_login.rs) are the freshest: they win.
    for (label, pct, reset_at) in crate::codex_login::last().0 {
        put_real(&mut t, label, pct, reset_at, now);
    }
    t
}

/// `~/.codex` stays behind when Codex is removed (or was only tried once). It counts as left
/// over when nothing says Codex is still in use here: its sign-in doesn't work, no use in the
/// last 2 days, and no Codex program on this PC (`has_cli`, asked last: it's the slow one).
fn codex_left_over(login: &str, last_active: Option<i64>, now: i64, has_cli: impl FnOnce() -> bool) -> bool {
    login != "live" && last_active.is_none_or(|at| now - at > 2 * DAY) && !has_cli()
}

/// A tool's own real limit % replaces our guess for that window (same label),
/// keeping the token count we worked out. `reset_at` = unix seconds.
fn put_real(t: &mut Tool, label: String, pct: f64, reset_at: Option<i64>, now: i64) {
    let mut m = Meter { label, pct, real: true, resets_in: reset_at.map(|r| r - now), ..Default::default() };
    // The window already reset since the number was written: it's empty now.
    if m.resets_in.is_some_and(|s| s <= 0) {
        m.pct = 0.0;
        m.resets_in = None;
    }
    match t.meters.iter_mut().find(|g| g.label == m.label) {
        Some(g) => {
            m.tokens = g.tokens;
            *g = m;
        }
        None => t.meters.push(m),
    }
}

// ---------- Claude Code: REAL limits from its status line ----------
// Claude Code never writes its plan % to disk, but it hands it to the status line
// command (`rate_limits` in the JSON on stdin, Pro/Max plans only). Pipnotch sets
// that command up (claude_hooks.rs) to POST the JSON to /statusline, and
// approvals.rs passes it here. Memory only: after a Pipnotch restart the bars are
// guesses again until Claude Code redraws its status line (after its next reply).

/// Newest real numbers: (5h window, week window), each (used %, resets at unix secs
/// if Claude said when).
#[derive(Default, Clone, Copy, Debug)]
pub struct ClaudeLive {
    pub five: Option<(f64, Option<i64>)>,
    pub week: Option<(f64, Option<i64>)>,
}

/// resets_at should be whole unix seconds, but accept a decimal number, milliseconds,
/// or a date text too.
pub fn reset_time(v: &Value) -> Option<i64> {
    let n = match v {
        Value::Number(n) => n.as_f64()? as i64,
        Value::String(s) => return s.parse::<f64>().ok().map(|f| f as i64).or_else(|| parse_time(s)),
        _ => return None,
    };
    Some(if n > 100_000_000_000 { n / 1000 } else { n }) // milliseconds → seconds
}

static CLAUDE_LIVE: std::sync::Mutex<ClaudeLive> =
    std::sync::Mutex::new(ClaudeLive { five: None, week: None });

/// Reads `rate_limits` from the status line JSON. Returns None if it has none
/// (API-key users, or before the first reply of a session).
pub fn parse_live(v: &Value) -> Option<ClaudeLive> {
    let rl = &v["rate_limits"];
    let win = |k: &str| Some((rl[k]["used_percentage"].as_f64()?, reset_time(&rl[k]["resets_at"])));
    let live = ClaudeLive { five: win("five_hour"), week: win("seven_day") };
    (live.five.is_some() || live.week.is_some()).then_some(live)
}

/// Called for every status line update. Keeps a window we already know if this
/// update leaves it out (Claude Code drops a window once it has reset).
pub fn set_live(new: ClaudeLive) {
    let mut cur = CLAUDE_LIVE.lock().unwrap_or_else(|e| e.into_inner());
    cur.five = new.five.or(cur.five);
    cur.week = new.week.or(cur.week);
}

/// The live numbers are no longer allowed (Settings → Agents → Live plan limits off).
pub fn clear_live() {
    *CLAUDE_LIVE.lock().unwrap_or_else(|e| e.into_inner()) = ClaudeLive { five: None, week: None };
}

fn apply_live(t: &mut Tool, live: ClaudeLive, now: i64) {
    if !t.found && live.five.is_none() && live.week.is_none() {
        return;
    }
    t.found = true; // status line updates prove Claude Code is here
    // A window that has reset since is stale: keep our guess for it instead.
    let live = ClaudeLive {
        five: live.five.filter(|w| w.1.is_none_or(|at| at > now)),
        week: live.week.filter(|w| w.1.is_none_or(|at| at > now)),
    };
    if let Some((pct, at)) = live.five {
        put_real(t, "5h".into(), pct, at, now);
        // The real 5h window also tells when the block resets.
        if let Some(at) = at {
            t.block_resets_in = Some(at - now);
        }
    }
    if let Some((pct, at)) = live.week {
        put_real(t, "week".into(), pct, at, now);
    }
}

// ---------- OpenCode ----------

fn opencode(home: &Path, now: i64) -> Tool {
    let mut t = Tool { id: "opencode".into(), name: "OpenCode".into(), ..Default::default() };
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local").join("share"));
    let root = data.join("opencode").join("storage").join("message");
    if !root.is_dir() {
        return t;
    }
    t.found = true;
    let mut cost = 0.0;
    let mut items: Vec<(i64, u64)> = Vec::new();
    for file in recent_files(&root, "json", now, HISTORY) {
        let Ok(text) = fs::read_to_string(&file) else { continue };
        let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
        if v["role"] != "assistant" {
            continue;
        }
        let Some(ms) = v["time"]["created"].as_i64() else { continue };
        let ts = ms / 1000;
        let k = &v["tokens"];
        let n: u64 = [&k["input"], &k["output"], &k["reasoning"], &k["cache"]["read"], &k["cache"]["write"]]
            .iter()
            .map(|x| x.as_u64().unwrap_or(0))
            .sum();
        items.push((ts, n));
        if now - ts < WEEK {
            cost += v["cost"].as_f64().unwrap_or(0.0);
        }
    }
    guess_meters(&mut t, items, now);
    t.week_cost = Some(cost);
    t
}

// ---------- helpers ----------

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn modified(p: &Path) -> Option<i64> {
    let m = fs::metadata(p).ok()?.modified().ok()?;
    Some(m.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs() as i64)
}

/// All files with this extension under `root` (any depth) changed in the last `look_back` seconds.
fn recent_files(root: &Path, ext: &str, now: i64, look_back: i64) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == ext) && modified(&p).is_some_and(|m| now - m < look_back) {
                out.push(p);
            }
        }
    }
    out
}

/// Calls `f` with every JSON line of the file that contains `needle`
/// (cheap text check first, so we don't parse every line).
fn for_each_line(path: &Path, needle: &str, mut f: impl FnMut(&Value)) {
    let Ok(file) = fs::File::open(path) else { return };
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if line.contains(needle) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                f(&v);
            }
        }
    }
}

/// "2026-12-14T09:07:57.123Z" (or with +hh:mm) -> unix seconds.
pub fn parse_time(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| s.get(a..z)?.parse::<i64>().ok();
    if b.len() < 19 {
        return None;
    }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (h, mi, se) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    // Days since 1970-01-01 (Howard Hinnant's civil-date formula).
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let mut t = days * 86400 + h * 3600 + mi * 60 + se;
    // Time-zone offset at the end, like "+05:30".
    if let Some(pos) = s[19..].find(['+', '-']) {
        let o = &s[19 + pos..];
        if let (Some(oh), Some(om)) = (o.get(1..3).and_then(|x| x.parse::<i64>().ok()), o.get(4..6).and_then(|x| x.parse::<i64>().ok())) {
            let off = oh * 3600 + om * 60;
            t -= if o.starts_with('+') { off } else { -off };
        }
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_parse_time() {
        assert_eq!(parse_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_time("2026-12-14T09:07:57.123Z"), Some(1_797_239_277));
        assert_eq!(parse_time("2026-12-14T14:37:57+05:30"), Some(1_797_239_277));
    }

    /// unix seconds -> "YYYY-MM-DDTHH:MM:SSZ" (test helper, inverse of parse_time).
    fn fmt(t: i64) -> String {
        let (days, secs) = (t.div_euclid(86400), t.rem_euclid(86400));
        let z = days + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
        format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", secs / 3600, secs / 60 % 60, secs % 60)
    }

    #[test]
    fn usage_reads_fake_logs() {
        let home = std::env::temp_dir().join(format!("notchy-usage-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        // Real clock, because the files we write get "now" as their change time.
        let now = super::now();
        let ago = |s: i64| fmt(now - s);
        assert_eq!(parse_time(&ago(0)), Some(now));

        // Claude: an old busy block (2000 tokens, 2 days ago) and the current
        // block (500, with one streaming repeat that must not count twice).
        let cdir = home.join(".claude/projects/C--code-app");
        fs::create_dir_all(&cdir).unwrap();
        let line = |ts: String, id: &str, n: u64| {
            format!(r#"{{"type":"assistant","timestamp":"{ts}","requestId":"r{id}","message":{{"id":"m{id}","usage":{{"input_tokens":{n},"output_tokens":0}}}}}}"#)
        };
        let claude = [
            line(ago(4 * 86400), "a", 100),
            line(ago(3 * 86400), "b", 100),
            line(ago(2 * 86400), "1", 2000),
            line(ago(1200), "2", 300),
            line(ago(1200), "2", 300),
            line(ago(60), "3", 200),
            r#"{"type":"user","message":{"content":"hi"}}"#.to_string(),
        ];
        fs::write(cdir.join("s.jsonl"), claude.join("\n")).unwrap();

        // Codex: one token_count line with real limits.
        let xdir = home.join(".codex/sessions/2026/12/14");
        fs::create_dir_all(&xdir).unwrap();
        fs::write(
            xdir.join("rollout-1.jsonl"),
            format!(r#"{{"timestamp":"{}","type":"event_msg","payload":{{"type":"token_count","info":{{"total_token_usage":{{"total_tokens":900}},"last_token_usage":{{"total_tokens":900}}}},"rate_limits":{{"primary":{{"used_percent":42.0,"window_minutes":300,"resets_in_seconds":3600}},"secondary":{{"used_percent":10.0,"window_minutes":10080,"resets_at":{}}}}}}}}}"#, ago(600), now + 86400),
        )
        .unwrap();

        // OpenCode: one assistant message with cost.
        let odir = home.join(".local/share/opencode/storage/message/ses_1");
        fs::create_dir_all(&odir).unwrap();
        fs::write(
            odir.join("msg_1.json"),
            format!(r#"{{"role":"assistant","time":{{"created":{}}},"cost":0.25,"tokens":{{"input":100,"output":50,"reasoning":0,"cache":{{"read":10,"write":0}}}}}}"#, (now - 600) * 1000),
        )
        .unwrap();

        let u = read_all(&home, now);
        let _ = fs::remove_dir_all(&home);
        let (c, x, o) = (&u.tools[0], &u.tools[1], &u.tools[2]);
        println!("{u:#?}");

        assert!(c.found && x.found && o.found);
        assert_eq!(c.block_tokens, 500);
        assert_eq!(c.week_tokens, 2700);
        assert!((c.meters[0].pct - 25.0).abs() < 0.01); // 500 of the busiest 2000
        assert!(!c.meters[0].real);
        assert_eq!(c.meters[0].kind, ""); // 3 finished blocks: a real guess
        assert_eq!(c.meters[1].kind, "learning"); // only 4 days of logs

        assert_eq!(x.meters.len(), 2);
        assert_eq!((x.meters[0].label.as_str(), x.meters[0].pct), ("5h", 42.0));
        assert_eq!(x.meters[0].resets_in, Some(3000));
        assert_eq!((x.meters[1].label.as_str(), x.meters[1].resets_in), ("week", Some(86400)));
        assert_eq!((x.block_tokens, x.week_tokens), (900, 900));

        assert_eq!((o.block_tokens, o.week_tokens, o.week_cost), (160, 160, Some(0.25)));
        // every tool gets the same two bars: 5h + week
        assert_eq!(o.meters.iter().map(|m| m.label.as_str()).collect::<Vec<_>>(), ["5h", "week"]);
        assert_eq!(x.meters.iter().map(|m| m.label.as_str()).collect::<Vec<_>>(), ["5h", "week"]);
        assert!(x.meters[0].real && o.meters[0].kind == "time");
    }
    // Owner's bug (Store version, 0.1.15): an old ~/.codex made the tab ask for a 200 MB download.
    #[test]
    fn usage_codex_left_over() {
        let (now, old, recent) = (100 * DAY, Some(97 * DAY), Some(99 * DAY));
        assert!(codex_left_over("none", old, now, || false));
        assert!(codex_left_over("expired", None, now, || false));
        assert!(codex_left_over("", None, now, || false)); // no row popping up during the first check
        // Any one of these means Codex is really here:
        assert!(!codex_left_over("live", None, now, || unreachable!()));
        assert!(!codex_left_over("none", recent, now, || unreachable!()));
        assert!(!codex_left_over("none", old, now, || true));
    }
    // Only one session ever: no bar (it used to say "~100%"), just tokens.
    #[test]
    fn usage_first_session_has_no_fake_100() {
        let home = std::env::temp_dir().join(format!("notchy-usage1-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let dir = home.join(".claude/projects/p");
        fs::create_dir_all(&dir).unwrap();
        let now = now();
        let ts = fmt(now - 600);
        fs::write(dir.join("s.jsonl"), format!(
            r#"{{"timestamp":"{ts}","requestId":"r","message":{{"id":"m","usage":{{"input_tokens":69000}}}}}}"#)).unwrap();
        let c = &read_all(&home, now).tools[0];
        let _ = fs::remove_dir_all(&home);
        assert!(c.found);
        // 5h bar shows time passed in the window (about 10-70 of 300 min), week bar is "learning"
        assert_eq!((c.meters[0].kind.as_str(), c.meters[1].kind.as_str()), ("time", "learning"));
        assert!(c.meters[0].pct > 0.0 && c.meters[0].pct < 25.0); // window starts on the hour
        assert_eq!(c.block_tokens, 69000);
        assert!(c.block_resets_in.is_some());
    }
    // 3 weeks of logs: busiest earlier week = 7000 (1000/day), this week 3500 -> 50%
    #[test]
    fn usage_claude_week_guess() {
        let home = std::env::temp_dir().join(format!("notchy-usage2-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let dir = home.join(".claude/projects/p");
        fs::create_dir_all(&dir).unwrap();
        let now = now();
        let mut lines = Vec::new();
        for d in 0..21i64 {
            let n = if d < 7 { 500 } else { 1000 };
            let ts = fmt(now - d * 86400 - 3600);
            lines.push(format!(r#"{{"timestamp":"{ts}","requestId":"r{d}","message":{{"id":"m{d}","usage":{{"input_tokens":{n}}}}}}}"#));
        }
        fs::write(dir.join("s.jsonl"), lines.join("\n")).unwrap();
        let c = &read_all(&home, now).tools[0];
        let _ = fs::remove_dir_all(&home);
        assert_eq!(c.meters[1].kind, "");
        assert!((c.meters[1].pct - 50.0).abs() < 0.01, "{}", c.meters[1].pct);
    }

    #[test]
    fn usage_claude_live_limits() {
        let v: Value = serde_json::from_str(r#"{"model":{"display_name":"Opus"},
            "rate_limits":{"five_hour":{"used_percentage":23.5,"resets_at":2000.7},
                           "seven_day":{"used_percentage":41.2,"resets_at":900}}}"#).unwrap();
        let live = parse_live(&v).unwrap();
        assert!(parse_live(&serde_json::json!({"model":{}})).is_none());
        // No Claude logs at all, but the status line proves it's there.
        let home = std::env::temp_dir().join(format!("notchy-live-{}", std::process::id()));
        let u = read_with(&home, 1000, live);
        let c = &u.tools[0];
        assert!(c.found);
        let five = c.meters.iter().find(|m| m.label == "5h").unwrap();
        assert!(five.real && five.pct == 23.5 && five.resets_in == Some(1000));
        // week reset at 900 < now: stale, so it stays a guess (not a fake "real 0%").
        assert!(c.meters.iter().all(|m| m.label != "week" || !m.real));
        // Other ways Claude might write the reset time.
        assert_eq!(reset_time(&serde_json::json!(2_000_000_000_000i64)), Some(2_000_000_000));
        assert_eq!(reset_time(&serde_json::json!("1500")), Some(1500));
        assert!(reset_time(&serde_json::json!("2026-12-14T18:00:00Z")).is_some());
    }
}
