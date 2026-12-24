//! User settings, saved as JSON in the app's config folder
//! (on Windows: %APPDATA%\dev.notchy.app\settings.json).
//!
//! The settings window calls `set_settings`; we save the file, apply what
//! needs Rust (start with Windows), and broadcast a `settings` event so the
//! notch page updates right away.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_autostart::ManagerExt;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)] // missing fields (from older versions) get the defaults below
pub struct Settings {
    pub launch_at_startup: bool,
    pub hide_in_fullscreen: bool,
    /// Shrink to a thin line when nothing is going on (hover to open).
    pub auto_hide: bool,
    /// How long the mouse has to rest on the notch before it opens.
    pub hover_delay_ms: u32,
    pub show_music: bool,
    pub cover_search: bool,
    pub show_wifi: bool,
    pub show_bluetooth: bool,
    pub show_recent: bool,
    pub radio_controls: bool,
    /// "Claude finished" / "Claude needs you" pop-ups.
    pub claude_alerts: bool,
    /// Remember up to 40 copies (memory only, never saved to disk).
    pub clipboard_history: bool,
    /// Convert tab: ids of the 4 tools shown in the notch (the rest are behind
    /// "More"). The ids are listed in src/tools.js; unknown ones are ignored.
    pub notch_tools: Vec<String>,
    /// Home tab: ids of the widgets shown, in order (see WIDGETS in main.js).
    /// Picked with right-click → "Customise Home" or in the settings window.
    pub home_widgets: Vec<String>,
    /// Island style: playing music / a running timer still show as the small pill
    /// while auto-hide is on (otherwise only the thin bar).
    pub live_activities: bool,
    /// Show synced lyrics (asks lrclib.net with the song title + artist).
    pub lyrics: bool,
    /// Colour theme (src/themes/): sorbet (default), frost or champagne.
    pub theme: String,
    /// Soft snowfall in the open notch (only with the Frost theme).
    pub snow: bool,
    /// Little Companion at rest (src/companions.js ids, e.g. "pip", "octo"). Unknown → Pip.
    pub companion: String,
    /// The companion breathes / blinks / hops. Off = it sits still (class `still`).
    pub companion_motion: bool,
    /// Global keyboard shortcuts: action → keys (hotkeys.rs). Empty keys = off.
    pub shortcuts: BTreeMap<String, String>,
    /// Tabs the user turned off (ids like "phone", "usage"). Home can't be hidden.
    pub tabs_configured: bool,
    pub hidden_tabs: Vec<String>,
    /// Agents tab: after an agent finishes, keep its turn open this many seconds so you
    /// can reply from the notch (reply.rs). 0 = off (only while you're typing a reply).
    pub agent_reply_wait: u32,
    /// Settings → Agents → "AI agents" switches that are OFF ("claude", "codex",
    /// "antigravity"): Pipnotch removed its hooks there and won't add them at start.
    pub agent_hooks_off: Vec<String>,
    /// The first-start question "Connect your AI agents?" was answered (agent_setup.rs).
    /// Until then Pipnotch touches no agent's files and uses no saved sign-in.
    pub agents_asked: bool,
    /// May use the sign-ins Claude / Codex saved on this PC to ask THEM for your limits
    /// (claude_login.rs `allow`). Off until you say yes.
    pub limits_ok: bool,
    /// "Ask me in the notch": approval cards in the notch. Off = every approval goes
    /// straight back to the agent's own window (approvals.rs).
    pub approvals_in_notch: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_at_startup: true,
            hide_in_fullscreen: true,
            auto_hide: true,
            hover_delay_ms: 150,
            show_music: true,
            cover_search: false,
            show_wifi: true,
            show_bluetooth: true,
            show_recent: true,
            radio_controls: true,
            claude_alerts: true,
            clipboard_history: true,
            notch_tools: ["images", "merge", "compress", "rotate"].map(String::from).to_vec(),
            home_widgets: ["music", "stats"].map(String::from).to_vec(),
            tabs_configured: false,
            // New installs show Home, Music, Timer, Clip, AI usage (+ Agents on that branch);
            // the rest sit behind the grid button until the user turns them on (owner, 2026-12-21).
            hidden_tabs: ["phone", "tools", "capture"].map(String::from).to_vec(),
            live_activities: true,
            lyrics: true,
            theme: "sorbet".into(),
            snow: true,
            companion: "pip".into(),
            companion_motion: true,
            shortcuts: crate::hotkeys::defaults(),
            agent_reply_wait: 0,
            agent_hooks_off: Vec::new(),
            agents_asked: false,
            limits_ok: false,
            approvals_in_notch: true,
        }
    }
}

#[derive(Default)]
pub struct SettingsState(pub Mutex<Settings>);

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

/// Read settings from disk (or defaults) and apply them. Called at startup.
pub fn load(app: &AppHandle) {
    let mut settings: Settings = file(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    // Removed themes: Ember (design pack 02) and Graphite (owner, 2026-12-21). People who had
    // either one get Sorbet, the default.
    if settings.theme == "ember" || settings.theme == "graphite" {
        settings.theme = "sorbet".into();
    }
    // Older settings had every tab visible by default. Keep explicit opt-outs.
    if !settings.tabs_configured {
        for id in ["phone", "tools", "capture"] {
            if !settings.hidden_tabs.iter().any(|tab| tab == id) {
                settings.hidden_tabs.push(id.into());
            }
        }
        settings.tabs_configured = true;
    }
    apply_autostart(app, settings.launch_at_startup);
    crate::claude_login::allow(settings.limits_ok);
    crate::hotkeys::apply(app, &settings.shortcuts, &settings.hidden_tabs);
    *app.state::<SettingsState>().0.lock().unwrap() = settings;
}

fn apply_autostart(app: &AppHandle, on: bool) {
    // Store build: the Run key would land in the package's private registry copy and do
    // nothing, so use the package's StartupTask (msix.rs, AppxManifest.xml).
    if crate::msix::packaged() {
        if let Err(e) = crate::msix::set_startup(on) {
            eprintln!("notchy: couldn't change start-with-Windows: {e}");
        }
        return;
    }
    let autolaunch = app.autolaunch();
    let is_on = autolaunch.is_enabled().unwrap_or(false);
    let result = match (on, is_on) {
        (true, false) => autolaunch.enable(),
        (false, true) => autolaunch.disable(),
        _ => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("notchy: couldn't change start-with-Windows: {e}");
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Settings {
    app.state::<SettingsState>().0.lock().unwrap().clone()
}

#[tauri::command]
pub fn set_settings(settings: Settings, app: AppHandle) -> Result<(), String> {
    apply_autostart(&app, settings.launch_at_startup);
    crate::claude_login::allow(settings.limits_ok);
    crate::hotkeys::apply(&app, &settings.shortcuts, &settings.hidden_tabs);
    if let Some(path) = file(&app) {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
        // Temp file + rename: a crash mid-write can't leave half a file (which would
        // make the next start fall back to the defaults).
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }
    *app.state::<SettingsState>().0.lock().unwrap() = settings.clone();
    let _ = app.emit("settings", settings);
    Ok(())
}

/// Open the settings window (or bring it to the front if it's already open).
pub fn open_window(app: &AppHandle) {
    // bring_to_front: otherwise Windows may leave it behind other apps ("taskbar only").
    if let Some(w) = app.get_webview_window("settings") {
        crate::guard::bring_to_front(&w);
        return;
    }
    if let Ok(w) = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("settings.html".into()))
        .title("Pipnotch Settings")
        .inner_size(780.0, 540.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .center()
        .always_on_top(true) // dropped again 1.5 s later by bring_to_front
        .build()
    {
        crate::guard::bring_to_front(&w);
    }
}
