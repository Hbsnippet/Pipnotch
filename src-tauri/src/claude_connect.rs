//! "Connect Claude" (v0.11.3): a one-time sign-in when the automatic ways don't work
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
/// MUST be `async`: on Windows, making a new window inside a normal (sync) command
/// freezes the app (Tauri/WebView2 deadlock). That was the owner's bug: the sign-in
/// window stayed white and couldn't even be closed. Async commands run off the main
/// thread, so the window can be built safely.
#[tauri::command]
pub async fn claude_connect(app: AppHandle) {
    if let Some(w) = app.get_webview_window("claude-login") {
        let _ = w.set_focus();
        return;
    }
    let win = match WebviewWindowBuilder::new(&app, "claude-login", WebviewUrl::External(
        "https://claude.ai/login".parse().unwrap(),
    ))
    .title("Sign in to Claude")
    .inner_size(460.0, 720.0)
    .center()
    .focused(true)
    // "Continue with Google/Apple" opens a small pop-up window. Tauri blocks ALL
    // pop-ups by default, so claude.ai said "Google didn't open" (owner's bug).
    // Allow pop-ups to the sign-in sites only; WebView2 then opens its own pop-up
    // that stays linked to this window, so the login finishes back here.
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

    // Watch that window's cookies for the claude.ai sessionKey. Stop when we get it,
    // the window closes, or after 4 minutes.
    let app2 = app.clone();
    std::thread::spawn(move || {
        for _ in 0..120 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            // Gone? (user closed it) stop quietly.
            if app2.get_webview_window("claude-login").is_none() {
                return;
            }
            if let Some(key) = grab_key(&win) {
                crate::claude_desktop::set_session(key);
                crate::claude_desktop::note("connect: got sessionKey from sign-in window");
                // Fetch the real numbers right away, then tell the usage tab.
                let now = crate::usage::now();
                // Clear the throttle so this really runs.
                crate::claude_login::force_soon();
                crate::claude_login::refresh(&crate::usage::claude_dir(&crate::usage::home_dir()), now);
                let _ = app2.emit("claude-limits", ());
                let _ = win.close();
                return;
            }
        }
        let _ = win.close();
    });
}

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
}
