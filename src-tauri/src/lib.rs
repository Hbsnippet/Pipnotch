mod approvals;
mod hover;
mod media;
mod pdf;

use std::sync::Arc;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{LogicalPosition, Manager};

/// Size of the (mostly invisible) notch window, in logical pixels.
/// It has to fit the biggest expanded panel.
pub const WIN_W: f64 = 560.0;
pub const WIN_H: f64 = 260.0;

pub fn run() {
    tauri::Builder::default()
        .manage(Arc::new(hover::HoverState::default()))
        .manage(media::MediaCache::default())
        .manage(approvals::Approvals::default())
        .manage(pdf::Outputs::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            hover::set_hit_rect,
            hover::set_pinned,
            media::get_media,
            media::media_control,
            approvals::resolve_approval,
            pdf::pdf_pick,
            pdf::pdf_run,
            pdf::pdf_reveal,
        ])
        .setup(|app| {
            let window = app.get_webview_window("notch").expect("notch window");

            // Put the window at the top-center of the main screen.
            if let Some(monitor) = window.primary_monitor()? {
                let scale = monitor.scale_factor();
                let pos = monitor.position().to_logical::<f64>(scale);
                let size = monitor.size().to_logical::<f64>(scale);
                let x = pos.x + (size.width - WIN_W) / 2.0;
                window.set_position(LogicalPosition::new(x, pos.y))?;
            }
            window.show()?;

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
            hover::start(handle.clone(), window, hover_state);
            media::start(handle.clone());
            approvals::start(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running notchy");
}
