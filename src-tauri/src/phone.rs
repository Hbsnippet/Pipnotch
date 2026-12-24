//! Phone → PC drop (Phone tab).
//!
//! How it works, in plain words:
//! 1. When you open the Phone tab, Pipnotch starts a small web server on your
//!    home network (port 47822) and shows a QR code.
//! 2. The phone scans it and opens a web page in its browser (any phone,
//!    no app needed). There you pick photos/files or type some text.
//! 3. Files are saved to Downloads\Pipnotch on the PC; text is copied to the
//!    PC clipboard. The notch says what arrived.
//!
//! Safety: the address has a long random secret in it, made fresh every
//! time Pipnotch starts. Without it the server answers "not found". The phone
//! and the PC must be on the same Wi-Fi. Windows asks once whether Pipnotch may
//! use the network: allow it on "Private networks".

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{Read, Write};
use std::net::{IpAddr, UdpSocket};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Header, Method, Response, Server};

use crate::{clip, pdf};

pub const PORT: u16 = 47822;
/// Biggest single file we accept (4 GB).
const MAX_FILE: u64 = 4 * 1024 * 1024 * 1024;
/// Biggest text message (1 MB).
const MAX_TEXT: u64 = 1024 * 1024;

/// The secret in the address, set once the server runs.
#[derive(Default)]
pub struct PhoneState(OnceLock<String>);

#[derive(Clone, Serialize)]
pub struct Started {
    pub url: String,
    /// The QR code as an <svg> drawing.
    pub qr: String,
}

#[derive(Clone, Serialize)]
pub struct Received {
    /// "file" or "text"
    pub kind: String,
    pub name: String,
    pub detail: String,
    /// Full path of the saved file (empty for text).
    pub output: String,
}

/// Start the server (once) and give the page the QR code. The PC's network address is
/// looked up every time, so the QR code stays right after switching Wi-Fi.
#[tauri::command]
pub fn phone_start(app: AppHandle) -> Result<Started, String> {
    let ip = lan_ip().ok_or("Not connected to a network (Wi-Fi or cable)")?;
    let token = start_server(&app)?;
    let url = format!("http://{ip}:{PORT}/{token}/");
    let qr = qrcode::QrCode::new(url.as_bytes())
        .map_err(|e| e.to_string())?
        .render::<qrcode::render::svg::Color>()
        .quiet_zone(true)
        .dark_color(qrcode::render::svg::Color("#000"))
        .light_color(qrcode::render::svg::Color("#fff"))
        .build();
    Ok(Started { url, qr })
}

/// Start the web server the first time; returns the secret.
fn start_server(app: &AppHandle) -> Result<String, String> {
    let state = app.state::<PhoneState>();
    if let Some(t) = state.0.get() {
        return Ok(t.clone());
    }
    // Only one start at a time (the tab can ask twice quickly).
    static STARTING: Mutex<()> = Mutex::new(());
    let _guard = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(t) = state.0.get() {
        return Ok(t.clone());
    }
    let server = Server::http(("0.0.0.0", PORT))
        .map_err(|e| format!("Couldn't open port {PORT}: {e}"))?;
    let token = random_token();
    let handle = app.clone();
    let secret = token.clone();
    std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let (app, secret) = (handle.clone(), secret.clone());
            // One thread per request: a stalled upload (phone locked, left the Wi-Fi)
            // must not block everything else. (tiny_http has no read timeout.)
            std::thread::spawn(move || handle_request(&app, &secret, request));
        }
    });
    let _ = state.0.set(token.clone());
    Ok(token)
}

fn handle_request(app: &AppHandle, token: &str, mut req: tiny_http::Request) {
    let url = req.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    // Everything lives under "/<token>/". Anything else: not found.
    let Some(rest) = path.strip_prefix(&format!("/{token}/")) else {
        let _ = req.respond(Response::empty(404));
        return;
    };

    let reply = match (req.method(), rest) {
        (Method::Get, "") => {
            let header = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
            let _ = req.respond(Response::from_string(PAGE).with_header(header));
            return;
        }
        (Method::Post, "file") => {
            let name = query
                .split('&')
                .find_map(|kv| kv.strip_prefix("name="))
                .map(percent_decode)
                .unwrap_or_default();
            save_file(app, &name, req.body_length(), req.as_reader())
        }
        (Method::Post, "text") => {
            let mut text = String::new();
            match req.as_reader().take(MAX_TEXT).read_to_string(&mut text) {
                Ok(_) => receive_text(app, text),
                Err(_) => Err("Text must be plain UTF-8".into()),
            }
        }
        _ => {
            let _ = req.respond(Response::empty(404));
            return;
        }
    };

    let (code, body) = match reply {
        Ok(()) => (200, "ok".to_string()),
        Err(e) => (400, e),
    };
    let _ = req.respond(Response::from_string(body).with_status_code(code));
}

/// Stream the upload straight to disk (no big file in memory).
fn save_file(
    app: &AppHandle,
    name: &str,
    length: Option<usize>,
    body: &mut dyn Read,
) -> Result<(), String> {
    if length.map(|l| l as u64 > MAX_FILE).unwrap_or(false) {
        return Err("File is too big (4 GB max)".into());
    }
    // Downloads folder; if Windows can't tell us, use <home>\Downloads.
    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir().map(|h| h.join("Downloads")))
        .map_err(|e| e.to_string())?
        .join("Pipnotch");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let name = safe_name(name);
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() && e.len() <= 10 => (s.to_string(), e.to_string()),
        _ => (name.clone(), String::new()),
    };
    let path: PathBuf = pdf::unique_path(dir, &stem, "", &ext);

    let written = (|| -> std::io::Result<u64> {
        let mut file = std::fs::File::create(&path)?;
        let n = std::io::copy(&mut body.take(MAX_FILE), &mut file)?;
        file.flush()?;
        Ok(n)
    })();
    let size = match written {
        Ok(n) if length.map(|l| l as u64 == n).unwrap_or(true) => n,
        // Phone went away halfway (Wi-Fi drop, page closed): don't keep half a file.
        _ => {
            let _ = std::fs::remove_file(&path);
            return Err("Upload didn't finish".into());
        }
    };

    pdf::allow_reveal(app, &path);
    let saved_as = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let _ = app.emit(
        "phone-received",
        Received {
            kind: "file".into(),
            name: saved_as,
            detail: pdf::human_size(size),
            output: path.to_string_lossy().into_owned(),
        },
    );
    Ok(())
}

fn receive_text(app: &AppHandle, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("Nothing to send".into());
    }
    clip::write_text(&text)?;
    let first_line: String = text.lines().next().unwrap_or("").chars().take(60).collect();
    let _ = app.emit(
        "phone-received",
        Received {
            kind: "text".into(),
            name: first_line,
            detail: "copied to clipboard".into(),
            output: String::new(),
        },
    );
    Ok(())
}

/// The PC's address on the home network. Asking the system which address it
/// would use to reach the internet sends no data (UDP "connect" is local).
fn lan_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.1.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then_some(ip)
}

/// 32 random hex characters. RandomState is seeded by the system's random
/// generator, so this needs no extra library.
fn random_token() -> String {
    (0..2u64)
        .map(|i| {
            let mut h = RandomState::new().build_hasher();
            h.write_u64(i);
            format!("{:016x}", h.finish())
        })
        .collect()
}

/// Keep only a plain file name that Windows accepts (no folders, no `..`).
fn safe_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let clean: String = base
        .chars()
        .filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c))
        .take(120)
        .collect();
    let clean = clean.trim().trim_matches('.').trim().to_string();
    // Names Windows reserves for devices.
    let upper = clean.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((upper.starts_with("COM") || upper.starts_with("LPT")) && upper.len() == 4);
    if clean.is_empty() || reserved {
        "from-phone".into()
    } else {
        clean
    }
}

/// "My%20photo.jpg" -> "My photo.jpg"
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The page the phone sees. Plain HTML + JS; it sends each file as the raw
/// request body (simple for the server) and shows progress.
const PAGE: &str = include_str!("phone.html");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_safe() {
        assert_eq!(safe_name("../../evil.exe"), "evil.exe");
        assert_eq!(safe_name("C:\\Windows\\x.dll"), "x.dll");
        assert_eq!(safe_name("a<b>c?.jpg"), "abc.jpg");
        assert_eq!(safe_name(".."), "from-phone");
        assert_eq!(safe_name("CON.txt"), "from-phone");
        assert_eq!(safe_name("IMG_2041.HEIC"), "IMG_2041.HEIC");
    }

    #[test]
    fn decodes_names() {
        assert_eq!(percent_decode("My%20photo.jpg"), "My photo.jpg");
        assert_eq!(percent_decode("%E2%9C%93.txt"), "✓.txt");
        assert_eq!(percent_decode("bad%2"), "bad%2");
    }

    #[test]
    fn tokens_are_random() {
        let (a, b) = (random_token(), random_token());
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }
}
