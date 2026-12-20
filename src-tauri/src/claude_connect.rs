//! "Connect Claude": a one-time sign-in when the automatic ways don't work
//! (the desktop app keeps its cookie file locked, or Claude Code isn't installed).
//!
//! Clicking "Connect Claude" in the AI usage tab opens a small window at claude.ai.
//! You sign in once; we read the `sessionKey` cookie straight from that window (Tauri's
//! own cookie API, no file copying), save it (DPAPI-encrypted, claude_desktop.rs) so it
//! lasts across restarts, close the window, and the real % appears. Only the session
//! cookie is kept, only sent to claude.ai.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Open the sign-in window (or focus it if already open) and watch for the login.
///
/// MUST be `async`: on Windows, building a window inside a sync command deadlocks
/// (Tauri/WebView2) and leaves a frozen white window.
#[tauri::command]
pub async fn claude_connect(app: AppHandle) {
    if let Some(w) = app.get_webview_window("claude-login") {
        crate::guard::bring_to_front(&w);
        return;
    }
    let win = match WebviewWindowBuilder::new(&app, "claude-login", WebviewUrl::External(
        "https://claude.ai/login".parse().unwrap(),
    ))
    .title("Sign in to Claude")
    .inner_size(460.0, 720.0)
    .center()
    .focused(true)
    // Start on top of everything (Windows would leave it behind other apps);
    // bring_to_front drops this again.
    .always_on_top(true)
    // Small hint at the bottom of the login page (see HINT_JS).
    .initialization_script(HINT_JS)
    // "Continue with Google/Apple" opens a pop-up, and Tauri blocks all pop-ups by
    // default. Allow the sign-in sites only; the pop-up stays linked to this window.
    .on_new_window(|url, _features| {
        if sign_in_popup_ok(&url) {
            tauri::webview::NewWindowResponse::Allow
        } else {
            tauri::webview::NewWindowResponse::Deny
        }
    })
    .build()
    {
        Ok(w) => w,
        Err(e) => {
            crate::claude_desktop::note(&format!("connect: can't open window ({e})"));
            return;
        }
    };
    crate::guard::bring_to_front(&win);

    // Watch that window's cookies for the claude.ai sessionKey, once a second, while the
    // window is open (up to an hour: fetching an email code can take a while).
    let app2 = app.clone();
    std::thread::spawn(move || {
        let mut tried = String::new();
        for _ in 0..3600 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            // Gone? (user closed it) stop quietly.
            if app2.get_webview_window("claude-login").is_none() {
                return;
            }
            let Some(key) = grab_key(&win) else { continue };
            // Same cookie as last time, or the old login claude.ai already turned down
            // ("Reconnect" opens with it still in the window): wait for a fresh sign-in.
            if key == tried || crate::claude_desktop::was_rejected(&key) {
                continue;
            }
            tried = key.clone();
            crate::claude_desktop::set_session(key);
            crate::claude_desktop::note("connect: got sessionKey from sign-in window");
            // Check it right away (clear the throttle so this really asks).
            crate::claude_login::force_soon();
            let got = crate::claude_login::refresh(
                &crate::usage::claude_dir(&crate::usage::home_dir()),
                crate::usage::now(),
            );
            let _ = app2.emit("claude-limits", ());
            // claude.ai turned this one down: keep the window open for a real sign-in.
            if got != crate::claude_login::Login::Desktop
                && crate::claude_desktop::was_rejected(&tried)
            {
                crate::claude_desktop::note("connect: that cookie was an old login, waiting");
                continue;
            }
            // Done: close the window, and the notch says "Claude connected".
            let _ = app2.emit("claude-connected", got == crate::claude_login::Login::Desktop);
            let _ = win.close();
            return;
        }
        let _ = win.close();
    });
}

/// A small line at the bottom of claude.ai's login page. Email sign-in sends a link AND a
/// code: clicking the link logs in your normal browser, not this window, so say to type
/// the code here. Only on claude.ai/login, only shown, never reads or sends anything.
const HINT_JS: &str = r#"
(function () {
  if (location.hostname !== "claude.ai") return;
  function put() {
    var on = location.pathname.indexOf("/login") === 0;
    var el = document.getElementById("notchy-hint");
    if (!on) { if (el) el.remove(); return; }
    if (el || !document.body) return;
    el = document.createElement("div");
    el.id = "notchy-hint";
    el.textContent = "Notchy: signing in with email? Type the code from the email here (the link opens your browser instead).";
    el.style.cssText = "position:fixed;left:12px;right:12px;bottom:12px;z-index:2147483647;" +
      "padding:8px 12px;border-radius:10px;background:#111;color:#eee;font:12px/1.4 system-ui,sans-serif;" +
      "text-align:center;pointer-events:none;opacity:.92";
    document.body.appendChild(el);
  }
  setInterval(put, 800);
})();
"#;

/// Pop-ups the sign-in window may open: https pages of Google, Apple or Claude only.
// ---------- "Sign in with browser" (Claude Code's own login) ----------
// Google refuses sign-in inside an app window ("browser may not be secure"), so the
// easy route is Claude Code's OFFICIAL login command, `claude auth login`. It opens
// your normal default browser (Google works there), and Claude Code saves its login to
// ~/.claude/.credentials.json, which claude_login.rs already reads. Notchy itself never
// signs in or touches the OAuth flow; it only starts the command and watches the file.

/// Usage tab "Sign in with browser". Error text = Claude Code isn't installed (the tab
/// then points to "Other way", the window above).
/// `async` because commands that start windows/processes must not block the UI thread.
#[tauri::command]
pub async fn claude_browser_login(app: AppHandle) -> Result<(), String> {
    let cred = crate::usage::claude_dir(&crate::usage::home_dir()).join(".credentials.json");
    let before = modified(&cred);
    start_cli_login()?;
    // Watch the login file every 2 s for up to 5 minutes, then stop (idle CPU stays ~0).
    std::thread::spawn(move || {
        for _ in 0..150 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            if !login_changed(before, modified(&cred)) {
                continue;
            }
            // Claude Code may write the file in two steps: give it a moment.
            std::thread::sleep(std::time::Duration::from_millis(500));
            crate::claude_login::force_soon();
            let got = crate::claude_login::refresh(
                &crate::usage::claude_dir(&crate::usage::home_dir()),
                crate::usage::now(),
            );
            crate::claude_desktop::note(&format!("browser login: file changed, check = {}", got.as_str()));
            let _ = app.emit("claude-limits", ());
            let ok = matches!(got, crate::claude_login::Login::Ok | crate::claude_login::Login::Desktop);
            let _ = app.emit("claude-connected", ok);
            return;
        }
    });
    Ok(())
}

fn modified(p: &std::path::Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// A new login = the file exists now and is newer/different than before the click.
pub fn login_changed(before: Option<std::time::SystemTime>, now: Option<std::time::SystemTime>) -> bool {
    now.is_some() && now != before
}

#[cfg(windows)]
fn start_cli_login() -> Result<(), String> {
    use crate::system::quiet_command;
    // Is Claude Code installed? (npm puts claude.cmd on PATH; the native installer claude.exe.)
    let found = quiet_command("where")
        .arg("claude")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if !found {
        return Err("Claude Code isn't installed on this PC".into());
    }
    // A visible console so you can see what Claude Code says. It opens the browser;
    // after "Login successful" press Enter (or close it) and the console goes away.
    quiet_command("cmd")
        .args(["/c", "start", "Sign in to Claude", "cmd", "/c", "claude auth login"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't start Claude Code login ({e})"))
}

#[cfg(not(windows))]
fn start_cli_login() -> Result<(), String> {
    std::process::Command::new("claude")
        .args(["auth", "login"])
        .spawn()
        .map(|_| ())
        .map_err(|_| "Claude Code isn't installed on this PC".to_string())
}

fn sign_in_popup_ok(url: &tauri::Url) -> bool {
    let host = url.host_str().unwrap_or("");
    let ok_site = |site: &str| host == site || host.ends_with(&format!(".{site}"));
    url.scheme() == "https"
        && (ok_site("google.com") || ok_site("apple.com") || ok_site("claude.ai")
            || ok_site("anthropic.com"))
}

/// The claude.ai `sessionKey` cookie value from the sign-in window, if present and valid.
fn grab_key(win: &tauri::WebviewWindow) -> Option<String> {
    let url = "https://claude.ai".parse().ok()?;
    let cookies = win.cookies_for_url(url).ok()?;
    for c in cookies {
        if c.name() == "sessionKey" {
            let v = c.value().to_string();
            if v.starts_with("sk-ant-") && crate::claude_login::safe(&v) {
                return Some(v);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_login_sees_new_file() {
        use std::time::{Duration, SystemTime};
        let t = SystemTime::UNIX_EPOCH + Duration::from_secs(100);
        assert!(super::login_changed(None, Some(t))); // first login ever
        assert!(super::login_changed(Some(t), Some(t + Duration::from_secs(1)))); // re-login
        assert!(!super::login_changed(Some(t), Some(t))); // nothing yet
        assert!(!super::login_changed(None, None)); // still no file
    }

    #[test]
    fn connect_popups() {
        let ok = |u: &str| sign_in_popup_ok(&u.parse().unwrap());
        assert!(ok("https://accounts.google.com/o/oauth2/v2/auth?x=1"));
        assert!(ok("https://appleid.apple.com/auth/authorize"));
        assert!(ok("https://claude.ai/login"));
        assert!(!ok("http://accounts.google.com/"));
        assert!(!ok("https://evilgoogle.com/"));
        assert!(!ok("https://google.com.evil.io/"));
    }
}
