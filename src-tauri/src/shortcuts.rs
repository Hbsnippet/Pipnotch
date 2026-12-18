//! Home shortcuts. Read on demand only. Never collect document or browser titles.
#[derive(serde::Serialize)]
pub struct RecentApp {
    pid: u32,
    name: String,
    icon: Option<String>,
    #[serde(skip)]
    #[cfg(windows)]
    path: String,
}

#[derive(serde::Serialize)]
pub struct Connection {
    active: bool,
    label: String,
}

#[tauri::command]
pub async fn connection(kind: String) -> Result<Connection, String> {
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || platform::connection(&kind))
            .await
            .map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))]
    Err(format!("{kind} requires Windows"))
}

#[tauri::command]
pub fn connection_settings(kind: String) -> Result<(), String> {
    let uri = match kind.as_str() {
        "wifi" => "ms-settings:network-wifi",
        "bluetooth" => "ms-settings:bluetooth",
        _ => return Err("Unknown setting".into()),
    };
    std::process::Command::new("explorer.exe")
        .arg(uri)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
pub use platform::remember_foreground;

#[tauri::command]
pub async fn recent_apps() -> Result<Vec<RecentApp>, String> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(platform::apps)
        .await
        .map_err(|e| e.to_string());
    #[cfg(not(windows))]
    Ok(Vec::new())
}

#[tauri::command]
pub fn switch_app(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    return platform::activate(pid);
    #[cfg(not(windows))]
    Err(format!("Cannot activate {pid} here"))
}

#[cfg(windows)]
mod platform {
    use super::{Connection, RecentApp};
    use windows::core::{BOOL, PWSTR};
    use windows::Devices::{
        Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice},
        Enumeration::DeviceInformation,
        Radios::{Radio, RadioKind, RadioState},
    };
    use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation};
    use windows::Win32::{
        Foundation::{CloseHandle, HWND, LPARAM},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        System::Threading::*,
        UI::WindowsAndMessaging::*,
    };

    fn wifi() -> windows::core::Result<Option<String>> {
        for profile in NetworkInformation::GetConnectionProfiles()? {
            if profile.IsWlanConnectionProfile()?
                && profile.GetNetworkConnectivityLevel()? != NetworkConnectivityLevel::None
            {
                let ssid = profile
                    .WlanConnectionProfileDetails()
                    .and_then(|details| details.GetConnectedSsid())
                    .unwrap_or_default();
                return Ok(Some(if ssid.is_empty() {
                    "Connected".into()
                } else {
                    ssid.to_string()
                }));
            }
        }
        Ok(None)
    }

    fn bluetooth() -> windows::core::Result<Option<String>> {
        let status = BluetoothConnectionStatus::Connected;
        let mut names = Vec::new();
        for selector in [
            BluetoothDevice::GetDeviceSelectorFromConnectionStatus(status),
            BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(status),
        ] {
            let devices = selector
                .and_then(|s| DeviceInformation::FindAllAsyncAqsFilter(&s))
                .and_then(|op| op.get());
            let Ok(devices) = devices else { continue };
            for device in devices {
                let name = device.Name().unwrap_or_default().to_string();
                if !name.is_empty() && !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        Ok((!names.is_empty()).then(|| names.join(", ")))
    }

    pub fn connection(kind: &str) -> Result<Connection, String> {
        let (radio_kind, result) = match kind {
            "wifi" => (RadioKind::WiFi, wifi()),
            "bluetooth" => (RadioKind::Bluetooth, bluetooth()),
            _ => return Err("Unknown radio".into()),
        };
        if let Ok(Some(label)) = result {
            return Ok(Connection {
                active: true,
                label,
            });
        }
        let radios = Radio::GetRadiosAsync()
            .and_then(|op| op.get())
            .map_err(|e| e.to_string())?;
        for radio in radios {
            if radio.Kind().ok() == Some(radio_kind) {
                let label = match radio.State() {
                    Ok(RadioState::Off) => "Off",
                    Ok(RadioState::On) if result.is_err() || kind == "bluetooth" => "On",
                    Ok(RadioState::On) => "Disconnected",
                    _ => "Unavailable",
                };
                return Ok(Connection {
                    active: false,
                    label: label.into(),
                });
            }
        }
        Err("Unavailable".into())
    }

    use std::sync::Mutex;

    // Only keep handles in memory. A closed window can no longer appear,
    // and we never need to persist the user's app history.
    static RECENT: Mutex<Vec<isize>> = Mutex::new(Vec::new());

    pub fn remember_foreground() {
        let handle = unsafe { GetForegroundWindow() }.0 as isize;
        if handle == 0 {
            return;
        }
        let mut recent = RECENT.lock().unwrap();
        if recent.first() != Some(&handle) {
            recent.retain(|h| *h != handle);
            recent.insert(0, handle);
            recent.truncate(24);
        }
    }

    fn icon(path: &str) -> windows::core::Result<Option<String>> {
        use base64::Engine;
        use windows::Storage::{FileProperties::ThumbnailMode, StorageFile, Streams::DataReader};
        let file = StorageFile::GetFileFromPathAsync(&path.into())?.get()?;
        let thumb = file
            .GetThumbnailAsyncOverloadDefaultOptions(ThumbnailMode::SingleItem, 48)?
            .get()?;
        let size = thumb.Size()?;
        if size == 0 || size > 128 * 1024 {
            return Ok(None);
        }
        let reader = DataReader::CreateDataReader(&thumb.GetInputStreamAt(0)?)?;
        let count = reader.LoadAsync(size as u32)?.get()?;
        let mut bytes = vec![0; count as usize];
        reader.ReadBytes(&mut bytes)?;
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        Ok(Some(format!("data:{};base64,{data}", thumb.ContentType()?)))
    }

    pub fn apps() -> Vec<RecentApp> {
        // Only keep icons for the current row. A missing thumbnail falls back
        // to the app initials in the webview.
        static ICONS: Mutex<Vec<(String, Option<String>)>> = Mutex::new(Vec::new());
        let mut cache = ICONS.lock().unwrap();
        let mut apps = Vec::new();
        for (mut app, _) in windows() {
            app.icon = cache
                .iter()
                .find(|(path, _)| path == &app.path)
                .map(|(_, image)| image.clone())
                .unwrap_or_else(|| icon(&app.path).ok().flatten());
            apps.push(app);
        }
        *cache = apps
            .iter()
            .map(|a| (a.path.clone(), a.icon.clone()))
            .collect();
        apps
    }

    type Entries = Vec<(RecentApp, HWND)>;

    // EnumWindows walks the desktop in stacking order. Keep the frontmost
    // window per executable, including minimized windows.
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let entries = &mut *(data.0 as *mut Entries);
        if entries.len() >= 4 {
            return BOOL(0);
        }
        if !IsWindowVisible(hwnd).as_bool()
            || GetWindowTextLengthW(hwnd) == 0
            || GetWindow(hwnd, GW_OWNER).is_ok()
            || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
        {
            return BOOL(1);
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4);
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if cloaked != 0 || pid == std::process::id() {
            return BOOL(1);
        }
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return BOOL(1);
        };
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(process);
        if read.is_ok() {
            let path = String::from_utf16_lossy(&path[..len as usize]);
            if let Some(stem) = std::path::Path::new(&path).file_stem() {
                let name = stem.to_string_lossy().into_owned();
                if !entries
                    .iter()
                    .any(|(a, _)| a.name.eq_ignore_ascii_case(&name))
                {
                    entries.push((
                        RecentApp {
                            pid,
                            name,
                            path,
                            icon: None,
                        },
                        hwnd,
                    ));
                }
            }
        }
        BOOL(1)
    }

    fn windows() -> Entries {
        let mut entries = Entries::new();
        // Synchronous callback. Nothing retains the pointer after enumeration.
        unsafe {
            let data = LPARAM(&mut entries as *mut Entries as isize);
            for handle in RECENT.lock().unwrap().clone() {
                if !visit(HWND(handle as _), data).as_bool() {
                    break;
                }
            }
            // Fill in the row just after startup, before four switches.
            if entries.len() < 4 {
                let _ = EnumWindows(Some(visit), data);
            }
        }
        entries
    }

    pub fn activate(pid: u32) -> Result<(), String> {
        let (_, hwnd) = windows()
            .into_iter()
            .find(|(app, _)| app.pid == pid)
            .ok_or("App no longer available")?;
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindowAsync(hwnd, SW_RESTORE);
            }
            if SetForegroundWindow(hwnd).as_bool() {
                return Ok(());
            }
        }
        Err("Windows couldn’t switch apps".into())
    }
}
