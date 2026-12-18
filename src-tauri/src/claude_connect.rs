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
        bring_to_front(&w);
        return;
    }
    let win = match WebviewWindowBuilder::new(&app, "claude-login", WebviewUrl::External(
        "https://claude.ai/login".parse().unwrap(),
    ))
    .title("Sign in to Claude")
    .inner_size(460.0, 720.0)
    .center()
    .focused(true)
    // Start on top of everything: the notch never takes focus (WS_EX_NOACTIVATE), so
    // Windows treated the new window as "stealing focus" and left it BEHIND other apps,
    // only blinking on the taskbar (owner's bug). bring_to_front() drops this again.
    .always_on_top(true)
    // Small hint at the bottom of the login page (see HINT_JS).
    .initialization_script(HINT_JS)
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
    bring_to_front(&win);

    // Watch that window's cookies for the claude.ai sessionKey, once a second, for as long
    // as the window is open. (It used to give up after 4 minutes, which closed the window
    // while the owner was still fetching the code from their email.)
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

/// Show the window in front of other apps and give it the keyboard, then let it be a
/// normal window again (so the Google/Apple pop-up isn't hidden under it).
fn bring_to_front(w: &tauri::WebviewWindow) {
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_always_on_top(true);
    let _ = w.set_focus();
    let w = w.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let _ = w.set_focus();
        let _ = w.set_always_on_top(false);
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
