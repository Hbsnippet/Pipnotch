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
const SLOP: f64 = 2.0; // tight: open only when the mouse is really on the pill (owner: "opens when close")

/// While you drag files (mouse button held), this bigger area at the top
/// center accepts them, even if the notch is only a thin line. Windows only
/// asks a window "do you want this drop?" if the window takes the mouse, and
/// we're click-through most of the time, so a drag used to get the
/// "not allowed" cursor unless it hit the tiny pill exactly.
const DROP_ZONE_W: f64 = 460.0;
const DROP_ZONE_H: f64 = 90.0;

pub fn start(app: AppHandle, window: WebviewWindow, state: Arc<HoverState>) {
    thread::spawn(move || {
        let mut inside_before = false;
        // Is the window currently taking mouse input? Start click-through.
        let mut clickable = false;
        set_clickable(&window, false);

        loop {
            thread::sleep(Duration::from_millis(30));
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

            // Mouse button held = maybe dragging files toward the notch.
            // Taking the mouse here is harmless for other drags (moving a
            // window, selecting text): the app you started in keeps the mouse
            // until you let go. Only file drags get "drag-enter" (Tauri).
            let near_for_drop = crate::guard::left_button_down()
                && (lx - crate::WIN_W / 2.0).abs() <= DROP_ZONE_W / 2.0
                && (-SLOP..=DROP_ZONE_H).contains(&ly);

            if inside != inside_before {
                inside_before = inside;
                let _ = app.emit("hover", inside);
            }

            // This thread is the ONLY place that switches click-through on/off,
            // and only when the answer actually changes. (Before, other code
            // also flipped it, e.g. clicking a tab made the window click-through
            // while the mouse was still on it, so clicks fell to the desktop.)
            let want = inside || pinned || near_for_drop;
            if want != clickable {
                clickable = want;
                set_clickable(&window, want);
            }
        }
    });
}

/// Turn mouse input on/off for the whole window.
/// Tauri's `set_ignore_cursor_events` rewrites ALL the window's extended
/// styles, which wipes our "no focus steal / not in Alt+Tab" styles, so we
/// put them back right after.
fn set_clickable(window: &WebviewWindow, on: bool) {
    let _ = window.set_ignore_cursor_events(!on);
    crate::guard::setup_window(window);
}

#[tauri::command]
pub fn set_hit_rect(rect: Rect, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.rect.lock().unwrap() = rect;
    }
}

/// Keep the window clickable even when the mouse is away (approval card).
/// Only stores the wish; the hover thread applies it within ~30 ms.
#[tauri::command]
pub fn set_pinned(pinned: bool, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.pinned.lock().unwrap() = pinned;
    }
}
