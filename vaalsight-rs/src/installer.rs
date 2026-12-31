//! Single-instance Mutex, 1-Click Clean %LOCALAPPDATA%\VaalSight Installer
//! (removes legacy Python/old binaries, preserves user config/history, creates
//! Desktop & Start Menu shortcuts using Windows Known Folders), ARP HKCU Uninstall
//! Registry, --uninstall cleanup, and Single-Window AAA App Launcher.

#[cfg(target_os = "windows")]
use crate::win32;
#[cfg(target_os = "windows")]
use std::fs;
use std::path::PathBuf;
#[cfg(target_os = "windows")]
use std::path::Path;
#[cfg(target_os = "windows")]
use std::process::Command;
#[cfg(target_os = "windows")]
use std::ptr::{null, null_mut};
#[cfg(target_os = "windows")]
use std::thread;
#[cfg(target_os = "windows")]
use std::time::Duration;

#[cfg(target_os = "windows")]
pub struct SingleInstanceGuard(win32::HANDLE);

#[cfg(not(target_os = "windows"))]
pub struct SingleInstanceGuard;

#[cfg(target_os = "windows")]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.0.is_null() {
                win32::CloseHandle(self.0);
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    let name = win32::to_wide("Local\\VaalSightNativeSingleInstance");
    unsafe {
        let handle = win32::CreateMutexW(null(), 0, name.as_ptr());
        if handle.is_null() {
            return None;
        }
        if win32::GetLastError() == win32::ERROR_ALREADY_EXISTS {
            let cls = win32::to_wide("VaalSightHudOwnerClass");
            let owner = win32::FindWindowW(cls.as_ptr(), null());
            if !owner.is_null() {
                win32::PostMessageW(owner, win32::WM_APP_SHOW_LAUNCHER, 0, 0);
            } else {
                let existing = win32::find_window_by_title_substring("VaalSight");
                if !existing.is_null() {
                    win32::ShowWindow(existing, win32::SW_RESTORE);
                    win32::SetForegroundWindow(existing);
                }
            }
            win32::CloseHandle(handle);
            return None;
        }
        Some(SingleInstanceGuard(handle))
    }
}

#[cfg(not(target_os = "windows"))]
pub fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    Some(SingleInstanceGuard)
}

pub fn install_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("VaalSight")
    }
    #[cfg(target_os = "linux")]
    {
        let xdg = std::env::var("XDG_DATA_HOME").ok();
        let home = std::env::var("HOME").unwrap_or_default();
        crate::backend_linux::linux_data_dir(xdg.as_deref(), &home)
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        crate::backend_macos::macos_data_dir(&home)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        PathBuf::from(".").join("VaalSight")
    }
}

/// Returns true if %LOCALAPPDATA%\VaalSight\VaalSight.exe already matches this exact binary.
#[cfg(target_os = "windows")]
pub fn is_installed_and_current() -> bool {
    let target = install_dir().join("VaalSight.exe");
    let Ok(current) = std::env::current_exe() else {
        return true;
    };
    if current == target {
        return true;
    }
    match (fs::metadata(&current), fs::metadata(&target)) {
        (Ok(m1), Ok(m2)) => m1.len() == m2.len(),
        _ => false,
    }
}

#[cfg(target_os = "windows")]
pub fn register_arp(exe_path: &Path, version: &str) {
    let subkey = win32::to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\VaalSight");
    unsafe {
        let mut hkey: win32::HKEY = null_mut();
        let rc = win32::RegCreateKeyExW(
            win32::HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            null(),
            win32::REG_OPTION_NON_VOLATILE,
            win32::KEY_WRITE,
            null(),
            &mut hkey,
            null_mut(),
        );
        if rc == 0 && !hkey.is_null() {
            let set_sz = |name: &str, val: &str| {
                let wn = win32::to_wide(name);
                let wv = win32::to_wide(val);
                let bytes_len = (wv.len() * 2) as win32::DWORD;
                win32::RegSetValueExW(
                    hkey,
                    wn.as_ptr(),
                    0,
                    win32::REG_SZ,
                    wv.as_ptr() as *const u8,
                    bytes_len,
                );
            };
            let exe_str = exe_path.to_string_lossy().to_string();
            let dir_str = exe_path
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            set_sz("DisplayName", "VaalSight — Path of Exile 2 Overlay");
            set_sz("DisplayVersion", version);
            set_sz("Publisher", "VaalSight Open Source (GPLv3)");
            set_sz("DisplayIcon", &format!("{},0", exe_str));
            set_sz("InstallLocation", &dir_str);
            set_sz("UninstallString", &format!("\"{}\" --uninstall", exe_str));

            let one: u32 = 1;
            let one_bytes = one.to_le_bytes();
            for k in ["NoModify", "NoRepair"] {
                let wn = win32::to_wide(k);
                win32::RegSetValueExW(
                    hkey,
                    wn.as_ptr(),
                    0,
                    win32::REG_DWORD,
                    one_bytes.as_ptr(),
                    4,
                );
            }
            win32::RegCloseKey(hkey);
        }
    }
}

/// Escapes a string for safe embedding inside a PowerShell single-quoted literal,
/// neutralizing both ASCII single quotes and Unicode curly quotes that PowerShell treats as string delimiters.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn ps_single_quote_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => out.push_str("''"),
            '\r' | '\n' | '\0' => {}
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(target_os = "windows")]
fn create_shortcut_lnk(target_exe: &Path, folder_special: &str) {
    let exe_str = ps_single_quote_escape(&target_exe.to_string_lossy());
    let dir_str = target_exe
        .parent()
        .map(|p| ps_single_quote_escape(&p.to_string_lossy()))
        .unwrap_or_default();
    let script = format!(
        "$dir = [Environment]::GetFolderPath('{}'); if ($dir -and (Test-Path -LiteralPath $dir)) {{ $w = New-Object -ComObject WScript.Shell; $s = $w.CreateShortcut((Join-Path $dir 'VaalSight.lnk')); $s.TargetPath = '{}'; $s.WorkingDirectory = '{}'; $s.IconLocation = '{},0'; $s.Description = 'VaalSight — Path of Exile 2 Native 0% GPU Overlay'; $s.Save() }}",
        ps_single_quote_escape(folder_special), exe_str, dir_str, exe_str
    );
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status();
}

#[cfg(target_os = "windows")]
fn set_startup_registry(target_exe: &Path, enable: bool) {
    let exe_str = ps_single_quote_escape(&target_exe.to_string_lossy());
    let script = if enable {
        format!(
            "Set-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -Name 'VaalSight' -Value '\"{}\" --minimized'",
            exe_str
        )
    } else {
        "Remove-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -Name 'VaalSight' -ErrorAction SilentlyContinue".to_string()
    };
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status();
}

/// Cleans legacy files in %LOCALAPPDATA%\VaalSight (preserving config.json & merchant_history.jsonl),
/// copies the current native Rust binary there, registers ARP, and creates Desktop/Start Menu shortcuts.
#[cfg(target_os = "windows")]
pub fn install_self_to_localappdata(
    create_desktop: bool,
    create_start_menu: bool,
    start_with_windows: bool,
) -> Result<PathBuf, String> {
    let dir = install_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = dir.join("VaalSight.exe");

    // Stop only previous VaalSight.exe instances or legacy Python processes running inside %LOCALAPPDATA%\VaalSight
    let self_pid = std::process::id();
    let kill_script = format!(
        "$inst = [regex]::Escape($env:VAALSIGHT_INSTALL_DIR); Get-Process -Name 'VaalSight' -ErrorAction SilentlyContinue | Where-Object {{ $_.Id -ne {} }} | Stop-Process -Force -ErrorAction SilentlyContinue; if ($inst) {{ Get-CimInstance Win32_Process -Filter \"Name='python.exe' OR Name='pythonw.exe'\" -ErrorAction SilentlyContinue | Where-Object {{ $_.CommandLine -and ($_.CommandLine -match $inst) }} | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }} }}",
        self_pid
    );
    let _ = Command::new("powershell.exe")
        .env("VAALSIGHT_INSTALL_DIR", &dir)
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &kill_script])
        .status();
    thread::sleep(Duration::from_millis(250));

    // Clean legacy Python/old artifacts inside %LOCALAPPDATA%\VaalSight while keeping user data
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            if is_preserved_user_file(&name) {
                continue;
            }
            if p == current {
                continue;
            }
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
    }

    if current != target {
        fs::copy(&current, &target).map_err(|e| e.to_string())?;
    }

    register_arp(&target, env!("CARGO_PKG_VERSION"));
    if create_desktop {
        create_shortcut_lnk(&target, "Desktop");
    }
    if create_start_menu {
        create_shortcut_lnk(&target, "Programs");
    }
    set_startup_registry(&target, start_with_windows);
    Ok(target)
}

#[cfg(target_os = "windows")]
pub fn run_uninstall() {
    let subkey = win32::to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\VaalSight");
    unsafe {
        win32::RegDeleteTreeW(win32::HKEY_CURRENT_USER, subkey.as_ptr());
    }
    let cleanup_script = "Remove-ItemProperty -Path 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run' -Name 'VaalSight' -ErrorAction SilentlyContinue; @([Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs')) | ForEach-Object { if ($_) { Remove-Item (Join-Path $_ 'VaalSight.lnk') -Force -ErrorAction SilentlyContinue } }";
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", cleanup_script])
        .status();

    let dir = install_dir();
    let uninstall_script = "Start-Sleep -Seconds 2; if ($env:VAALSIGHT_UNINSTALL_DIR -and (Test-Path -LiteralPath $env:VAALSIGHT_UNINSTALL_DIR)) { Remove-Item -LiteralPath $env:VAALSIGHT_UNINSTALL_DIR -Recurse -Force -ErrorAction SilentlyContinue }";
    let _ = Command::new("powershell.exe")
        .env("VAALSIGHT_UNINSTALL_DIR", &dir)
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", uninstall_script])
        .spawn();
}

/// Returns true if a filename inside the install directory is user data that must be
/// preserved during clean reinstalls or legacy cleanup.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn is_preserved_user_file(file_name: &str) -> bool {
    let low = file_name.trim().to_ascii_lowercase();
    low == "config.json" || low == "merchant_history.jsonl"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_install_dir_ends_with_vaalsight() {
        let dir = install_dir();
        assert_eq!(
            dir.file_name().and_then(|s| s.to_str()).map(|s| s.to_ascii_lowercase()),
            Some("vaalsight".to_string())
        );
    }

    #[test]
    fn test_preserved_user_files_whitelist() {
        assert!(is_preserved_user_file("config.json"));
        assert!(is_preserved_user_file("MERCHANT_HISTORY.JSONL"));
        assert!(!is_preserved_user_file("VaalSight.exe"));
        assert!(!is_preserved_user_file("legacy_python.py"));
    }

    #[test]
    fn test_ps_single_quote_escape_blocks_unicode_quotes() {
        assert_eq!(ps_single_quote_escape("C:\\Users\\O'Neil\\App"), "C:\\Users\\O''Neil\\App");
        assert_eq!(ps_single_quote_escape("bad\u{2019};calc\r\n"), "bad'';calc");
    }
}
