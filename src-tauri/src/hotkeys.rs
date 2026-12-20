//! Global keyboard shortcuts (Settings → Shortcuts), e.g. Ctrl+Alt+V opens the Clip tab
//! from any app. Saved in `Settings.shortcuts` as action → keys ("clip" → "Ctrl+Alt+V").
//! When a key combo is pressed we only emit `hotkey` with the action name; main.js
//! decides what that does (open a tab, play/pause, screenshot).
//! A combo another app already owns can't be registered: we remember those so the
//! Settings page can say "In use by another app".
//! On keyboards with an AltGr key (Polish, German...) Windows treats AltGr as Ctrl+Alt,
//! so grabbing Ctrl+Alt+S would steal AltGr+S = "ś". We skip such combos (see `types_letter`).

use std::collections::BTreeMap;
use std::sync::Mutex;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::settings::SettingsState;

/// Actions whose shortcut was not registered, with the reason the Settings page shows:
/// "busy" (taken by another app or not valid) or "letter" (AltGr types a letter with it).
#[derive(Default)]
pub struct Failed(pub Mutex<BTreeMap<String, String>>);

/// Shortcut actions that open a tab (same list as HOTKEY_TABS in main.js).
const TAB_ACTIONS: [&str; 6] = ["home", "media", "timer", "clip", "usage", "tools"];

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, pressed, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let map = app.state::<SettingsState>().0.lock().unwrap().shortcuts.clone();
            let hit = map.into_iter().find(|(_, keys)| keys.parse::<Shortcut>().ok().as_ref() == Some(pressed));
            if let Some((action, _)) = hit {
                let _ = app.emit("hotkey", action);
            }
        })
        .build()
}

/// Forget all old shortcuts and register the current ones. Call after every settings change.
/// `hidden_tabs`: tabs turned off in Settings; their shortcuts would do nothing, so skip them.
pub fn apply<R: Runtime>(app: &AppHandle<R>, map: &BTreeMap<String, String>, hidden_tabs: &[String]) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut failed = BTreeMap::new();
    for (action, keys) in map {
        if keys.trim().is_empty() {
            continue; // shortcut turned off
        }
        if TAB_ACTIONS.contains(&action.as_str()) && hidden_tabs.contains(action) {
            continue; // its tab is hidden
        }
        match keys.parse::<Shortcut>() {
            Ok(s) if types_letter(&s) => {
                failed.insert(action.clone(), "letter".to_string());
            }
            Ok(s) if gs.register(s).is_ok() => {}
            _ => {
                failed.insert(action.clone(), "busy".to_string());
            }
        }
    }
    if let Some(state) = app.try_state::<Failed>() {
        *state.0.lock().unwrap() = failed;
    }
}

/// True if this is exactly Ctrl+Alt+<key> and, on the keyboard layout in use right now,
/// AltGr+<key> types a character (e.g. AltGr+S = "ś" on Polish). Registering it would
/// swallow that letter in every app, so we leave it alone.
#[cfg(windows)]
fn types_letter(s: &Shortcut) -> bool {
    use tauri_plugin_global_shortcut::{Code, Modifiers};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    if s.mods != (Modifiers::CONTROL | Modifiers::ALT) {
        return false; // Shift or Win in the combo: AltGr alone never sends that
    }
    // Only keys that can type something (same key → VK table as the shortcut plugin).
    let vk: u16 = match s.key {
        Code::KeyA => 0x41, Code::KeyB => 0x42, Code::KeyC => 0x43, Code::KeyD => 0x44,
        Code::KeyE => 0x45, Code::KeyF => 0x46, Code::KeyG => 0x47, Code::KeyH => 0x48,
        Code::KeyI => 0x49, Code::KeyJ => 0x4A, Code::KeyK => 0x4B, Code::KeyL => 0x4C,
        Code::KeyM => 0x4D, Code::KeyN => 0x4E, Code::KeyO => 0x4F, Code::KeyP => 0x50,
        Code::KeyQ => 0x51, Code::KeyR => 0x52, Code::KeyS => 0x53, Code::KeyT => 0x54,
        Code::KeyU => 0x55, Code::KeyV => 0x56, Code::KeyW => 0x57, Code::KeyX => 0x58,
        Code::KeyY => 0x59, Code::KeyZ => 0x5A,
        Code::Digit0 => 0x30, Code::Digit1 => 0x31, Code::Digit2 => 0x32, Code::Digit3 => 0x33,
        Code::Digit4 => 0x34, Code::Digit5 => 0x35, Code::Digit6 => 0x36, Code::Digit7 => 0x37,
        Code::Digit8 => 0x38, Code::Digit9 => 0x39,
        Code::Equal => VK_OEM_PLUS.0, Code::Comma => VK_OEM_COMMA.0, Code::Minus => VK_OEM_MINUS.0,
        Code::Period => VK_OEM_PERIOD.0, Code::Semicolon => VK_OEM_1.0, Code::Slash => VK_OEM_2.0,
        Code::Backquote => VK_OEM_3.0, Code::BracketLeft => VK_OEM_4.0, Code::Backslash => VK_OEM_5.0,
        Code::BracketRight => VK_OEM_6.0, Code::Quote => VK_OEM_7.0, Code::IntlBackslash => VK_OEM_102.0,
        _ => return false, // F-keys, arrows...: never a letter
    };
    unsafe {
        // The layout of the app in front (each app can have its own); 0 = ours as fallback.
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let hkl = GetKeyboardLayout(thread);
        let scan = MapVirtualKeyExW(vk as u32, MAPVK_VK_TO_VSC, Some(hkl));
        // Pretend Ctrl + Alt are held, the way AltGr shows up (left Ctrl + right Alt).
        let mut state = [0u8; 256];
        for k in [VK_CONTROL, VK_MENU, VK_LCONTROL, VK_RMENU] {
            state[k.0 as usize] = 0x80;
        }
        let mut buf = [0u16; 8];
        // Flag 0x4 = don't disturb the keyboard state (no dead key left half-typed).
        let n = ToUnicodeEx(vk as u32, scan, &state, &mut buf, 0x4, Some(hkl));
        // n > 0: typed that many characters. n < 0: a dead key (accent), also a "letter".
        // Ignore control characters, which some layouts return for Ctrl combos.
        n < 0 || (n > 0 && buf[0] >= 0x20)
    }
}

/// Other systems have no AltGr = Ctrl+Alt trick.
#[cfg(not(windows))]
fn types_letter(_: &Shortcut) -> bool {
    false
}

/// Settings page: shortcuts that were not registered, action → reason ("busy"/"letter").
#[tauri::command]
pub fn hotkey_status(app: AppHandle) -> BTreeMap<String, String> {
    app.try_state::<Failed>().map(|s| s.0.lock().unwrap().clone()).unwrap_or_default()
}

/// Default combos. Ctrl+Alt+letter is rarely taken by Windows or common apps.
pub fn defaults() -> BTreeMap<String, String> {
    [
        ("home", "Ctrl+Alt+N"),
        ("clip", "Ctrl+Alt+V"),
        ("usage", "Ctrl+Alt+L"),
        ("timer", "Ctrl+Alt+T"),
        ("media", "Ctrl+Alt+M"),
        ("tools", "Ctrl+Alt+C"),
        ("playpause", "Ctrl+Alt+P"),
        ("snip", "Ctrl+Alt+S"),
    ]
    .into_iter()
    .map(|(a, k)| (a.to_string(), k.to_string()))
    .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn defaults_parse() {
        for (action, keys) in super::defaults() {
            assert!(keys.parse::<super::Shortcut>().is_ok(), "{action}: {keys}");
        }
        assert!("Ctrl+Alt+F5".parse::<super::Shortcut>().is_ok());
        assert!("Shift+Alt+7".parse::<super::Shortcut>().is_ok());
    }
}
