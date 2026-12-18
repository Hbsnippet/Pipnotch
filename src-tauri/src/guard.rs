//! Guard: fixes the classic "notch app" annoyances.
//!
//! - Hides the notch while a full-screen app/game/video is in front
//!   (but still shows Claude approvals, because those block your work).
//! - Re-centers it when the resolution, scaling or main monitor changes.
//! - Keeps it on top: other "always on top" windows can push it under.
//! - Keeps it out of Alt+Tab, and stops clicks on it from stealing focus
//!   from the app you're typing in.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow};

use crate::approvals::Approvals;
use crate::WIN_W;

/// Set once the page has loaded and drawn (see the `ready` command), so we
/// never show a blank/white window at startup.
#[derive(Default)]
pub struct Ready(pub AtomicBool);

#[tauri::command]
pub fn ready(app: AppHandle) {
    app.state::<Ready>().0.store(true, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("notch") {
        let _ = w.show();
        // Tauri rewrites the window styles on show/hide: put ours back.
        setup_window(&w);
    }
}

/// True while the user types in the notch (Timer tab to-do box). Normally the
/// notch never takes keyboard focus (WS_EX_NOACTIVATE, so clicks don't steal it
/// from your app); while typing we drop that so the keys reach the text box.
static TYPING: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn set_typing(on: bool, app: AppHandle) {
    TYPING.store(on, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("notch") {
        setup_window(&w);
        if on {
            let _ = w.set_focus();
        }
    }
}

/// Window styles that can only be set with the Win32 API.
pub fn setup_window(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        win::set_styles(hwnd.0 as _, TYPING.load(Ordering::Relaxed));
    }
    #[cfg(not(windows))]
    let _ = window;
}

/// Where the window should be: top-center of the main screen (physical px).
pub fn target_position(window: &WebviewWindow) -> Option<PhysicalPosition<i32>> {
    let monitor = window.primary_monitor().ok()??;
    let scale = monitor.scale_factor();
    let pos = monitor.position();
    let width = monitor.size().width as f64;
    let x = pos.x as f64 + (width - WIN_W * scale) / 2.0;
    Some(PhysicalPosition::new(x.round() as i32, pos.y))
}

pub fn start(app: AppHandle, window: WebviewWindow) {
    std::thread::spawn(move || {
        let mut tick: u64 = 0;
        let mut shown = false;
        loop {
            std::thread::sleep(Duration::from_millis(500));
            tick += 1;
            if !app.state::<Ready>().0.load(Ordering::Relaxed) {
                continue;
            }

            #[cfg(windows)]
            if app.state::<crate::settings::SettingsState>().0.lock().unwrap().show_recent {
                crate::shortcuts::remember_foreground();
            }

            // Every 2 s: move back to top-center if the screen setup changed.
            if tick.is_multiple_of(4) {
                if let (Some(want), Ok(now)) = (target_position(&window), window.outer_position()) {
                    if (want.x - now.x).abs() > 1 || (want.y - now.y).abs() > 1 {
                        let _ = window.set_position(want);
                    }
                }
            }

            let hide_in_fs = app
                .state::<crate::settings::SettingsState>()
                .0
                .lock()
                .unwrap()
                .hide_in_fullscreen;
            let fullscreen = hide_in_fs && is_fullscreen_app_in_front(&window);
            let pending = app.state::<Approvals>().pending() > 0;
            let want_shown = !fullscreen || pending;

            if want_shown != shown {
                shown = want_shown;
                let _ = if shown { window.show() } else { window.hide() };
                setup_window(&window); // Tauri rewrites the window styles on show/hide
            }

            // Every 2 s while visible: make sure we're still on top.
            #[cfg(windows)]
            if shown && tick.is_multiple_of(4) {
                if let Ok(hwnd) = window.hwnd() {
                    win::keep_on_top(hwnd.0 as _);
                }
            }
        }
    });
}

/// Is the left mouse button held right now (anywhere, any app)?
pub fn left_button_down() -> bool {
    #[cfg(windows)]
    {
        win::left_button_down()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn is_fullscreen_app_in_front(window: &WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        window.hwnd().map(|h| win::fullscreen_app_in_front(h.0 as _)).unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

#[cfg(windows)]
mod win {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, IsZoomed,
        SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, GWL_STYLE, WS_CAPTION, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

    pub fn left_button_down() -> bool {
        // High bit set = the button is down right now.
        unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0 }
    }

    // Tauri's window handle comes from a different version of the `windows`
    // crate, so we pass the raw pointer and wrap it in our own HWND type.
    type Raw = *mut core::ffi::c_void;

    /// TOOLWINDOW = not in Alt+Tab. NOACTIVATE = clicking doesn't take focus.
    /// `typing` = leave NOACTIVATE off so the window can take the keyboard.
    pub fn set_styles(hwnd: Raw, typing: bool) {
        let hwnd = HWND(hwnd);
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let noact = WS_EX_NOACTIVATE.0 as isize;
            let ex = if typing { ex & !noact } else { ex | noact };
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_TOOLWINDOW.0 as isize);
        }
    }

    pub fn keep_on_top(hwnd: Raw) {
        let hwnd = HWND(hwnd);
        unsafe {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
            let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        }
    }

    /// True if the window in front covers the whole screen the notch is on,
    /// like a game, a full-screen video, or a browser in F11 mode.
    /// Maximized windows don't count, as long as they still have a title bar.
    /// (Chrome/Edge/Brave keep a window "maximized" when a YouTube video goes
    /// full screen; they only remove the title bar. Before, we skipped every
    /// maximized window, so the notch stayed on top of full-screen videos.)
    pub fn fullscreen_app_in_front(ours: Raw) -> bool {
        let ours = HWND(ours);
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null() || fg == ours {
                return false;
            }

            // The desktop and the taskbar cover the screen too; ignore them.
            let mut buf = [0u16; 64];
            let n = GetClassNameW(fg, &mut buf).max(0) as usize;
            let class = String::from_utf16_lossy(&buf[..n]);
            if matches!(
                class.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            ) {
                return false;
            }
            let style = GetWindowLongPtrW(fg, GWL_STYLE) as u32;
            let has_title_bar = style & WS_CAPTION.0 == WS_CAPTION.0;
            if IsZoomed(fg).as_bool() && has_title_bar {
                return false;
            }

            let monitor = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            if monitor != MonitorFromWindow(ours, MONITOR_DEFAULTTONEAREST) {
                return false; // full screen on a different monitor: no problem
            }
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return false;
            }
            let mut r = RECT::default();
            if GetWindowRect(fg, &mut r).is_err() {
                return false;
            }
            let m = info.rcMonitor;
            r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
        }
    }
}
