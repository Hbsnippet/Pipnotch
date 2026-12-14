mod approvals;
mod guard;
mod hover;
mod media;

use std::sync::Arc;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::Manager;

/// Size of the (mostly invisible) notch window, in logical pixels.
/// It has to fit the biggest expanded panel.
pub const WIN_W: f64 = 560.0;
pub const WIN_H: f64 = 260.0;

pub fn run() {
    tauri::Builder::default()
        // Starting Notchy again while it runs does nothing (no second notch).
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .manage(guard::Ready::default())
        .manage(Arc::new(hover::HoverState::default()))
        .manage(media::MediaCache::default())
        .manage(approvals::Approvals::default())
        .invoke_handler(tauri::generate_handler![
            hover::set_hit_rect,
            hover::set_pinned,
            media::get_media,
            media::media_control,
            approvals::resolve_approval,
            guard::ready,
        ])
        .setup(|app| {
            let window = app.get_webview_window("notch").expect("notch window");

            // Top-center of the main screen. The page calls `ready` to show it.
            if let Some(pos) = guard::target_position(&window) {
                window.set_position(pos)?;
            }
            guard::setup_window(&window);

            // Tray icon, so you can quit (the notch has no taskbar button).
            let quit = MenuItem::with_id(app, "quit", "Quit Notchy", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Notchy")
                .menu(&menu)
                .on_menu_event(|app, event| {
                    if event.id() == "quit" {
                        app.exit(0);
                    }
                })
                .build(app)?;

            let handle = app.handle().clone();
            let hover_state = app.state::<Arc<hover::HoverState>>().inner().clone();
            hover::start(handle.clone(), window.clone(), hover_state);
            guard::start(handle.clone(), window);
            media::start(handle.clone());
            approvals::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running notchy");
}
