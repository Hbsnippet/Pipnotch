//! Reads the login of the Claude DESKTOP app on Windows, so the AI usage tab can
//! show the REAL plan % (same numbers as claude.ai → Settings → Usage) for people
//! who never installed terminal Claude Code.
//!
//! The desktop app is a Chromium (Electron) app. It keeps the claude.ai login in a
//! cookie called `sessionKey`, stored in its cookie database:
//!   %APPDATA%\Claude\Network\Cookies   (SQLite, older builds: %APPDATA%\Claude\Cookies)
//! The cookie value is encrypted (AES-256-GCM, "v10" + 12-byte nonce + data + tag).
//! The AES key is in %APPDATA%\Claude\Local State → os_crypt.encrypted_key
//! (base64, starts with "DPAPI", locked to this Windows user with DPAPI).
//! Standard Chromium layout; this is how other usage-meter apps do it too.
//!
//! Safety:
//! - Read only. We copy the cookie file to %TEMP% first (the app may hold it open),
//!   read it, and delete the copy right away.
//! - Only the `sessionKey` for claude.ai is read, kept in MEMORY only, and sent only
//!   to claude.ai itself (claude_login.rs). It's never written anywhere.
//! - DPAPI only works for the same Windows user, so nothing here works for anyone else.

use std::sync::Mutex;

/// Why we couldn't get the desktop login (shown as a hint in the usage tab).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Miss {
    NotInstalled, // no Claude desktop app data on this PC
    Locked,       // the app holds its cookie file locked: try again later / after it closes
    NoLogin,      // app found, but not logged in (or format changed)
}

static CACHE: Mutex<Option<String>> = Mutex::new(None);

/// The claude.ai session key: from memory, then the one you saved with "Connect Claude"
/// (claude_connect.rs), then the Claude desktop app's own cookie file.
pub fn session_key() -> Result<String, Miss> {
    if let Some(k) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return Ok(k);
    }
    if let Some(k) = load_saved() {
        *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(k.clone());
        return Ok(k);
    }
    let k = read()?;
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(k.clone());
    Ok(k)
}

/// Keep a session key the user signed in for ("Connect Claude"), in memory and on disk
/// (DPAPI-encrypted, only this Windows user can read it), so it survives a restart.
pub fn set_session(key: String) {
    save(&key);
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(key);
}

/// The last key claude.ai turned down. The sign-in window still holds that old, dead
/// cookie when you click "Reconnect"; without this, Notchy grabbed it in 2 s, closed the
/// window and failed again (owner's "white window popped up again" bug).
static REJECTED: Mutex<Option<String>> = Mutex::new(None);

pub fn was_rejected(key: &str) -> bool {
    REJECTED.lock().unwrap_or_else(|e| e.into_inner()).as_deref() == Some(key)
}

/// claude.ai said the key is no good any more (logged out): drop it and read fresh next time.
pub fn forget() {
    let old = CACHE.lock().unwrap_or_else(|e| e.into_inner()).take();
    if old.is_some() {
        *REJECTED.lock().unwrap_or_else(|e| e.into_inner()) = old;
    }
    if let Some(p) = saved_path() {
        let _ = std::fs::remove_file(p);
    }
}

/// %APPDATA%\dev.notchy.app\claude_session.bin (the saved "Connect Claude" login).
fn saved_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA").or_else(|| std::env::var_os("HOME"))?;
    Some(std::path::PathBuf::from(base).join("dev.notchy.app").join("claude_session.bin"))
}

fn save(key: &str) {
    let Some(path) = saved_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let bytes = protect(key.as_bytes());
    let _ = std::fs::write(path, bytes);
}

fn load_saved() -> Option<String> {
    let raw = std::fs::read(saved_path()?).ok()?;
    let plain = unprotect(&raw)?;
    let s = String::from_utf8(plain).ok()?;
    s.starts_with("sk-ant-").then_some(s)
}

#[cfg(windows)]
fn protect(data: &[u8]) -> Vec<u8> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CRYPT_INTEGER_BLOB};
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if CryptProtectData(&input, None, None, None, None, 0, &mut out).is_err() {
            return Vec::new();
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        bytes
    }
}

#[cfg(windows)]
fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    dpapi_decrypt(data)
}

#[cfg(not(windows))]
fn protect(data: &[u8]) -> Vec<u8> {
    data.to_vec()
}
#[cfg(not(windows))]
fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    Some(data.to_vec())
}

/// Writes one line to %TEMP%\notchy-claude-debug.txt so the owner can tell us which
/// step failed. NEVER contains a key or token: only paths, counts and status codes.
pub fn note(line: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("notchy-claude-debug.txt");
    // Keep it small: start over once it passes 64 KB.
    if std::fs::metadata(&path).map(|m| m.len() > 65536).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {line}", crate::usage::now());
    }
}

/// Decrypts one Chromium cookie value with the AES key. Newer Chromium puts a
/// 32-byte hash of the site in front of the real value, so we look for where the
/// key itself ("sk-ant-...") starts instead of trusting a fixed offset.
pub fn decrypt_cookie(key: &[u8], blob: &[u8]) -> Option<String> {
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};
    if blob.len() < 3 + 12 + 16 || !(blob.starts_with(b"v10") || blob.starts_with(b"v11")) {
        return None;
    }
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    let plain = cipher.decrypt(Nonce::from_slice(&blob[3..15]), &blob[15..]).ok()?;
    let at = plain.windows(7).position(|w| w == b"sk-ant-")?;
    let s = std::str::from_utf8(&plain[at..]).ok()?;
    // Session keys are plain ASCII: letters, digits, '-' and '_'.
    let s: String = s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    (s.len() > 20).then_some(s)
}

#[cfg(not(windows))]
fn read() -> Result<String, Miss> {
    Err(Miss::NotInstalled) // the desktop-app reader is Windows-only
}

#[cfg(windows)]
fn read() -> Result<String, Miss> {
    use std::path::PathBuf;
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(a) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(a).join("Claude"));
    }
    // Microsoft Store install: the app's data is redirected into its package folder.
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        if let Ok(rd) = std::fs::read_dir(PathBuf::from(l).join("Packages")) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().to_lowercase().contains("claude") {
                    dirs.push(e.path().join("LocalCache").join("Roaming").join("Claude"));
                }
            }
        }
    }
    note("--- looking for the Claude desktop app login");
    let mut best = Miss::NotInstalled;
    for dir in dirs {
        let state = dir.join("Local State");
        if !state.is_file() {
            continue;
        }
        best = Miss::NoLogin;
        note(&format!("found app data: {}", dir.display()));
        // No key is fine: the cookies may not be encrypted at all.
        let key = aes_key(&state);
        if key.is_none() {
            note("no usable os_crypt key in Local State");
        }
        for db in [dir.join("Network").join("Cookies"), dir.join("Cookies")] {
            if !db.is_file() {
                continue;
            }
            match from_db(&db, key.as_deref()) {
                Ok(k) => return Ok(k),
                Err(Miss::Locked) => best = Miss::Locked,
                Err(_) => {}
            }
        }
    }
    note(&format!("result: {best:?}"));
    Err(best)
}

/// Local State → os_crypt.encrypted_key → base64 → drop "DPAPI" → DPAPI decrypt = 32-byte key.
#[cfg(windows)]
fn aes_key(local_state: &std::path::Path) -> Option<Vec<u8>> {
    use base64::Engine;
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(local_state).ok()?).ok()?;
    let b64 = v["os_crypt"]["encrypted_key"].as_str()?;
    let raw = base64::engine::general_purpose::STANDARD.decode(b64).ok()?;
    let sealed = raw.strip_prefix(b"DPAPI")?;
    let key = dpapi_decrypt(sealed)?;
    (key.len() == 32).then_some(key)
}

#[cfg(windows)]
fn dpapi_decrypt(data: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
    let input = CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&input, None, None, None, None, 0, &mut out).ok()?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        Some(bytes)
    }
}

#[cfg(windows)]
fn from_db(db: &std::path::Path, key: Option<&[u8]>) -> Result<String, Miss> {
    // Work on a copy: the running app keeps the database open. A normal copy fails
    // because the app has it exclusively ("os error 32"), so we open it in SHARED-read
    // mode (FILE_SHARE_READ|WRITE|DELETE) the way other cookie readers do.
    let tmp = std::env::temp_dir().join(format!("notchy-ck-{}.db", std::process::id()));
    match shared_copy(db, &tmp) {
        Ok(_) => {}
        Err(e) => {
            note(&format!("{}: can't read locked file ({e})", db.display()));
            return Err(Miss::Locked);
        }
    }
    // SQLite also writes a -wal sidecar with the newest rows; copy it too if present.
    let wal = db.with_file_name(format!("{}-wal", db.file_name().unwrap().to_string_lossy()));
    if wal.is_file() {
        let _ = shared_copy(&wal, &tmp.with_file_name(format!("{}-wal", tmp.file_name().unwrap().to_string_lossy())));
    }
    let result = (|| {
        let conn = rusqlite::Connection::open_with_flags(&tmp, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| Miss::NoLogin)?;
        let mut st = conn
            .prepare(
                "SELECT value, encrypted_value FROM cookies WHERE name = 'sessionKey' \
                 AND host_key LIKE '%claude.ai' ORDER BY expires_utc DESC",
            )
            .map_err(|_| Miss::NoLogin)?;
        let rows = st
            .query_map([], |r| Ok((r.get::<_, String>(0).unwrap_or_default(), r.get::<_, Vec<u8>>(1).unwrap_or_default())))
            .map_err(|_| Miss::NoLogin)?;
        let mut seen = 0;
        for (plain, blob) in rows.flatten() {
            seen += 1;
            // Electron apps often DON'T encrypt cookies (cookie encryption is an opt-in
            // "fuse"): then the key is right there in `value`. v0.11 only read the
            // encrypted column, so it never found the login (owner's PC: "expired").
            if plain.starts_with("sk-ant-") && crate::claude_login::safe(&plain) {
                return Ok(plain);
            }
            if let Some(k) = key.and_then(|key| decrypt_cookie(key, &blob)) {
                return Ok(k);
            }
            note(&format!("sessionKey row: value {} chars, encrypted {} bytes, starts {:?}",
                plain.len(), blob.len(), blob.get(..3).map(String::from_utf8_lossy)));
        }
        note(&format!("{}: {seen} sessionKey rows, none usable", db.display()));
        Err(Miss::NoLogin)
    })();
    let _ = std::fs::remove_file(&tmp);
    let _ = std::fs::remove_file(tmp.with_file_name(format!("{}-wal", tmp.file_name().unwrap().to_string_lossy())));
    result
}

/// Copies a file that another program holds open, by opening it with CreateFileW in
/// full share mode (read/write/delete). A plain std copy fails on a locked file.
#[cfg(windows)]
fn shared_copy(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::GENERIC_READ;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        FILE_FLAGS_AND_ATTRIBUTES,
    };
    let wide: Vec<u16> = src.as_os_str().encode_wide().chain([0]).collect();
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    }
    .map_err(std::io::Error::other)?;
    // Wrap the handle in a File so Rust closes it, and read it out.
    let mut file = unsafe { std::fs::File::from_raw_handle(handle.0 as *mut _) };
    let mut buf = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut buf)?;
    std::fs::write(dst, &buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Nonce};

    #[test]
    fn desktop_cookie_decrypts() {
        let key = [7u8; 32];
        let nonce = [1u8; 12];
        let enc = |plain: &[u8]| {
            let c = Aes256Gcm::new_from_slice(&key).unwrap();
            let mut b = b"v10".to_vec();
            b.extend_from_slice(&nonce);
            b.extend(c.encrypt(Nonce::from_slice(&nonce), plain).unwrap());
            b
        };
        let sk = "sk-ant-sid01-AbC_def-1234567890xyz";
        assert_eq!(decrypt_cookie(&key, &enc(sk.as_bytes())).as_deref(), Some(sk));
        // Newer Chromium: 32-byte site hash in front.
        let mut with_hash = vec![0xABu8; 32];
        with_hash.extend_from_slice(sk.as_bytes());
        assert_eq!(decrypt_cookie(&key, &enc(&with_hash)).as_deref(), Some(sk));
        assert_eq!(decrypt_cookie(&[8u8; 32], &enc(sk.as_bytes())), None, "wrong key");
        assert_eq!(decrypt_cookie(&key, b"nope"), None);
    }
}
