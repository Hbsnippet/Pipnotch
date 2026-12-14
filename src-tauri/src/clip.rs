//! Clipboard history (Clip tab).
//!
//! A thread watches the clipboard and keeps the last few TEXT copies in
//! memory (never written to disk, gone when Notchy quits). Clicking an entry
//! in the notch copies it again.
//!
//! On Windows we only open the clipboard when its "sequence number" changes,
//! so we don't keep it locked (other apps can fail to copy while it's open).
//! Copies that password managers mark as private are skipped.

use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::settings::SettingsState;

const MAX_ITEMS: usize = 20;
/// Very long copies are cut so the history stays small.
const MAX_CHARS: usize = 20_000;

#[derive(Clone, Serialize)]
pub struct ClipItem {
    pub id: u64,
    pub text: String,
}

#[derive(Default)]
pub struct ClipHistory {
    items: Mutex<Vec<ClipItem>>, // newest first
    next_id: Mutex<u64>,
}

impl ClipHistory {
    /// Add a copy to the top (or move it there if we have it already).
    fn push(&self, text: String) -> bool {
        let text: String = text.chars().take(MAX_CHARS).collect();
        if text.trim().is_empty() {
            return false;
        }
        let mut items = self.items.lock().unwrap();
        if items.first().map(|i| i.text == text).unwrap_or(false) {
            return false; // same as the newest: nothing new
        }
        items.retain(|i| i.text != text);
        let mut id = self.next_id.lock().unwrap();
        *id += 1;
        items.insert(0, ClipItem { id: *id, text });
        items.truncate(MAX_ITEMS);
        true
    }
    fn list(&self) -> Vec<ClipItem> {
        self.items.lock().unwrap().clone()
    }
}

fn enabled(app: &AppHandle) -> bool {
    app.state::<SettingsState>().0.lock().unwrap().clipboard_history
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_seq: Option<u32> = None;
        loop {
            std::thread::sleep(Duration::from_millis(600));
            let history = app.state::<ClipHistory>();
            if !enabled(&app) {
                // Turned off in Settings: forget everything.
                if !history.items.lock().unwrap().is_empty() {
                    history.items.lock().unwrap().clear();
                    let _ = app.emit("clipboard", history.list());
                }
                last_seq = None;
                continue;
            }
            let seq = sys::sequence();
            if seq.is_some() && seq == last_seq {
                continue; // nothing new was copied
            }
            last_seq = seq;
            if sys::is_private() {
                continue;
            }
            if let Some(text) = read_text() {
                if history.push(text) {
                    let _ = app.emit("clipboard", history.list());
                }
            }
        }
    });
}

fn read_text() -> Option<String> {
    let mut cb = arboard::Clipboard::new().ok()?;
    cb.get_text().ok()
}

/// Put text on the clipboard (used by the Clip tab and by phone uploads).
pub fn write_text(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text.to_owned()).map_err(|e| e.to_string())
}

/// Put a picture on the clipboard (screenshots). `rgba` is width*height*4 bytes.
pub fn write_image(width: usize, height: usize, rgba: Vec<u8>) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_image(arboard::ImageData { width, height, bytes: rgba.into() })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clip_list(app: AppHandle) -> Vec<ClipItem> {
    app.state::<ClipHistory>().list()
}

/// Copy a history entry again (it moves to the top).
#[tauri::command]
pub fn clip_copy(id: u64, app: AppHandle) -> Result<(), String> {
    let history = app.state::<ClipHistory>();
    let text = history
        .list()
        .into_iter()
        .find(|i| i.id == id)
        .map(|i| i.text)
        .ok_or("That copy is gone")?;
    write_text(&text)?;
    history.push(text);
    let _ = app.emit("clipboard", history.list());
    Ok(())
}

/// Forget one entry (`id`) or all of them (`id` = null).
#[tauri::command]
pub fn clip_forget(id: Option<u64>, app: AppHandle) {
    let history = app.state::<ClipHistory>();
    {
        let mut items = history.items.lock().unwrap();
        match id {
            Some(id) => items.retain(|i| i.id != id),
            None => items.clear(),
        }
    }
    let _ = app.emit("clipboard", history.list());
}

#[cfg(windows)]
mod sys {
    use windows::core::w;
    use windows::Win32::System::DataExchange::{
        GetClipboardSequenceNumber, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };

    /// Goes up by one every time anything is copied. Cheap: no clipboard lock.
    pub fn sequence() -> Option<u32> {
        Some(unsafe { GetClipboardSequenceNumber() })
    }

    /// Password managers (KeePass, 1Password, ...) add one of these markers
    /// to say "don't keep this in a clipboard history".
    pub fn is_private() -> bool {
        unsafe {
            [
                RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")),
                RegisterClipboardFormatW(w!("Clipboard Viewer Ignore")),
            ]
            .into_iter()
            .any(|f| f != 0 && IsClipboardFormatAvailable(f).is_ok())
        }
    }
}

#[cfg(not(windows))]
mod sys {
    /// No cheap change counter here: read the text each time (dev builds only).
    pub fn sequence() -> Option<u32> {
        None
    }
    pub fn is_private() -> bool {
        false
    }
}
