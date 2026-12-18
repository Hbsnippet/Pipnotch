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

/// The claude.ai session key of the desktop app (cached in memory once found).
pub fn session_key() -> Result<String, Miss> {
    if let Some(k) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        return Ok(k);
    }
    let k = read()?;
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(k.clone());
    Ok(k)
}

/// claude.ai said the key is no good any more (logged out): read the file again next time.
pub fn forget() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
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
    let mut best = Miss::NotInstalled;
    for dir in dirs {
        let state = dir.join("Local State");
        if !state.is_file() {
            continue;
        }
        best = Miss::NoLogin;
        let Some(key) = aes_key(&state) else { continue };
        for db in [dir.join("Network").join("Cookies"), dir.join("Cookies")] {
            if !db.is_file() {
                continue;
            }
            match from_db(&db, &key) {
                Ok(k) => return Ok(k),
                Err(Miss::Locked) => best = Miss::Locked,
                Err(_) => {}
            }
        }
    }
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
fn from_db(db: &std::path::Path, key: &[u8]) -> Result<String, Miss> {
    // Work on a copy: the running app keeps the database open.
    let tmp = std::env::temp_dir().join(format!("notchy-ck-{}.db", std::process::id()));
    if std::fs::copy(db, &tmp).is_err() {
        return Err(Miss::Locked);
    }
    let result = (|| {
        let conn = rusqlite::Connection::open_with_flags(&tmp, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| Miss::NoLogin)?;
        let mut st = conn
            .prepare(
                "SELECT encrypted_value FROM cookies WHERE name = 'sessionKey' \
                 AND host_key LIKE '%claude.ai' ORDER BY expires_utc DESC",
            )
            .map_err(|_| Miss::NoLogin)?;
        let rows = st.query_map([], |r| r.get::<_, Vec<u8>>(0)).map_err(|_| Miss::NoLogin)?;
        for blob in rows.flatten() {
            if let Some(k) = decrypt_cookie(key, &blob) {
                return Ok(k);
            }
        }
        Err(Miss::NoLogin)
    })();
    let _ = std::fs::remove_file(&tmp);
    result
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
