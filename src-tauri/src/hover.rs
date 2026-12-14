//! Click-through + hover detection.
//!
//! The notch window is bigger than the black pill you see (it has room for
//! the expanded panel). Everything outside the pill is transparent, and we
//! want clicks there to reach the apps underneath. So by default the window
//! ignores the mouse completely, and a background thread watches where the
//! cursor is. When the cursor enters the pill's rectangle, we turn mouse
//! input back on and tell the frontend "hover started".
//!
//! The frontend tells us the pill's current rectangle with `set_hit_rect`
//! every time the pill changes size.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

/// Rectangle in logical (CSS) pixels, relative to the window's top-left corner.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Default)]
pub struct HoverState {
    pub rect: Mutex<Rect>,
    /// When true, the window stays clickable even if the cursor is outside
    /// the rect (used while an approval card is open).
    pub pinned: Mutex<bool>,
}

/// Extra pixels around the pill that still count as "on the notch", so it's
/// easy to hit when you slam the mouse into the top edge of the screen.
const SLOP: f64 = 6.0;

pub fn start(app: AppHandle, window: WebviewWindow, state: Arc<HoverState>) {
    thread::spawn(move || {
        let mut inside_before = false;
        // Start click-through.
        let _ = window.set_ignore_cursor_events(true);

        loop {
            thread::sleep(Duration::from_millis(40));
            // Hidden (e.g. a full-screen game is in front): nothing to hover.
            if !window.is_visible().unwrap_or(false) {
                continue;
            }

            let (Ok(cursor), Ok(win_pos), Ok(scale)) = (
                app.cursor_position(),
                window.outer_position(),
                window.scale_factor(),
            ) else {
                continue;
            };

            // Cursor position relative to the window, in logical pixels.
            let lx = (cursor.x - win_pos.x as f64) / scale;
            let ly = (cursor.y - win_pos.y as f64) / scale;

            let r = *state.rect.lock().unwrap();
            let pinned = *state.pinned.lock().unwrap();
            // The top edge gets extra slop upward (negative y) because the
            // cursor can sit at y = 0 of the screen, which is the window's top.
            let inside = lx >= r.x - SLOP
                && lx <= r.x + r.w + SLOP
                && ly >= r.y - SLOP
                && ly <= r.y + r.h + SLOP;

            if inside != inside_before {
                inside_before = inside;
                let _ = window.set_ignore_cursor_events(!(inside || pinned));
                let _ = app.emit("hover", inside);
            } else if pinned {
                let _ = window.set_ignore_cursor_events(false);
            }
        }
    });
}

#[tauri::command]
pub fn set_hit_rect(rect: Rect, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.rect.lock().unwrap() = rect;
    }
}

#[tauri::command]
pub fn set_pinned(pinned: bool, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.pinned.lock().unwrap() = pinned;
    }
    if let Some(w) = app.get_webview_window("notch") {
        // Unpinning: go back to click-through until the cursor is on the pill.
        let _ = w.set_ignore_cursor_events(!pinned);
    }
}
