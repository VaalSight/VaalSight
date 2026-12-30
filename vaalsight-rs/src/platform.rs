#![allow(dead_code)]
//! Cross-OS Platform Abstraction Layer for VaalSight v1.0.0:
//! Supports all 4 Path of Exile 2 (1.0+) ecosystems:
//! - Windows 10/11 Native (Win32 WS_EX_LAYERED + GDI+ CPU + XInput/GameInput + OneDrive detection)
//! - Linux / SteamOS / Steam Deck (Proton AppID 2694490, X11/XWayland, Wayland, Gamescope, evdev)
//! - macOS 13+ Native ARM-64 Metal (com.GGG.PathOfExile2, NSWindow, CGEventTap/TCC, GCController)
//! - Console (PS5 / Xbox Series X|S) & GeForce NOW (Read-Only Companion Mode)

use std::path::PathBuf;

pub const POE2_STEAM_APP_ID: &str = "2694490";
pub const POE2_MACOS_BUNDLE_ID: &str = "com.GGG.PathOfExile2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostOs {
    Windows,
    Linux,
    MacOs,
    Other,
}

impl HostOs {
    pub fn current() -> Self {
        current_host_os()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            HostOs::Windows => "windows",
            HostOs::Linux => "linux",
            HostOs::MacOs => "macos",
            HostOs::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayServer {
    Win32Dwm,
    LinuxX11,
    LinuxWayland,
    LinuxGamescope,
    MacOsAppKit,
    Headless,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputBackendKind {
    Win32XInput,
    LinuxEvdev,
    MacOsGameController,
    None,
}

#[derive(Debug, Clone)]
pub struct PlatformCapabilities {
    pub os: HostOs,
    pub display: DisplayServer,
    pub gamepad_api: InputBackendKind,
    pub is_steam_deck: bool,
    pub supports_click_through_overlay: bool,
    pub supports_global_hotkeys: bool,
    pub requires_tcc_permissions: bool,
    pub min_font_px: f32,
    pub notes: &'static str,
}

pub fn current_host_os() -> HostOs {
    #[cfg(target_os = "windows")]
    {
        HostOs::Windows
    }
    #[cfg(target_os = "linux")]
    {
        HostOs::Linux
    }
    #[cfg(target_os = "macos")]
    {
        HostOs::MacOs
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        HostOs::Other
    }
}

pub fn detect_capabilities_from_env(
    os: HostOs,
    wayland_display: Option<&str>,
    gamescope_display: Option<&str>,
    steam_deck_env: Option<&str>,
    screen_w: u32,
    screen_h: u32,
) -> PlatformCapabilities {
    let is_deck = steam_deck_env.map(|v| v == "1").unwrap_or(false)
        || (os == HostOs::Linux && screen_w == 1280 && screen_h == 800);
    let min_font_px = if is_deck || (screen_w <= 1280 && screen_h <= 800) {
        12.0
    } else {
        10.0
    };

    match os {
        HostOs::Windows => PlatformCapabilities {
            os,
            display: DisplayServer::Win32Dwm,
            gamepad_api: InputBackendKind::Win32XInput,
            is_steam_deck: false,
            supports_click_through_overlay: true,
            supports_global_hotkeys: true,
            requires_tcc_permissions: false,
            min_font_px,
            notes: "Win32 WS_EX_LAYERED|WS_EX_TRANSPARENT + GDI+ CPU (0% GPU) + XInput; requires Windowed/Borderless PoE 2.",
        },
        HostOs::Linux => {
            let display = if gamescope_display.map(|s| !s.is_empty()).unwrap_or(false) || is_deck {
                DisplayServer::LinuxGamescope
            } else if wayland_display.map(|s| !s.is_empty()).unwrap_or(false) {
                DisplayServer::LinuxWayland
            } else {
                DisplayServer::LinuxX11
            };
            let notes = match display {
                DisplayServer::LinuxGamescope => {
                    "SteamOS/Gamescope: GAMESCOPE_EXTERNAL_OVERLAY + _NET_WM_WINDOW_OPACITY + evdev/Steam Input; Proton AppID 2694490."
                }
                DisplayServer::LinuxWayland => {
                    "Wayland: wl_surface click-through + xdg-desktop-portal GlobalShortcuts (guard KDE kglobalshortcutsrc Ctrl+D trap)."
                }
                _ => "X11/XWayland: libxcb override-redirect + XGrabKey + evdev; Proton AppID 2694490.",
            };
            PlatformCapabilities {
                os,
                display,
                gamepad_api: InputBackendKind::LinuxEvdev,
                is_steam_deck: is_deck,
                supports_click_through_overlay: true,
                supports_global_hotkeys: true,
                requires_tcc_permissions: false,
                min_font_px,
                notes,
            }
        }
        HostOs::MacOs => PlatformCapabilities {
            os,
            display: DisplayServer::MacOsAppKit,
            gamepad_api: InputBackendKind::MacOsGameController,
            is_steam_deck: false,
            supports_click_through_overlay: true,
            supports_global_hotkeys: true,
            requires_tcc_permissions: true,
            min_font_px,
            notes: "macOS 13+ Native ARM-64 Metal (com.GGG.PathOfExile2): NSWindow floating + ignoresMouseEvents + CGEventTap (Accessibility & Input Monitoring TCC).",
        },
        HostOs::Other => PlatformCapabilities {
            os,
            display: DisplayServer::Headless,
            gamepad_api: InputBackendKind::None,
            is_steam_deck: false,
            supports_click_through_overlay: false,
            supports_global_hotkeys: false,
            requires_tcc_permissions: false,
            min_font_px: 12.0,
            notes: "Companion/Headless mode for Console (PS5/Xbox) or Cloud Gaming (GeForce NOW).",
        },
    }
}

pub fn detect_runtime_capabilities() -> PlatformCapabilities {
    let os = current_host_os();
    let wayland = std::env::var("WAYLAND_DISPLAY").ok();
    let gamescope = std::env::var("GAMESCOPE_WAYLAND_DISPLAY").ok();
    let deck = std::env::var("SteamDeck").ok();
    detect_capabilities_from_env(
        os,
        wayland.as_deref(),
        gamescope.as_deref(),
        deck.as_deref(),
        1920,
        1080,
    )
}

/// Returns ordered candidate paths for Path of Exile 2 `Client.txt` across Windows, Linux/Proton, and macOS 1.0.
pub fn candidate_client_txt_paths(os: HostOs, home: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    match os {
        HostOs::Windows => {
            out.push(PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\Client.txt"));
            out.push(PathBuf::from(r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt"));
            out.push(PathBuf::from(r"C:\Program Files\Epic Games\PathOfExile2\logs\Client.txt"));
            if !home.is_empty() {
                out.push(PathBuf::from(format!(r"{}\Documents\My Games\Path of Exile 2\logs\Client.txt", home)));
                out.push(PathBuf::from(format!(r"{}\OneDrive\Documents\My Games\Path of Exile 2\logs\Client.txt", home)));
                out.push(PathBuf::from(format!(r"{}\OneDrive\Documentos\My Games\Path of Exile 2\logs\Client.txt", home)));
            }
        }
        HostOs::Linux => {
            if !home.is_empty() {
                out.push(PathBuf::from(format!(
                    "{}/.steam/steam/steamapps/common/Path of Exile 2/logs/Client.txt",
                    home
                )));
                out.push(PathBuf::from(format!(
                    "{}/.local/share/Steam/steamapps/common/Path of Exile 2/logs/Client.txt",
                    home
                )));
                out.push(PathBuf::from(format!(
                    "{}/.steam/steam/steamapps/compatdata/{}/pfx/drive_c/Program Files (x86)/Grinding Gear Games/Path of Exile 2/logs/Client.txt",
                    home, POE2_STEAM_APP_ID
                )));
                out.push(PathBuf::from(format!(
                    "{}/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common/Path of Exile 2/logs/Client.txt",
                    home
                )));
            }
        }
        HostOs::MacOs => {
            if !home.is_empty() {
                out.push(PathBuf::from(format!(
                    "{}/Library/Application Support/Path of Exile 2/logs/Client.txt",
                    home
                )));
                out.push(PathBuf::from(format!(
                    "{}/Library/Application Support/Steam/steamapps/common/Path of Exile 2/PathOfExileClient.app/Contents/Resources/logs/Client.txt",
                    home
                )));
                out.push(PathBuf::from(format!(
                    "{}/Library/Application Support/Path of Exile 2/Client.txt",
                    home
                )));
            }
        }
        HostOs::Other => {}
    }
    out
}

/// Returns ordered candidate paths for `poe2_production_Config.ini` across Windows (incl. OneDrive), Linux/Proton 2694490, and macOS 1.0.
pub fn candidate_config_ini_paths(os: HostOs, home: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if home.is_empty() {
        return out;
    }
    match os {
        HostOs::Windows => {
            for sub in [
                r"Documents\My Games\Path of Exile 2",
                r"OneDrive\Documents\My Games\Path of Exile 2",
                r"OneDrive\Documentos\My Games\Path of Exile 2",
            ] {
                out.push(PathBuf::from(format!(r"{}\{}\poe2_production_Config.ini", home, sub)));
                out.push(PathBuf::from(format!(r"{}\{}\production_Config.ini", home, sub)));
            }
        }
        HostOs::Linux => {
            for root in [".steam/steam", ".local/share/Steam"] {
                out.push(PathBuf::from(format!(
                    "{}/{}/steamapps/compatdata/{}/pfx/drive_c/users/steamuser/My Documents/My Games/Path of Exile 2/poe2_production_Config.ini",
                    home, root, POE2_STEAM_APP_ID
                )));
            }
        }
        HostOs::MacOs => {
            out.push(PathBuf::from(format!(
                "{}/Library/Application Support/Path of Exile 2/Preferences/poe2_production_Config.ini",
                home
            )));
            out.push(PathBuf::from(format!(
                "{}/Library/Application Support/Path of Exile 2/Preferences/production_Config.ini",
                home
            )));
        }
        HostOs::Other => {}
    }
    out
}

/// Enforces the Steam Deck Verified 12px minimum glyph floor at 1280x800 and HiDPI scaling across 100%-250%.
pub fn clamp_font_px_for_display(logical_px: f32, screen_w: u32, screen_h: u32, dpi_scale: f32) -> f32 {
    let floor = if screen_w <= 1280 && screen_h <= 800 {
        12.0
    } else {
        10.0
    };
    (logical_px * dpi_scale.clamp(1.0, 2.5)).max(floor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cross_os_capability_matrix() {
        let win = detect_capabilities_from_env(HostOs::Windows, None, None, None, 2560, 1440);
        assert_eq!(win.display, DisplayServer::Win32Dwm);
        assert_eq!(win.gamepad_api, InputBackendKind::Win32XInput);

        let deck = detect_capabilities_from_env(HostOs::Linux, Some("wayland-0"), Some("gamescope-0"), Some("1"), 1280, 800);
        assert_eq!(deck.display, DisplayServer::LinuxGamescope);
        assert!(deck.is_steam_deck);
        assert!((deck.min_font_px - 12.0).abs() < 0.01);

        let way = detect_capabilities_from_env(HostOs::Linux, Some("wayland-1"), None, None, 1920, 1080);
        assert_eq!(way.display, DisplayServer::LinuxWayland);
        assert_eq!(way.gamepad_api, InputBackendKind::LinuxEvdev);

        let mac = detect_capabilities_from_env(HostOs::MacOs, None, None, None, 2560, 1600);
        assert_eq!(mac.display, DisplayServer::MacOsAppKit);
        assert!(mac.requires_tcc_permissions);
        assert_eq!(mac.gamepad_api, InputBackendKind::MacOsGameController);
    }

    #[test]
    fn test_cross_os_paths_proton_macos_onedrive() {
        let linux_cfg = candidate_config_ini_paths(HostOs::Linux, "/home/deck");
        assert!(linux_cfg.iter().any(|p| p.to_string_lossy().contains("compatdata/2694490")));

        let mac_cfg = candidate_config_ini_paths(HostOs::MacOs, "/Users/exile");
        assert!(mac_cfg.iter().any(|p| p.to_string_lossy().contains("Library/Application Support/Path of Exile 2/Preferences")));

        let win_logs = candidate_client_txt_paths(HostOs::Windows, r"C:\Users\Exile");
        assert!(win_logs.iter().any(|p| p.to_string_lossy().contains("OneDrive")));
    }

    #[test]
    fn test_steam_deck_12px_floor() {
        assert_eq!(clamp_font_px_for_display(9.5, 1280, 800, 1.0), 12.0);
        assert_eq!(clamp_font_px_for_display(13.0, 2560, 1440, 1.5), 19.5);
    }
}
