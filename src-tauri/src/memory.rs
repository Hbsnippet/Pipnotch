//! Less memory while the notch is closed.
//!
//! Most of Pipnotch's memory is the Windows browser engine (WebView2) that draws the page.
//! Microsoft's own switch for "this view is not in use right now" is the memory target level:
//! Low lets the engine drop caches and give pages back to Windows, scripts keep running
//! (https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance).
//! main.js calls this 20 s after the notch closed (on) and the moment it opens (off).

#[tauri::command]
pub fn set_resting(on: bool, app: tauri::AppHandle) {
    #[cfg(windows)]
    {
        use tauri::Manager;
        if let Some(w) = app.get_webview_window("notch") {
            // Fails only on very old WebView2 versions: then nothing changes.
            let _ = w.with_webview(move |view| {
                let _ = unsafe { set_level(&view.controller(), on) };
            });
        }
    }
    #[cfg(not(windows))]
    let _ = (on, app);
}

#[cfg(windows)]
unsafe fn set_level(
    controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    low: bool,
) -> windows_core::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;
    let view: ICoreWebView2_19 = controller.CoreWebView2()?.cast()?;
    view.SetMemoryUsageTargetLevel(if low {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
    } else {
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
    })
}
