//! Home tab "System" and "Battery" widgets: CPU %, RAM, network speed, battery.
//!
//! The page calls `sys_stats` about every 1.5 s, ONLY while the Home tab is open
//! (nothing runs in the background when you don't look at it).
//! CPU % and network speed are "since the last call", so the first call after a
//! long pause shows an average over that pause; the next one is live again.
//!
//! Also the small "app" commands the right-click menu on the notch uses:
//! `open_settings` and `quit_app`.

use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use sysinfo::{Networks, System};
use tauri::AppHandle;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Battery {
    /// 0..=100
    pub percent: u8,
    pub charging: bool,
    /// Plugged in (may be full and not charging).
    pub plugged: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct SysStats {
    /// Whole-PC CPU use, 0..=100.
    pub cpu: f32,
    pub ram_used: u64,
    pub ram_total: u64,
    /// Bytes per second, all network adapters together.
    pub down: u64,
    pub up: u64,
    /// None on desktops (no battery).
    pub battery: Option<Battery>,
}

struct Probe {
    sys: System,
    nets: Networks,
    at: Instant,
}

static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

// `async` = runs on a worker thread, not the main thread, so sysinfo's refresh (a few ms)
// can't make the notch's open animation stutter.
#[tauri::command]
pub async fn sys_stats() -> Result<SysStats, String> {
    let mut guard = PROBE.lock().unwrap();
    let first = guard.is_none();
    if first {
        *guard = Some(Probe {
            sys: System::new().map_err(|e| e.to_string())?,
            nets: Networks::new_with_refreshed_list().map_err(|e| e.to_string())?,
            at: Instant::now(),
        });
    }
    let p = guard.as_mut().unwrap();
    p.sys.refresh_cpu_usage();
    p.sys.refresh_memory();
    p.nets.refresh(true);
    let secs = p.at.elapsed().as_secs_f64().max(0.2);
    p.at = Instant::now();
    let (mut rx, mut tx) = (0u64, 0u64);
    for n in p.nets.values() {
        rx += n.received();
        tx += n.transmitted();
    }
    Ok(SysStats {
        // The very first CPU reading has nothing to compare with: report 0.
        cpu: if first { 0.0 } else { p.sys.global_cpu_usage().clamp(0.0, 100.0) },
        ram_used: p.sys.used_memory(),
        ram_total: p.sys.total_memory(),
        down: if first { 0 } else { (rx as f64 / secs) as u64 },
        up: if first { 0 } else { (tx as f64 / secs) as u64 },
        battery: battery(),
    })
}

/// Charging watcher: checks the power state every 2 s (one cheap call) and emits `power`
/// only when it changes (plug in/out, charging starts/stops, percent moves). The page
/// uses it for the bolt on the pill and the "Charging" pop-up.
/// Desktops without a battery: one `null` event at start, then nothing.
pub fn start_power_watch(app: AppHandle) {
    use tauri::Emitter;
    std::thread::spawn(move || {
        let mut last: Option<Option<Battery>> = None;
        loop {
            let now = battery();
            if last.as_ref() != Some(&now) {
                let _ = app.emit("power", &now);
                last = Some(now);
            }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
}

#[cfg(windows)]
fn battery() -> Option<Battery> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    // BatteryFlag 128 = "no system battery"; 255 = unknown. Percent 255 = unknown.
    if s.BatteryFlag == 128 || s.BatteryFlag == 255 || s.BatteryLifePercent > 100 {
        return None;
    }
    Some(Battery {
        percent: s.BatteryLifePercent,
        charging: s.BatteryFlag & 8 != 0,
        plugged: s.ACLineStatus == 1,
    })
}

#[cfg(not(windows))]
fn battery() -> Option<Battery> {
    // Linux (tests only): first battery in /sys/class/power_supply.
    let dir = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for e in dir.flatten() {
        let p = e.path();
        let kind = std::fs::read_to_string(p.join("type")).unwrap_or_default();
        if kind.trim() != "Battery" {
            continue;
        }
        let percent: u8 = std::fs::read_to_string(p.join("capacity")).ok()?.trim().parse().ok()?;
        let status = std::fs::read_to_string(p.join("status")).unwrap_or_default();
        let status = status.trim();
        return Some(Battery {
            percent: percent.min(100),
            charging: status == "Charging",
            plugged: status != "Discharging",
        });
    }
    None
}

/// Appends one timestamped line to %TEMP%\<file>, a small log the owner can send when
/// something doesn't work (album art, lyrics, Claude login). Never put secrets in it.
/// Starts over once the file passes 64 KB.
pub fn debug_log(file: &str, line: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join(file);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 65536) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {line}", crate::usage::now());
    }
}

/// A command that starts without flashing a black console window on Windows.
pub fn quiet_command(exe: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut cmd = std::process::Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

/// Right-click menu on the notch → "Settings".
/// `async` on purpose: building a window inside a sync command deadlocks on Windows.
#[tauri::command]
pub async fn open_settings(app: AppHandle) {
    crate::settings::open_window(&app);
}

/// Right-click menu on the notch → "Quit Pipnotch" (same as the tray's Quit).
#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_stats_are_sane() {
        // sys_stats is an async command: run it to completion here.
        let stats = || tauri::async_runtime::block_on(sys_stats()).unwrap();
        let a = stats();
        assert!(a.ram_total > 0 && a.ram_used <= a.ram_total);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let b = stats();
        assert!((0.0..=100.0).contains(&b.cpu));
    }
}
