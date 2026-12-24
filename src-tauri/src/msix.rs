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

use std::path::PathBuf;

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
