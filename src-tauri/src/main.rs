// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Antigravity hook mode etc.: answer and exit before any window or tray exists.
    if let Some(code) = notchy_lib::cli_mode() {
        std::process::exit(code);
    }
    notchy_lib::run()
}
