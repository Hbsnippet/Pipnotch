// Live Claude limits via Claude Code's "status line".
//
// Claude Code doesn't save your plan's "% used" anywhere on disk, but it DOES hand it to
// the status line program (the little info bar under the prompt) on every reply:
//   { "model": {...}, "rate_limits": { "five_hour": { "used_percentage": 23.5,
//     "resets_at": 1765000000 }, "seven_day": {...} }, ... }
// (resets_at = unix seconds; rate_limits only exists for Pro/Max subscribers, after the
// first reply of a session.)
//
// So Notchy registers ITSELF as the status line: `notchy.exe --notchy-statusline`.
// In that mode main.rs calls `run()` before any window/Tauri code starts: we read the JSON
// from stdin, save the limits to <claude dir>/notchy-limits.json, print one short line for
// Claude's status bar, and exit. Notchy doesn't even need to be running for this to work.
// The Usage tab (usage.rs) reads that file and shows the REAL % instead of its guess.

use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;

/// The command-line flag. claude_hooks.rs uses it to recognise our status line entry.
pub const FLAG: &str = "--notchy-statusline";

/// Where the limits are saved. Same folder as Claude's settings.json.
pub fn limits_file() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::usage::home_dir().join(".claude"))
        .join("notchy-limits.json")
}

/// Status-line mode: stdin JSON in, one line of text out.
pub fn run() {
    let mut input = String::new();
    let _ = std::io::stdin().take(1_000_000).read_to_string(&mut input);
    let v: Value = serde_json::from_str(&input).unwrap_or(Value::Null);
    let rl = &v["rate_limits"];
    if rl["five_hour"].is_object() || rl["seven_day"].is_object() {
        let saved = json!({
            "at": crate::usage::now(),
            "five_hour": rl["five_hour"],
            "seven_day": rl["seven_day"],
        });
        // Several Claude sessions can run this at once: write to our own temp file, then
        // rename (atomic), so the Usage tab never reads half a file.
        let file = limits_file();
        let tmp = file.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::write(&tmp, saved.to_string()).is_ok() && std::fs::rename(&tmp, &file).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    println!("{}", line(&v));
}

/// The text shown in Claude's status bar, e.g. "Opus · 5h 23% · week 41%".
fn line(v: &Value) -> String {
    let mut parts = vec![v["model"]["display_name"].as_str().unwrap_or("Claude").to_string()];
    for (key, label) in [("five_hour", "5h"), ("seven_day", "week")] {
        if let Some(p) = v["rate_limits"][key]["used_percentage"].as_f64() {
            parts.push(format!("{label} {}%", p.round()));
        }
    }
    // No limits (API key users, or first reply not done yet): show context use instead.
    if parts.len() == 1 {
        if let Some(p) = v["context_window"]["used_percentage"].as_f64() {
            parts.push(format!("context {}%", p.round()));
        }
    }
    parts.join(" · ")
}

/// The command Claude Code should run. It runs in Git Bash (or PowerShell without Git):
/// forward slashes work in both. A path with spaces needs quotes, which only Git Bash
/// understands here, so quotes are added only when needed.
pub fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let p = exe.to_string_lossy().replace('\\', "/");
    Some(if p.contains(' ') { format!("\"{p}\" {FLAG}") } else { format!("{p} {FLAG}") })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statusline_text() {
        let v: Value = serde_json::from_str(
            r#"{"model":{"display_name":"Opus"},"rate_limits":{"five_hour":{"used_percentage":23.4,"resets_at":1},"seven_day":{"used_percentage":41.6}}}"#,
        ).unwrap();
        assert_eq!(line(&v), "Opus · 5h 23% · week 42%");
        let v: Value = serde_json::from_str(r#"{"context_window":{"used_percentage":8}}"#).unwrap();
        assert_eq!(line(&v), "Claude · context 8%");
    }
}
