mod agent_setup;
mod msix;
mod antigravity_hooks;
mod audio_level;
mod hotkeys;
mod agents;
mod mcp;
mod reply;
mod question;
mod approvals;
mod claude_hooks;
mod codex_hooks;
mod codex_setup;
mod claude_desktop;
mod claude_connect;
mod cli_login;
mod claude_login;
mod codex_login;
mod clip;
mod guard;
mod hover;
mod lyrics;
mod media;
mod memory;
mod artwork;
mod pdf;
mod phone;
mod settings;
mod shot;
mod system;
mod shortcuts;
mod usage;

use std::sync::Arc;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::Manager;

/// Size of the (mostly invisible) notch window, in logical pixels.
/// It has to fit the biggest expanded panel.
pub const WIN_W: f64 = 560.0;
pub const WIN_H: f64 = 260.0;

/// Command-line modes that do a small job and exit instead of starting the app
/// (`--agy-hook`, `--agy-unhook`: see antigravity_hooks.rs). None = start normally.
pub fn cli_mode() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == claude_hooks::WAKE_ARG) {
        return Some(reply::wake_cli()); // Claude's background Stop hook (reply.rs)
    }
    if args.get(1).is_some_and(|a| a == mcp::STDIO_ARG) {
        return Some(mcp::stdio_cli()); // the Claude chat app's MCP bridge (mcp.rs)
    }
    antigravity_hooks::cli(&args)
}

pub fn run() {
    tauri::Builder::default()
        // Only one Pipnotch at a time (no second notch).
        // Starting it again opens Settings instead, so you can find it.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            settings::open_window(app);
        }))
        // Adds/removes Pipnotch from the Windows startup list.
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .manage(guard::Ready::default())
        .manage(settings::SettingsState::default())
        .manage(Arc::new(hover::HoverState::default()))
        .manage(media::MediaCache::default())
        .manage(approvals::Approvals::default())
        .manage(pdf::Outputs::default())
        .manage(clip::ClipHistory::default())
        .manage(phone::PhoneState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(hotkeys::plugin())
        .manage(hotkeys::Failed::default())
        .invoke_handler(tauri::generate_handler![
            hover::set_hit_rect,
            hover::set_pinned,
            media::get_media,
            artwork::cover_search,
            media::media_control,
            media::media_seek,
            approvals::resolve_approval,
            agents::agents_list,
            agents::agent_dismiss,
            agents::agent_reveal,
            reply::agent_send,
            reply::agent_answer,
            question::agent_quiz,
            reply::agent_drafting,
            mcp::mcp_status,
            mcp::mcp_set,
            agent_setup::agent_hooks_status,
            agent_setup::agent_hooks_set,
            agent_setup::agents_intro,
            agent_setup::agents_answer,
            codex_setup::codex_trust_open,
            codex_setup::codex_cli_download,
            guard::ready,
            guard::set_typing,
            settings::get_settings,
            settings::set_settings,
            hotkeys::hotkey_status,
            pdf::pdf_pick,
            pdf::pdf_run,
            pdf::pdf_reveal,
            clip::clip_list,
            clip::clip_copy,
            clip::clip_forget,
            clip::clip_edit,
            clip::clip_park,
            clip::clip_drag,
            shot::screenshot_full,
            shot::screenshot_snip,
            phone::phone_start,
            usage::usage_read,
            system::sys_stats,
            shortcuts::connection,
            shortcuts::set_radio,
            shortcuts::recent_apps,
            shortcuts::switch_app,
            shortcuts::connection_settings,
            system::open_settings,
            system::quit_app,
            claude_connect::claude_connect,
            claude_connect::claude_connect_window,
            codex_setup::codex_offer,
            codex_setup::codex_download,
            codex_login::codex_connect,
            audio_level::set_level_watch,
            memory::set_resting,
            lyrics::lyrics_get,
        ])
        .setup(|app| {
            settings::load(app.handle());
            // Once the user said yes ("Connect your AI agents?", agent_setup.rs): add our hooks
            // to Claude Code's settings, Codex CLI and Antigravity (only if installed;
            // Antigravity runs our own exe as the hook). Before that: nothing is touched.
            // Settings → Agents → "AI agents" can switch each one off.
            let handle = app.handle().clone();
            std::thread::spawn(move || agent_setup::at_startup(&handle));
            // Real Claude % ready before the usage tab is ever opened (retries while
            // Wi-Fi is still connecting after Windows sign-in).
            let handle = app.handle().clone();
            std::thread::spawn(move || claude_login::at_startup(&handle));
            let window = app.get_webview_window("notch").expect("notch window");

            // Top-center of the main screen. The page calls `ready` to show it.
            if let Some(pos) = guard::target_position(&window) {
                window.set_position(pos)?;
            }
            guard::setup_window(&window);

            // Tray icon (the notch has no taskbar button): Settings and Quit.
            let open_settings = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Pipnotch", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_settings, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Pipnotch")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "settings" => settings::open_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            let handle = app.handle().clone();
            let hover_state = app.state::<Arc<hover::HoverState>>().inner().clone();
            hover::start(handle.clone(), window.clone(), hover_state);
            guard::start(handle.clone(), window);
            media::start(handle.clone());
            audio_level::start(handle.clone());
            clip::start(handle.clone());
            system::start_power_watch(handle.clone());
            // Testing aid: NOTCHY_PHONE_START=1 starts the phone receiver at
            // launch and prints its address (no clicking needed).
            if std::env::var_os("NOTCHY_PHONE_START").is_some() {
                match phone::phone_start(handle.clone()) {
                    Ok(s) => eprintln!("notchy: phone url {}", s.url),
                    Err(e) => eprintln!("notchy: phone failed: {e}"),
                }
            }
            approvals::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running notchy");
}
