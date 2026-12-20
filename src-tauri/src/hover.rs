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
/// Mouse moving more than this many logical px per 30 ms tick = just passing by.
/// (~0.5 px/ms: a deliberate "go to the notch" stops well under this.)
const FAST: f64 = 14.0;

const DROP_ZONE_W: f64 = 460.0;
const DROP_ZONE_H: f64 = 90.0;

pub fn start(app: AppHandle, window: WebviewWindow, state: Arc<HoverState>) {
    thread::spawn(move || {
        let mut inside_before = false;
        // Last cursor spot (logical px), to measure how fast the mouse moves.
        let mut last = (f64::NAN, f64::NAN);
        // Is the window currently taking mouse input? Start click-through.
        let mut clickable = false;
        // Tauri re-writes the window styles from ITS OWN memory on show/hide. Tell it once
        // that our resting state is click-through, so such a rewrite can never leave an
        // invisible window blocking clicks on the apps below (guard.rs also re-checks).
        let _ = window.set_ignore_cursor_events(true);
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
            let on_pill = lx >= r.x - SLOP
                && lx <= r.x + r.w + SLOP
                && ly >= r.y - SLOP
                && ly <= r.y + r.h + SLOP;

            // "Intent" check (owner: "it opens when I just go close to it"). The small
            // resting pill sits right on top of the browser's tab strip, so the mouse
            // often sweeps ACROSS it on the way to a tab. Only start opening when the
            // mouse slows down on the pill (moved less than FAST px since the last
            // 30 ms tick). Once it counts as inside, moving fast doesn't close it.
            // Big open panels skip this check.
            let speed = (lx - last.0).hypot(ly - last.1); // NaN on the first tick
            last = (lx, ly);
            let inside = counts_as_inside(on_pill, r.h < 60.0, inside_before, speed);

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

/// Is the mouse "on the notch"? On the pill, and (for the small resting pill, when it
/// wasn't already inside) moving slowly. `speed` = px moved since the last tick (NaN = unknown).
fn counts_as_inside(on_pill: bool, small: bool, inside_before: bool, speed: f64) -> bool {
    // NaN (unknown speed) counts as fast: wait one tick.
    let slow = speed.is_finite() && speed < FAST;
    let rushing = small && !inside_before && !slow;
    on_pill && !rushing
}

/// Turn mouse input on/off for the whole window: guard.rs flips just the two style bits
/// (v0.15, no more Tauri style rewrite + frame change on every hover in/out).
fn set_clickable(window: &WebviewWindow, on: bool) {
    crate::guard::set_clickable(window, on);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hover_intent() {
        // Sweeping across the small pill toward a browser tab: doesn't count.
        assert!(!counts_as_inside(true, true, false, 40.0));
        // First tick (no speed yet): wait one tick.
        assert!(!counts_as_inside(true, true, false, f64::NAN));
        // Slowing down / resting on it: counts.
        assert!(counts_as_inside(true, true, false, 3.0));
        // Already inside: fast moves keep it open.
        assert!(counts_as_inside(true, true, true, 80.0));
        // Big open panel: no speed check.
        assert!(counts_as_inside(true, false, false, 80.0));
        // Off the pill: never.
        assert!(!counts_as_inside(false, true, true, 0.0));
    }
}
