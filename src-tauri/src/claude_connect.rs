//! "Connect Claude": a one-time sign-in when the automatic ways don't work
//! (the desktop app keeps its cookie file locked, or the login expired).
//!
//! 1. BEST: Claude Code is on this PC (even off PATH, cli_login::find) → run its own
//!    `claude auth login` (cli_login.rs).
//!    That opens your NORMAL browser (Google sign-in works there), Claude Code saves
//!    `.credentials.json`, and claude_login.rs (source 2) reads it. Nothing to type.
//! 2. No Claude Code: the usage tab shows "Sign in" → the small in-app window below
//!    (email + code works there; Google refuses sign-in inside app windows, Google's rule).
//!    We used to offer a 322 MB download of Claude Code instead: too heavy, removed.
//!    Token numbers already come from the logs on this PC; signing in only adds live limits.
//!
//! In the fallback, "Sign in" opens a small window at claude.ai.
//! You sign in once; we read the `sessionKey` cookie straight from that window (Tauri's
//! own cookie API, no file copying), save it (DPAPI-encrypted, claude_desktop.rs) so it
//! lasts across restarts, close the window, and the real % appears. Only the session
//! cookie is kept, only sent to claude.ai.

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// "Connect" for Claude. If Claude Code is anywhere on this PC (cli_login::find also looks
/// outside PATH), run its own `claude auth login` → your normal browser.
/// Returns "browser", or "nocli" when Claude Code isn't found: the usage tab then offers
/// "Sign in" = the email sign-in window (`claude_connect_window`). We don't open that
/// window on our own: Google sign-in can't work in it, so the user picks it knowingly.
///
/// MUST be `async`: commands that start windows/processes must not block the UI thread.
#[tauri::command]
pub async fn claude_connect(app: AppHandle) -> Result<String, String> {
    // First Connect click = the yes to use the saved sign-in. It may already work.
    if crate::agent_setup::allow_limits(&app) {
        use crate::claude_login::Login;
        let app2 = app.clone();
        let ok = tauri::async_runtime::spawn_blocking(move || {
            let got = crate::claude_login::refresh(&crate::usage::claude_dir(&crate::usage::home_dir()), crate::usage::now());
            let ok = matches!(got, Login::Ok | Login::Desktop);
            if ok { crate::cli_login::emit_connected(&app2, "claude", true) }
            ok
        }).await.unwrap_or(false);
        if ok {
            return Ok("connected".into());
        }
    }
    // Found on the PC, else a copy Notchy 0.1.3 downloaded (that version had a Download
    // button), else "nocli": the tab then offers the email sign-in window.
    match crate::cli_login::find("claude").or_else(|| old_download(&app)) {
        Some(exe) => {
            connect_with_claude_code(app, &exe)?;
            Ok("browser".into())
        }
        None => Ok("nocli".into()),
    }
}

/// claude.exe that Notchy 0.1.3 downloaded to <app local data>\claude-cli (if still there).
fn old_download(app: &AppHandle) -> Option<std::path::PathBuf> {
    let exe = app.path().app_local_data_dir().ok()?.join("claude-cli").join("claude.exe");
    exe.is_file().then_some(exe)
}

/// The in-app email sign-in window ("Sign in" when Claude Code isn't on this PC).
/// MUST be `async`: on Windows, building a window inside a sync command deadlocks
/// (Tauri/WebView2) and leaves a frozen white window.
#[tauri::command]
pub async fn claude_connect_window(app: AppHandle) -> Result<String, String> {
    open_window(app)?;
    Ok("window".into())
}

/// Runs `claude auth login --claudeai` (subscription login, skips the "which account
/// type" question) in a console. We watch Claude Code's login file (CLAUDE_CONFIG_DIR or
/// ~/.claude, `.credentials.json`) and fetch the limits when it changes.
pub fn connect_with_claude_code(app: AppHandle, exe: &std::path::Path) -> Result<(), String> {
    let dir = crate::usage::claude_dir(&crate::usage::home_dir());
    let creds = dir.join(".credentials.json");
    crate::claude_desktop::note(&format!("connect: running {} auth login", exe.display()));
    crate::cli_login::start(app, "claude", "Connect Claude", exe, "auth login --claudeai", creds, move || {
        // Ask right away (clear the 2/10-minute wait).
        crate::claude_login::force_soon();
        let got = crate::claude_login::refresh(&dir, crate::usage::now());
        matches!(got, crate::claude_login::Login::Ok | crate::claude_login::Login::Desktop)
    })
}

/// Where the fallback window goes: centred left-right, but BELOW the notch's area
/// (WIN_H tall at the top of the screen), so its title bar and X are never hidden
/// behind the open notch. Shorter than 720 on small screens. Logical pixels.
fn window_spot(screen_w: f64, screen_h: f64) -> (f64, f64, f64, f64) {
    let w = 460.0_f64.min(screen_w - 24.0);
    let top = crate::WIN_H + 8.0;
    // Leave ~56 px for the taskbar at the bottom.
    let h = 720.0_f64.min(screen_h - top - 56.0).max(420.0);
    let x = ((screen_w - w) / 2.0).max(0.0);
    // Tiny screen: start higher rather than run off the bottom.
    let y = top.min((screen_h - h - 56.0).max(0.0));
    (x, y, w, h)
}

/// The in-app sign-in window (only when Claude Code isn't installed, picked by hand).
/// Err = the window couldn't be made (e.g. WebView2 broken): the usage tab shows it.
/// Never a silent end: closing the window before signing in, or 1 hour passing, emits
/// `account-connect-failed` → the tab shows why + "Try again".
fn open_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("claude-login") {
        crate::guard::bring_to_front(&w);
        return Ok(());
    }
    let screen = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let s = m.size().to_logical::<f64>(m.scale_factor());
            (s.width, s.height)
        })
        .unwrap_or((1920.0, 1080.0));
    let (x, y, w, h) = window_spot(screen.0, screen.1);
    let win = match WebviewWindowBuilder::new(&app, "claude-login", WebviewUrl::External(
        "https://claude.ai/login".parse().unwrap(),
    ))
    .title("Sign in to Claude")
    .inner_size(w, h)
    .position(x, y)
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
            return Err(format!("Couldn't open the sign-in window ({e})"));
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
            // Gone? (user closed it) → "Try again" on the tab, not an endless "waiting".
            if app2.get_webview_window("claude-login").is_none() {
                crate::cli_login::emit_failed(&app2, "claude", "The sign-in window closed before you finished");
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
            crate::cli_login::emit_connected(&app2, "claude", got == crate::claude_login::Login::Desktop);
            let _ = win.close();
            return;
        }
        let _ = win.close();
        crate::cli_login::emit_failed(&app2, "claude", "Sign-in took too long (1 hour)");
    });
    Ok(())
}

/// A small line at the bottom of claude.ai's login page. Email sign-in sends a link AND a
/// code: clicking the link logs in your normal browser, not this window, so say to type
/// the code here. Also: Google refuses this window; Claude Code's browser sign-in works. Only on claude.ai/login, only shown, never reads or sends anything.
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
    el.textContent = "Pipnotch: use email and type the code from the email here (the link opens your browser instead). " +
      "Google may not work in this window. Install Claude Code for one-click Google sign-in in your browser.";
    el.style.cssText = "position:fixed;left:12px;right:12px;bottom:12px;z-index:2147483647;" +
      "padding:8px 12px;border-radius:10px;background:#111;color:#eee;font:12px/1.4 system-ui,sans-serif;" +
      "text-align:center;pointer-events:none;opacity:.92";
    document.body.appendChild(el);
  }
  setInterval(put, 800);
})();
"#;

/// Pop-ups the sign-in window may open: https pages of Google, Apple or Claude only.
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
    fn connect_popups() {
        let ok = |u: &str| sign_in_popup_ok(&u.parse().unwrap());
        assert!(ok("https://accounts.google.com/o/oauth2/v2/auth?x=1"));
        assert!(ok("https://appleid.apple.com/auth/authorize"));
        assert!(ok("https://claude.ai/login"));
        assert!(!ok("http://accounts.google.com/"));
        assert!(!ok("https://evilgoogle.com/"));
        assert!(!ok("https://google.com.evil.io/"));
    }

    #[test]
    fn connect_window_below_notch() {
        // 1080p: full size, top edge below the notch area, centred.
        let (x, y, w, h) = window_spot(1920.0, 1080.0);
        assert!(y >= crate::WIN_H);
        assert_eq!((w, h), (460.0, 720.0));
        assert_eq!(x, (1920.0 - 460.0) / 2.0);
        // Small laptop (1366x768 at 100%): shorter, still below the notch, fits on screen.
        let (_, y, _, h) = window_spot(1366.0, 768.0);
        assert!(y >= crate::WIN_H && y + h <= 768.0);
    }
}
