//! Session-only clipboard and file shelf. Only thumbnails cross the webview boundary.
use crate::settings::SettingsState;
use base64::Engine;
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Serialize, Default)]
pub struct ClipItem {
    id: u64,
    text: String,
    path: Option<PathBuf>,
    preview: Option<String>,
    pinned: bool,
    category: String,
    parked: bool,
    #[serde(skip)]
    pixels: Option<Arc<image::RgbaImage>>,
}

impl ClipItem {
    fn file(path: PathBuf, parked: bool) -> Self {
        let text = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        Self {
            text,
            path: Some(path),
            parked,
            ..Self::default()
        }
    }
    fn picture(data: arboard::ImageData<'_>) -> Option<Self> {
        if data.bytes.len() > 48 * 1024 * 1024 {
            return None;
        }
        let pixels =
            image::RgbaImage::from_raw(data.width as _, data.height as _, data.bytes.into_owned())?;
        let scale = (240.0 / data.width as f64)
            .min(120.0 / data.height as f64)
            .min(1.0);
        let thumb = image::DynamicImage::ImageRgba8(image::imageops::thumbnail(
            &pixels,
            (data.width as f64 * scale).round().max(1.) as u32,
            (data.height as f64 * scale).round().max(1.) as u32,
        ));
        let mut png = std::io::Cursor::new(Vec::new());
        thumb.write_to(&mut png, image::ImageFormat::Png).ok()?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
        // Keep the original for lossless copy.
        Some(Self {
            text: format!("{} × {}", data.width, data.height),
            preview: Some(format!("data:image/png;base64,{encoded}")),
            pixels: Some(Arc::new(pixels)),
            ..Self::default()
        })
    }
}

#[derive(Default)]
pub struct ClipHistory(Mutex<Vec<ClipItem>>);

fn insert(items: &mut Vec<ClipItem>, mut item: ClipItem) -> bool {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    if let Some(pos) = items
        .iter()
        .position(|i| i.path == item.path && i.text == item.text && i.pixels == item.pixels)
    {
        item.parked |= items[pos].parked;
        if pos == 0 && items[pos].parked == item.parked {
            return false;
        }
        item = ClipItem {
            parked: item.parked,
            ..items.remove(pos)
        };
    } else {
        item.id = NEXT.fetch_add(1, Ordering::Relaxed);
    }
    items.insert(0, item);
    // Never silently evict a pin. Reject a new entry if pins fill the budget.
    while items.len() > 40
        || items
            .iter()
            .filter_map(|i| i.pixels.as_ref())
            .map(|p| p.as_raw().len())
            .sum::<usize>()
            > 96 * 1024 * 1024
    {
        let images_only = items.len() <= 40;
        let Some(pos) = items
            .iter()
            .rposition(|i| !i.pinned && (!images_only || i.pixels.is_some()))
        else {
            break;
        };
        items.remove(pos);
        if pos == 0 {
            return false;
        }
    }
    true
}

fn publish(app: &AppHandle, items: &[ClipItem]) {
    let _ = app.emit_to("notch", "clipboard", items);
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last = None;
        loop {
            std::thread::sleep(Duration::from_millis(600));
            let history = app.state::<ClipHistory>();
            let seq = sys::sequence();
            if !app
                .state::<SettingsState>()
                .0
                .lock()
                .unwrap()
                .clipboard_history
            {
                let mut items = history.0.lock().unwrap();
                let len = items.len();
                items.retain(|i| i.parked);
                if len != items.len() {
                    publish(&app, &items);
                }
                last = seq;
                continue;
            }
            if seq.is_some() && seq == last {
                continue;
            }
            last = seq;
            if sys::is_private() {
                continue;
            }
            let Ok(mut cb) = arboard::Clipboard::new() else {
                last = None;
                continue;
            };
            let mut incoming = Vec::new();
            if let Ok(paths) = cb.get().file_list() {
                incoming.extend(paths.into_iter().take(40).map(|p| ClipItem::file(p, false)));
            } else if let Ok(text) = cb.get_text() {
                if !text.trim().is_empty() && text.chars().count() <= 20000 {
                    incoming.push(ClipItem {
                        text,
                        ..Default::default()
                    });
                }
            } else if let Ok(data) = cb.get_image() {
                drop(cb);
                incoming.extend(ClipItem::picture(data));
            }
            if seq != sys::sequence() || sys::is_private() {
                continue;
            }
            let mut items = history.0.lock().unwrap();
            let mut changed = false;
            for i in incoming.into_iter().rev() {
                changed |= insert(&mut items, i);
            }
            if changed {
                publish(&app, &items);
            }
        }
    });
}

/// Put text on the clipboard (used by the Clip tab and by phone uploads).
pub fn write_text(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text.to_owned()).map_err(|e| e.to_string())
}

/// Put a picture on the clipboard (screenshots). `rgba` is width*height*4 bytes.
pub fn write_image(width: usize, height: usize, rgba: Vec<u8>) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_image(arboard::ImageData {
        width,
        height,
        bytes: rgba.into(),
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clip_list(app: AppHandle) -> Vec<ClipItem> {
    app.state::<ClipHistory>().0.lock().unwrap().clone()
}

#[tauri::command]
pub fn clip_park(app: AppHandle, paths: Vec<PathBuf>) -> Result<(), String> {
    let history = app.state::<ClipHistory>();
    let mut items = history.0.lock().unwrap();
    let mut next = items.clone();
    if paths.is_empty() || paths.len() > 40 || paths.iter().any(|p| !p.is_absolute()) {
        return Err("Drop up to 40 local files".into());
    }
    for p in paths.iter().rev() {
        insert(&mut next, ClipItem::file(p.clone(), true));
    }
    if paths
        .iter()
        .any(|p| !next.iter().any(|i| i.path.as_ref() == Some(p) && i.parked))
    {
        return Err("Unpin some items to make space".into());
    }
    *items = next;
    publish(&app, &items);
    Ok(())
}

#[tauri::command]
pub fn clip_edit(app: AppHandle, id: u64, action: String) -> Result<(), String> {
    let history = app.state::<ClipHistory>();
    let mut items = history.0.lock().unwrap();
    let item = items
        .iter_mut()
        .find(|i| i.id == id)
        .ok_or("Item expired")?;
    match action.as_str() {
        "pin" => item.pinned = !item.pinned,
        "" | "Work" | "Ideas" | "Email" | "Private" => item.category = action,
        _ => return Err("Unknown category".into()),
    }
    publish(&app, &items);
    Ok(())
}

#[tauri::command]
pub fn clip_forget(id: Option<u64>, app: AppHandle) {
    let history = app.state::<ClipHistory>();
    let mut items = history.0.lock().unwrap();
    items.retain(|i| id.map_or(i.pinned, |id| i.id != id));
    publish(&app, &items);
}

fn entry(app: &AppHandle, id: u64) -> Result<ClipItem, String> {
    app.state::<ClipHistory>()
        .0
        .lock()
        .unwrap()
        .iter()
        .find(|i| i.id == id)
        .cloned()
        .ok_or("Item expired".into())
}

#[tauri::command]
pub async fn clip_copy(id: u64, app: AppHandle) -> Result<(), String> {
    let item = entry(&app, id)?;
    if let Some(path) = item.path {
        if !path.exists() {
            return Err("Original file unavailable".into());
        }
        arboard::Clipboard::new()
            .and_then(|mut cb| cb.set().file_list(&[path]))
            .map_err(|e| e.to_string())
    } else if let Some(p) = item.pixels {
        write_image(p.width() as _, p.height() as _, p.as_raw().clone())
    } else {
        write_text(&item.text)
    }
}

// OLE starts on the window thread. Only the shelf id comes from the drag gesture.
#[tauri::command]
pub fn clip_drag(id: u64, window: tauri::WebviewWindow) -> Result<(), String> {
    let path = entry(window.app_handle(), id)?.path.ok_or("Drag a file")?;
    #[cfg(windows)]
    return drag::start_drag(
        &window,
        drag::DragItem::Files(vec![path]),
        drag::Image::Raw(include_bytes!("../icons/32x32.png").to_vec()),
        |_, _| {},
        drag::Options::default(),
    )
    .map_err(|e| e.to_string());
    #[cfg(not(windows))]
    Err(format!("Windows required for {}", path.display()))
}

#[cfg(windows)]
mod sys {
    use windows::core::w;
    use windows::Win32::System::DataExchange::{
        GetClipboardSequenceNumber, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };

    /// Goes up by one every time anything is copied. Cheap: no clipboard lock.
    pub fn sequence() -> Option<u32> {
        Some(unsafe { GetClipboardSequenceNumber() })
    }

    /// Password managers (KeePass, 1Password, ...) add one of these markers
    /// to say "don't keep this in a clipboard history".
    pub fn is_private() -> bool {
        unsafe {
            [
                RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")),
                RegisterClipboardFormatW(w!("Clipboard Viewer Ignore")),
            ]
            .into_iter()
            .any(|f| f != 0 && IsClipboardFormatAvailable(f).is_ok())
        }
    }
}

#[cfg(not(windows))]
mod sys {
    /// No cheap change counter here: read the text each time (dev builds only).
    pub fn sequence() -> Option<u32> {
        None
    }
    pub fn is_private() -> bool {
        false
    }
}
