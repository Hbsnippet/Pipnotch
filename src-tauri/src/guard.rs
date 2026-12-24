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
/// Does the notch window take the mouse right now? (hover.rs decides, see `set_clickable`.)
static CLICKABLE: AtomicBool = AtomicBool::new(false);

/// Turn mouse input on/off for the notch window (hover.rs is the only caller).
///
/// Not Tauri's `set_ignore_cursor_events`: that rewrites all window styles and forces a
/// frame change every time, which made the open animation stutter. Here we only flip the
/// two click-through bits (WS_EX_LAYERED | WS_EX_TRANSPARENT); hit-testing reads them live.
pub fn set_clickable(window: &WebviewWindow, on: bool) {
    CLICKABLE.store(on, Ordering::Relaxed);
    #[cfg(windows)]
    setup_window(window);
    #[cfg(not(windows))]
    let _ = window.set_ignore_cursor_events(!on); // Linux test builds: Tauri's way
}

/// Put a window in front of everything and give it the keyboard. Pipnotch is never the
/// active app, so Windows would refuse a plain "focus this" and only blink the taskbar.
/// Always-on-top for 1.5 s makes it visible for sure; on Windows we also borrow the
/// foreground app's input queue for a moment (AttachThreadInput) to hand over focus.
pub fn bring_to_front(w: &WebviewWindow) {
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_always_on_top(true);
    let _ = w.set_focus();
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        win::force_foreground(h.0 as _);
    }
    let w = w.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        let _ = w.set_always_on_top(false);
        let _ = w.set_focus();
    });
}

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
        win::set_styles(hwnd.0 as _, TYPING.load(Ordering::Relaxed), CLICKABLE.load(Ordering::Relaxed));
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

            // Every 0.5 s: our window style bits are still right (cheap: one read, and a
            // write only if Tauri changed them, e.g. on show/hide). See `set_clickable`.
            if shown {
                setup_window(&window);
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

/// The window's Win32 handle as a number, so background threads can ask Windows about it
/// directly (it stays the same as long as the window lives; 0 = none).
#[cfg(windows)]
pub fn raw_handle(window: &WebviewWindow) -> isize {
    window.hwnd().map(|h| h.0 as isize).unwrap_or(0)
}

#[cfg(windows)]
pub fn is_shown(handle: isize) -> bool {
    win::is_shown(handle as _)
}

/// Mouse position relative to the window in logical px; None while the window is hidden.
#[cfg(windows)]
pub fn cursor_in_window(handle: isize) -> Option<(f64, f64)> {
    win::cursor_in_window(handle as _)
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
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetCursorPos, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect,
        IsWindowVisible, IsZoomed,
        SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE,
        SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, GWL_STYLE, WS_CAPTION, WS_EX_LAYERED,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

    pub fn is_shown(hwnd: Raw) -> bool {
        unsafe { IsWindowVisible(HWND(hwnd)).as_bool() }
    }

    pub fn cursor_in_window(hwnd: Raw) -> Option<(f64, f64)> {
        let (mut p, mut r) = (POINT::default(), RECT::default());
        unsafe {
            if !is_shown(hwnd) {
                return None;
            }
            GetCursorPos(&mut p).ok()?;
            GetWindowRect(HWND(hwnd), &mut r).ok()?;
            let scale = GetDpiForWindow(HWND(hwnd)).max(96) as f64 / 96.0;
            Some(((p.x - r.left) as f64 / scale, (p.y - r.top) as f64 / scale))
        }
    }

    pub fn left_button_down() -> bool {
        // High bit set = the button is down right now.
        unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0 }
    }

    // Tauri's window handle comes from a different version of the `windows`
    // crate, so we pass the raw pointer and wrap it in our own HWND type.
    type Raw = *mut core::ffi::c_void;

    /// TOOLWINDOW = not in Alt+Tab. NOACTIVATE = clicking doesn't take focus.
    /// `typing` = leave NOACTIVATE off so the window can take the keyboard.
    /// `clickable` = takes the mouse; otherwise LAYERED|TRANSPARENT = clicks go through
    /// (same bits Tauri's set_ignore_cursor_events uses, see `super::set_clickable`).
    /// Only writes when something actually changes.
    pub fn set_styles(hwnd: Raw, typing: bool, clickable: bool) {
        let hwnd = HWND(hwnd);
        unsafe {
            let old = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let noact = WS_EX_NOACTIVATE.0 as isize;
            let through = (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as isize;
            let mut ex = if typing { old & !noact } else { old | noact };
            ex = if clickable { ex & !through } else { ex | through };
            ex |= WS_EX_TOOLWINDOW.0 as isize;
            if ex != old {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
            }
        }
    }

    /// See `super::bring_to_front`.
    pub fn force_foreground(hwnd: Raw) {
        use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        use windows::Win32::UI::WindowsAndMessaging::{
            BringWindowToTop, GetWindowThreadProcessId, SetForegroundWindow,
        };
        let hwnd = HWND(hwnd);
        unsafe {
            let fg = GetForegroundWindow();
            let fg_thread = if fg.0.is_null() { 0 } else { GetWindowThreadProcessId(fg, None) };
            let me = GetCurrentThreadId();
            let attached =
                fg_thread != 0 && fg_thread != me && AttachThreadInput(me, fg_thread, true).as_bool();
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
            if attached {
                let _ = AttachThreadInput(me, fg_thread, false);
            }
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
    /// Maximized windows don't count, as long as they still have a title bar
    /// (browsers keep full-screen videos "maximized" but drop the title bar).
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
