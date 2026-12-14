//! Click-through + hover detection.
//!
//! The notch window is bigger than the black pill you see (it has room for
//! the expanded panel). Everything outside the pill is transparent, and we
//! want clicks there to reach the apps underneath.
//!
//! WINDOWS (v0.9.5): the window gets a "region" = the pill's rectangle (+ a small
//! margin for the springy overshoot and the shadow). Windows only draws and only
//! clicks inside the region; outside, the mouse goes straight to the apps below.
//! The region only changes when the pill's SIZE changes, never on hover.
//! (Before, every hover in/out called Tauri's set_ignore_cursor_events, which turns
//! WS_EX_LAYERED on/off and forces SWP_FRAMECHANGED: Windows rebuilds the window's
//! drawing surface, right when the open/close animation starts = freeze + flicker.)
//! Other systems (Linux test runs) still use set_ignore_cursor_events.
//!
//! A background thread watches where the cursor is and tells the frontend
//! "hover started/ended". The frontend tells us the pill's rectangle with
//! `set_hit_rect` every time the pill changes size.

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

/// Rectangle in logical (CSS) pixels, relative to the window's top-left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Deserialize)]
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
    /// Windows: the window region we set last (see update_region).
    #[cfg(windows)]
    region: Mutex<RegionState>,
}

#[cfg(windows)]
#[derive(Default)]
struct RegionState {
    shown: Option<Rect>,       // region set last
    want: Rect,                // rect asked for last
    changed_at: Option<std::time::Instant>, // when `want` last changed
}

/// Extra pixels around the pill that still count as "on the notch", so it's
/// easy to hit when you slam the mouse into the top edge of the screen.
const SLOP: f64 = 6.0;

/// While you drag files (mouse button held), this bigger area at the top
/// center accepts them, even if the notch is only a thin line. Windows only
/// asks a window "do you want this drop?" if the window takes the mouse, and
/// we're click-through most of the time, so a drag used to get the
/// "not allowed" cursor unless it hit the tiny pill exactly.
const DROP_ZONE_W: f64 = 460.0;
const DROP_ZONE_H: f64 = 90.0;

/// While shrinking, the pill animates for 0.42 s inside its OLD (bigger) box, so the
/// region keeps the old size a little longer (see resizeNotch in main.js).
#[cfg(windows)]
const SHRINK_KEEP: Duration = Duration::from_millis(480);

pub fn start(app: AppHandle, window: WebviewWindow, state: Arc<HoverState>) {
    thread::spawn(move || {
        let mut inside_before = false;
        // Non-Windows: is the window currently taking mouse input? Start click-through.
        #[cfg(not(windows))]
        let mut clickable = false;
        #[cfg(not(windows))]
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
            let drop_on = crate::guard::left_button_down()
                && (lx - crate::WIN_W / 2.0).abs() <= DROP_ZONE_W / 2.0
                && (-SLOP..=DROP_ZONE_H).contains(&ly);

            if inside != inside_before {
                inside_before = inside;
                let _ = app.emit("hover", inside);
            }

            #[cfg(windows)]
            {
                let mut want = r;
                if drop_on {
                    let zone = Rect { x: (crate::WIN_W - DROP_ZONE_W) / 2.0, y: 0.0, w: DROP_ZONE_W, h: DROP_ZONE_H };
                    want = union(want, zone);
                }
                update_region(&window, &state, want, scale);
            }

            // Non-Windows: this thread is the ONLY place that switches
            // click-through on/off, and only when the answer changes.
            #[cfg(not(windows))]
            {
                let pinned = *state.pinned.lock().unwrap();
                let want = inside || pinned || drop_on;
                if want != clickable {
                    clickable = want;
                    set_clickable(&window, want);
                }
            }
        }
    });
}

/// Windows: make the region match `want`. Growing (or first time): at once.
/// Shrinking: keep the old area too until the shrink animation is over.
/// Called by the hover thread every 30 ms (handles the delayed shrink + file drags)
/// and by `set_hit_rect` (so a GROWING notch gets its room before the animation starts).
#[cfg(windows)]
fn update_region(window: &WebviewWindow, state: &HoverState, want: Rect, scale: f64) {
    let mut st = state.region.lock().unwrap();
    if want != st.want || st.changed_at.is_none() {
        st.want = want;
        st.changed_at = Some(std::time::Instant::now());
    }
    let recent = st.changed_at.is_some_and(|t| t.elapsed() < SHRINK_KEEP);
    let apply = match st.shown {
        Some(old) if !contains(want, old) && recent => union(old, want),
        _ => want,
    };
    if st.shown != Some(apply) {
        st.shown = Some(apply);
        set_region(window, apply, scale);
    }
}

#[cfg(windows)]
fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y }
}

/// Does `a` cover all of `b`?
#[cfg(windows)]
fn contains(a: Rect, b: Rect) -> bool {
    a.x <= b.x && a.y <= b.y && a.x + a.w >= b.x + b.w && a.y + a.h >= b.y + b.h
}

/// Windows: only this rectangle of the window is drawn and takes the mouse.
/// Margin (logical px) around big panels: room for the springy overshoot (~7 %) and
/// the small shadow. Small pills (the thin line, the clock) get none, so they never
/// block clicks on browser tabs right below them.
#[cfg(windows)]
fn set_region(window: &WebviewWindow, r: Rect, scale: f64) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
    let m = if r.h > 40.0 { 18.0 } else { 0.0 };
    let (side, bottom) = (m, m);
    let Ok(hwnd) = window.hwnd() else { return };
    let px = |v: f64| (v * scale).round() as i32;
    unsafe {
        let rgn = CreateRectRgn(px(r.x - side), 0, px(r.x + r.w + side), px(r.y + r.h + bottom));
        // false = don't force a repaint: WebView2 draws itself; Windows just masks.
        // On success Windows owns `rgn` (we must not delete it).
        let _ = SetWindowRgn(HWND(hwnd.0 as _), Some(rgn), false);
    }
}

/// Non-Windows: turn mouse input on/off for the whole window.
#[cfg(not(windows))]
fn set_clickable(window: &WebviewWindow, on: bool) {
    let _ = window.set_ignore_cursor_events(!on);
    crate::guard::setup_window(window);
}

#[tauri::command]
pub fn set_hit_rect(rect: Rect, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.rect.lock().unwrap() = rect;
        // Windows: set the region NOW (not at the next 30 ms tick). The frontend waits
        // for this call to return before it starts the grow animation, so the growing
        // pill is never cut off at the old size.
        #[cfg(windows)]
        if let Some(w) = app.get_webview_window("notch") {
            if let Ok(scale) = w.scale_factor() {
                update_region(&w, &state, rect, scale);
            }
        }
    }
}

/// Keep the window clickable even when the mouse is away (approval card).
/// Only stores the wish; the hover thread applies it within ~30 ms.
/// (Windows: the pill's region is always clickable, so this isn't needed there.)
#[tauri::command]
pub fn set_pinned(pinned: bool, app: AppHandle) {
    if let Some(state) = app.try_state::<Arc<HoverState>>() {
        *state.pinned.lock().unwrap() = pinned;
    }
}
