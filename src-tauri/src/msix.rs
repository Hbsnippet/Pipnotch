//! Microsoft Store (MSIX) build: what changes when Pipnotch runs as a packaged app.
//!
//! The same notchy.exe is used for the normal installer (NSIS) and for the Store package
//! (built in CI, see store/ and .github/workflows/build.yml). At run time we ask Windows
//! "do I have a package identity?" (`GetCurrentPackageFullName`). Only when the answer is
//! yes do these differences kick in:
//!
//! 1. **Our exe path.** A packaged app lives in C:\Program Files\WindowsApps\<name>_<version>_…
//!    and that folder name changes with EVERY Store update. Hooks/configs that start Pipnotch
//!    (Claude `--claude-wake`, Claude chat `--mcp-stdio`, Antigravity `--agy-hook`) would
//!    break after each update. So the package declares an "app execution alias" notchy.exe
//!    (AppxManifest.xml) and we write that stable path instead:
//!    %LOCALAPPDATA%\Microsoft\WindowsApps\notchy.exe. Startup rewrites older paths.
//! 2. **No uninstaller.** MSIX can't run `--unhook-all` on uninstall, so our entries stay in
//!    the agents' files. Antigravity BLOCKS a terminal command if its hook can't run, so its
//!    hook goes through a tiny wrapper script (`agy_wrapper`) that answers "carry on" by
//!    itself when Pipnotch is gone. Claude/Codex entries left behind are harmless (http/curl
//!    hooks fail quietly; see HANDOFF "MSIX" for details).
//! 3. **Start with Windows.** A packaged app's registry writes go to a private copy, so the
//!    HKCU Run key (autostart plugin) does nothing. We use the package's StartupTask instead.
//! 4. **Codex download.** Store policy may not like apps that download programs, so the
//!    packaged app opens the official download page instead (codex_setup.rs).
//! 5. **Other apps' files in AppData.** From a package, a file we CREATE in AppData goes to a
//!    private copy only Pipnotch sees; a file that already EXISTS there is changed for real
//!    (Windows 10 1903 and later). The one such file is the Claude chat app's config, so the
//!    Store build only edits it in place and never creates it (`edit_in_place`). That way we
//!    don't need the restricted capability `unvirtualizedResources` (Microsoft refused it, 2026-12-28).

use std::path::{Path, PathBuf};

/// True when running from the MSIX package (checked once).
pub fn packaged() -> bool {
    static P: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *P.get_or_init(check)
}

#[cfg(windows)]
fn check() -> bool {
    use windows::Win32::Foundation::{APPMODEL_ERROR_NO_PACKAGE, WIN32_ERROR};
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    let mut len = 0u32;
    // Size query: "no package" error = plain exe; anything else (buffer too small) = packaged.
    let r: WIN32_ERROR = unsafe { GetCurrentPackageFullName(&mut len, None) };
    r != APPMODEL_ERROR_NO_PACKAGE
}
#[cfg(not(windows))]
fn check() -> bool {
    false
}

/// The alias the package declares (AppxManifest.xml, uap3:AppExecutionAlias "notchy.exe").
fn alias_path() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("Microsoft").join("WindowsApps").join("notchy.exe"))
}

/// The notchy.exe path to write into other apps' configs: the stable alias when packaged,
/// else this exe (NSIS install, dev builds).
pub fn exe_for_configs() -> Option<PathBuf> {
    if packaged() {
        if let Some(a) = alias_path() {
            return Some(a);
        }
    }
    std::env::current_exe().ok()
}

/// Same, as a string ("" if unknown).
pub fn exe_string() -> String {
    exe_for_configs().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---------- Another app's file in AppData (packaged only) ----------

/// Our package's folder under %LOCALAPPDATA%\Packages ("Hbsnippet.Notchy-…_<hash>").
#[cfg(windows)]
fn family_name() -> Option<String> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
    let mut buf = [0u16; 256];
    let mut len = buf.len() as u32;
    // SAFETY: `len` says how big `buf` is; Windows writes at most that much.
    let r = unsafe { GetCurrentPackageFamilyName(&mut len, Some(PWSTR(buf.as_mut_ptr()))) };
    (r == ERROR_SUCCESS).then(|| String::from_utf16_lossy(&buf[..(len as usize).saturating_sub(1)]))
}
#[cfg(not(windows))]
fn family_name() -> Option<String> {
    None
}

/// Where Windows would keep OUR private copy of `file`, if it made one:
/// %APPDATA%\x → <package>\LocalCache\Roaming\x, %LOCALAPPDATA%\x → <package>\LocalCache\Local\x.
fn private_path(file: &Path, roaming: &Path, local: &Path, family: &str) -> Option<PathBuf> {
    let cache = local.join("Packages").join(family).join("LocalCache");
    if let Ok(rest) = file.strip_prefix(roaming) {
        return Some(cache.join("Roaming").join(rest));
    }
    file.strip_prefix(local).ok().map(|rest| cache.join("Local").join(rest))
}
fn private_copy(file: &Path) -> Option<PathBuf> {
    let (roaming, local) = (std::env::var_os("APPDATA")?, std::env::var_os("LOCALAPPDATA")?);
    private_path(file, Path::new(&roaming), Path::new(&local), &family_name()?)
}

/// Throw away our private copy of another app's file, if there is one. It is useless (the other
/// app never sees it) and it would hide the real file from us. True = there was one.
pub fn drop_private_copy(file: &Path) -> bool {
    private_copy(file).is_some_and(|p| p.is_file() && std::fs::remove_file(p).is_ok())
}

/// Change a file that is already there, without ever creating or renaming one (both would land
/// in the private copy). If it goes wrong halfway, the old content is put back.
pub fn edit_in_place(file: &Path, text: &str) -> Result<(), String> {
    fn put(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().write(true).open(file)?; // fails if it doesn't exist
        f.write_all(bytes)?;
        f.set_len(bytes.len() as u64)?;
        f.sync_all()
    }
    let old = std::fs::read(file).map_err(|e| e.to_string())?;
    if let Err(e) = put(file, text.as_bytes()) {
        let _ = put(file, &old);
        return Err(e.to_string());
    }
    // Older Windows (before 1903) changes a private copy instead: say so, don't pretend.
    if drop_private_copy(file) {
        return Err("Windows doesn't let the Store version change this file".into());
    }
    Ok(())
}

// ---------- Antigravity's safety wrapper (packaged only) ----------

/// The wrapper's text. `%1` = pretool | stop. If the alias is gone (Pipnotch uninstalled),
/// it prints the same "carry on as usual" answer Pipnotch's own hook mode prints when Pipnotch
/// isn't running (antigravity_hooks.rs `hook_main`), and always exits 0, so Antigravity
/// never blocks a command because of us. CRLF: cmd.exe wants Windows line ends.
pub fn wrapper_text() -> String {
    [
        "@echo off",
        "rem Pipnotch (Microsoft Store) hook for Antigravity. Safe to delete after removing Pipnotch.",
        "rem If Pipnotch is uninstalled this answers \"carry on\" itself, so Antigravity never blocks.",
        "set \"N=%LOCALAPPDATA%\\Microsoft\\WindowsApps\\notchy.exe\"",
        "if exist \"%N%\" (",
        "  \"%N%\" --agy-hook %1",
        "  exit /b 0",
        ")",
        "if /i \"%~1\"==\"stop\" (echo {\"decision\":\"stop\"}) else (echo {\"decision\":\"allow\"})",
        "exit /b 0",
        "",
    ]
    .join("\r\n")
}

/// Where the wrapper lives: next to Antigravity's hooks.json (home folder, not AppData, so
/// it is the real file and it stays when the package is removed: that is the point).
pub fn wrapper_path() -> PathBuf {
    crate::usage::home_dir().join(".gemini").join("config").join("notchy-hook.cmd")
}

/// Write (or refresh) the wrapper. Returns its path.
pub fn agy_wrapper() -> Result<PathBuf, String> {
    let p = wrapper_path();
    let text = wrapper_text();
    if std::fs::read_to_string(&p).ok().as_deref() != Some(text.as_str()) {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, text).map_err(|e| e.to_string())?;
    }
    Ok(p)
}

// ---------- Start with Windows (packaged: StartupTask "NotchyStartup") ----------

/// Must match TaskId in store/AppxManifest.xml.
#[cfg(windows)]
const TASK_ID: &str = "NotchyStartup";

/// Turn the package's startup task on/off. Windows may refuse "on" if the user turned it
/// off in Task Manager → Startup apps (then only they can turn it back on there).
#[cfg(windows)]
pub fn set_startup(on: bool) -> Result<(), String> {
    use windows::ApplicationModel::{StartupTask, StartupTaskState};
    let task = StartupTask::GetAsync(&windows::core::HSTRING::from(TASK_ID))
        .and_then(|op| op.get())
        .map_err(|e| e.to_string())?;
    let state = task.State().map_err(|e| e.to_string())?;
    let is_on = matches!(state, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy);
    if on && !is_on {
        let got = task.RequestEnableAsync().and_then(|op| op.get()).map_err(|e| e.to_string())?;
        if got == StartupTaskState::DisabledByUser {
            return Err("turned off in Task Manager → Startup apps".into());
        }
    } else if !on && is_on {
        task.Disable().map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn set_startup(_on: bool) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn msix_private_copy_path() {
        let (r, l) = (Path::new("/u/AppData/Roaming"), Path::new("/u/AppData/Local"));
        let p = |f: &str| private_path(Path::new(f), r, l, "Us_1");
        assert_eq!(p("/u/AppData/Roaming/Claude/c.json"), Some("/u/AppData/Local/Packages/Us_1/LocalCache/Roaming/Claude/c.json".into()));
        assert_eq!(p("/u/AppData/Local/Packages/Claude_x/c.json"), Some("/u/AppData/Local/Packages/Us_1/LocalCache/Local/Packages/Claude_x/c.json".into()));
        assert_eq!(p("/u/.claude.json"), None); // the home folder is never private
    }

    #[test]
    fn msix_edit_in_place() {
        let d = std::env::temp_dir().join(format!("notchy-place-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("a.json");
        assert!(edit_in_place(&f, "new").is_err() && !f.exists()); // never creates
        std::fs::write(&f, "a much longer old text").unwrap();
        assert_eq!(edit_in_place(&f, "short"), Ok(()));
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "short"); // nothing of the old text left
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1); // no temp file, no backup
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn msix_not_packaged_in_tests() {
        assert!(!packaged());
        assert_eq!(exe_for_configs(), std::env::current_exe().ok());
    }

    #[test]
    fn msix_wrapper_always_answers() {
        let t = wrapper_text();
        assert!(t.contains("\r\n"));
        assert!(t.contains("--agy-hook %1"));
        // Same fallback answers as antigravity_hooks::hook_main.
        assert!(t.contains(r#"echo {"decision":"allow"})"#));
        assert!(t.contains(r#"echo {"decision":"stop"})"#));
        assert_eq!(t.matches("exit /b 0").count(), 2);
    }
}
