// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `notchy.exe --notchy-statusline` = Claude Code asking for its status line text.
    // Handle it before any window starts (and before the single-instance check, which
    // would otherwise open Settings in the running Notchy). See statusline.rs.
    if std::env::args().nth(1).as_deref() == Some(notchy_lib::STATUSLINE_FLAG) {
        notchy_lib::run_statusline();
        return;
    }
    notchy_lib::run()
}
