//! Global keyboard shortcuts (Settings → Shortcuts), e.g. Ctrl+Alt+V opens the Clip tab
//! from any app. Saved in `Settings.shortcuts` as action → keys ("clip" → "Ctrl+Alt+V").
//! When a key combo is pressed we only emit `hotkey` with the action name; main.js
//! decides what that does (open a tab, play/pause, screenshot).
//! A combo another app already owns can't be registered: we remember those so the
//! Settings page can say "In use by another app".

use std::collections::BTreeMap;
use std::sync::Mutex;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::settings::SettingsState;

/// Actions whose shortcut failed to register (taken by another app or not valid).
#[derive(Default)]
pub struct Failed(pub Mutex<Vec<String>>);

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
pub fn apply<R: Runtime>(app: &AppHandle<R>, map: &BTreeMap<String, String>) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut failed = Vec::new();
    for (action, keys) in map {
        if keys.trim().is_empty() {
            continue; // shortcut turned off
        }
        match keys.parse::<Shortcut>() {
            Ok(s) if gs.register(s).is_ok() => {}
            _ => failed.push(action.clone()),
        }
    }
    if let Some(state) = app.try_state::<Failed>() {
        *state.0.lock().unwrap() = failed;
    }
}

/// Settings page: which shortcuts could not be registered.
#[tauri::command]
pub fn hotkey_status(app: AppHandle) -> Vec<String> {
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
