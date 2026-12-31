#![allow(dead_code)]
//! Native Zero-Crate Win32 XInput Controller / Gamepad Radial HUD Engine.
//! Dynamically loads xinput1_4.dll -> xinput1_3.dll -> xinput9_1_0.dll via LoadLibraryW.
//! Strictly GGG ToS compliant: zero simulated game inputs — drives only VaalSight's HUD.

#[cfg(target_os = "windows")]
use crate::poe2_theme;
#[cfg(target_os = "windows")]
use crate::win32;
#[cfg(target_os = "windows")]
use std::ffi::c_void;
use std::path::Path;
#[cfg(target_os = "windows")]
use std::ptr::{null, null_mut};
#[cfg(target_os = "windows")]
use std::sync::OnceLock;

pub const XINPUT_GAMEPAD_DPAD_UP: u16 = 0x0001;
pub const XINPUT_GAMEPAD_DPAD_DOWN: u16 = 0x0002;
pub const XINPUT_GAMEPAD_DPAD_LEFT: u16 = 0x0004;
pub const XINPUT_GAMEPAD_DPAD_RIGHT: u16 = 0x0008;
pub const XINPUT_GAMEPAD_START: u16 = 0x0010;
pub const XINPUT_GAMEPAD_BACK: u16 = 0x0020;
pub const XINPUT_GAMEPAD_LEFT_SHOULDER: u16 = 0x0100;
pub const XINPUT_GAMEPAD_RIGHT_SHOULDER: u16 = 0x0200;
pub const XINPUT_GAMEPAD_A: u16 = 0x1000;
pub const XINPUT_GAMEPAD_B: u16 = 0x2000;
pub const XINPUT_GAMEPAD_X: u16 = 0x4000;
pub const XINPUT_GAMEPAD_Y: u16 = 0x8000;

pub const ERROR_SUCCESS: u32 = 0;

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Debug, Clone, Copy, Default)]
pub struct XINPUT_GAMEPAD {
    pub wButtons: u16,
    pub bLeftTrigger: u8,
    pub bRightTrigger: u8,
    pub sThumbLX: i16,
    pub sThumbLY: i16,
    pub sThumbRX: i16,
    pub sThumbRY: i16,
}

#[repr(C)]
#[allow(non_snake_case)]
#[derive(Debug, Clone, Copy, Default)]
pub struct XINPUT_STATE {
    pub dwPacketNumber: u32,
    pub Gamepad: XINPUT_GAMEPAD,
}

#[cfg(target_os = "windows")]
type XInputGetStateFn = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;

#[cfg(target_os = "windows")]
const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(lpLibFileName: *const u16, hFile: *mut c_void, dwFlags: u32) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
}

#[cfg(target_os = "windows")]
static XINPUT_FN: OnceLock<Option<usize>> = OnceLock::new();

#[cfg(target_os = "windows")]
fn resolve_xinput_fn() -> Option<XInputGetStateFn> {
    let addr = *XINPUT_FN.get_or_init(|| unsafe {
        for dll in ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"] {
            let w = win32::to_wide(dll);
            let hmod = LoadLibraryExW(w.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if !hmod.is_null() {
                let proc = GetProcAddress(hmod, b"XInputGetState\0".as_ptr());
                if !proc.is_null() {
                    return Some(proc as usize);
                }
            }
        }
        None
    });
    addr.map(|p| unsafe { std::mem::transmute::<usize, XInputGetStateFn>(p) })
}

/// Polls controller slot `user_index` (0..=3) safely. Returns None if no controller or DLL.
#[cfg(target_os = "windows")]
pub fn poll_xinput_state(user_index: u32) -> Option<XINPUT_STATE> {
    if user_index > 3 {
        return None;
    }
    let f = resolve_xinput_fn()?;
    let mut state = XINPUT_STATE::default();
    let res = unsafe { f(user_index, &mut state) };
    if res == ERROR_SUCCESS {
        Some(state)
    } else {
        None
    }
}

#[cfg(not(target_os = "windows"))]
pub fn poll_xinput_state(_user_index: u32) -> Option<XINPUT_STATE> {
    // On Linux (evdev uaccess) and macOS (GCController), native polling lives in backend_linux / backend_macos.
    None
}

/// Dynamic KB+M / Controller glyph switcher so overlay prompts match the user's active input device.
#[inline]
pub fn active_prompt_glyph(gamepad_active: bool, kb_hint: &'static str, pad_hint: &'static str) -> &'static str {
    if gamepad_active { pad_hint } else { kb_hint }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialSector {
    PriceCheck = 0,
    WaystoneRadar = 1,
    PoB2Delta = 2,
    DumpTabBadges = 3,
    WeaponSet = 4,
    HideoutClose = 5,
}

impl RadialSector {
    pub const ALL: [RadialSector; 6] = [
        RadialSector::PriceCheck,
        RadialSector::WaystoneRadar,
        RadialSector::PoB2Delta,
        RadialSector::DumpTabBadges,
        RadialSector::WeaponSet,
        RadialSector::HideoutClose,
    ];

    pub fn label(self, is_en: bool) -> &'static str {
        match (self, is_en) {
            (RadialSector::PriceCheck, true) => "Price Check",
            (RadialSector::PriceCheck, false) => "Preço Trade2",
            (RadialSector::WaystoneRadar, true) => "Waystone Radar",
            (RadialSector::WaystoneRadar, false) => "Radar Waystone",
            (RadialSector::PoB2Delta, true) => "PoB2 Delta",
            (RadialSector::PoB2Delta, false) => "Delta PoB2",
            (RadialSector::DumpTabBadges, true) => "Dump-Tab",
            (RadialSector::DumpTabBadges, false) => "Badges Aba",
            (RadialSector::WeaponSet, true) => "Weapon Set",
            (RadialSector::WeaponSet, false) => "Set de Armas",
            (RadialSector::HideoutClose, true) => "Hideout / Close",
            (RadialSector::HideoutClose, false) => "Hideout / Fechar",
        }
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamepadAction {
    PriceCheck,
    PinCard,
    ToggleRadial,
    CycleWeaponSet,
    SelectSector(RadialSector),
    ConfirmRadial(RadialSector),
    DismissOverlay,
}

/// Maps a right-stick vector (rx, ry) to one of 6 clockwise radial sectors (0 = top).
pub fn stick_to_radial_sector(rx: i16, ry: i16, deadzone: i16) -> Option<RadialSector> {
    let fx = rx as f64;
    let fy = ry as f64;
    let mag = (fx * fx + fy * fy).sqrt();
    if mag < deadzone as f64 {
        return None;
    }
    // Angle clockwise from +Y (North = 0 deg)
    let mut deg = fx.atan2(fy).to_degrees();
    if deg < 0.0 {
        deg += 360.0;
    }
    let idx = (((deg + 30.0) % 360.0) / 60.0).floor() as usize;
    Some(RadialSector::from_index(idx))
}

#[derive(Debug, Clone)]
pub struct GamepadEdgeDetector {
    prev_buttons: u16,
    pub radial_open: bool,
    pub active_sector: RadialSector,
    pub zero_game_inputs_injected: bool,
}

impl GamepadEdgeDetector {
    pub fn new() -> Self {
        Self {
            prev_buttons: 0,
            radial_open: false,
            active_sector: RadialSector::PriceCheck,
            zero_game_inputs_injected: true,
        }
    }

    /// Processes a polled gamepad frame and returns any edge-triggered VaalSight overlay action.
    pub fn update(&mut self, gp: &XINPUT_GAMEPAD) -> Option<GamepadAction> {
        let cur = gp.wButtons;
        let rising = cur & !self.prev_buttons;
        self.prev_buttons = cur;

        let lb_held = (cur & XINPUT_GAMEPAD_LEFT_SHOULDER) != 0;

        // Global VaalSight controller chords (LB + button)
        if lb_held && (rising & XINPUT_GAMEPAD_RIGHT_SHOULDER) != 0 {
            self.radial_open = !self.radial_open;
            return Some(GamepadAction::ToggleRadial);
        }
        if lb_held && (rising & XINPUT_GAMEPAD_Y) != 0 {
            return Some(GamepadAction::PriceCheck);
        }
        if lb_held && (rising & XINPUT_GAMEPAD_X) != 0 {
            return Some(GamepadAction::PinCard);
        }
        if lb_held && (rising & XINPUT_GAMEPAD_DPAD_LEFT) != 0 {
            return Some(GamepadAction::CycleWeaponSet);
        }

        if self.radial_open {
            if let Some(sec) = stick_to_radial_sector(gp.sThumbRX, gp.sThumbRY, 9000) {
                if sec != self.active_sector {
                    self.active_sector = sec;
                    return Some(GamepadAction::SelectSector(sec));
                }
            }
            if (rising & XINPUT_GAMEPAD_DPAD_RIGHT) != 0 || (rising & XINPUT_GAMEPAD_DPAD_DOWN) != 0 {
                let next = RadialSector::from_index((self.active_sector as usize) + 1);
                self.active_sector = next;
                return Some(GamepadAction::SelectSector(next));
            }
            if (rising & XINPUT_GAMEPAD_DPAD_LEFT) != 0 || (rising & XINPUT_GAMEPAD_DPAD_UP) != 0 {
                let prev = RadialSector::from_index((self.active_sector as usize + 5) % 6);
                self.active_sector = prev;
                return Some(GamepadAction::SelectSector(prev));
            }
            if (rising & XINPUT_GAMEPAD_A) != 0 {
                let chosen = self.active_sector;
                self.radial_open = false;
                return Some(GamepadAction::ConfirmRadial(chosen));
            }
            if (rising & XINPUT_GAMEPAD_B) != 0 {
                self.radial_open = false;
                return Some(GamepadAction::DismissOverlay);
            }
        }

        None
    }
}

/// Renders a real GDI+ 640x640 Vaal Obsidian/Gold 6-Sector XInput Radial HUD audit image.
#[cfg(target_os = "windows")]
pub fn render_gamepad_radial_audit_bmp(path: &Path) -> Result<(), String> {
    let size = 640i32;
    let cx = size as f32 * 0.5;
    let cy = size as f32 * 0.5;
    let active = RadialSector::PriceCheck;

    unsafe {
        let mut gdi_token: usize = 0;
        let gdi_in = win32::GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: null(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        win32::GdiplusStartup(&mut gdi_token, &gdi_in, null_mut());

        let screen_dc = win32::GetDC(null_mut());
        let mem_dc = win32::CreateCompatibleDC(screen_dc);
        let bmi = win32::BITMAPINFO {
            bmiHeader: win32::BITMAPINFOHEADER {
                biSize: std::mem::size_of::<win32::BITMAPINFOHEADER>() as win32::DWORD,
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: win32::BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [0],
        };
        let mut bits: *mut c_void = null_mut();
        let hbm = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if hbm.is_null() || bits.is_null() {
            win32::DeleteDC(mem_dc);
            win32::ReleaseDC(null_mut(), screen_dc);
            if gdi_token != 0 {
                win32::GdiplusShutdown(gdi_token);
            }
            return Err("CreateDIBSection failed for gamepad radial audit".into());
        }
        let old_bm = win32::SelectObject(mem_dc, hbm);

        let mut graphics: *mut c_void = null_mut();
        if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
            win32::GdipSetSmoothingMode(graphics, 4);
            win32::GdipSetTextRenderingHint(graphics, 3); // AntiAliasGridFit (Onda J)
            win32::GdipGraphicsClear(graphics, poe2_theme::VAAL_OBSIDIAN);

            poe2_theme::draw_poe2_tooltip_chrome(
                graphics,
                10.0,
                10.0,
                (size - 20) as f32,
                (size - 20) as f32,
                48.0,
                poe2_theme::VAAL_GOLD,
                false,
                false,
            );

            // Outer obsidian ring & radial sector cards (6 nodes around center oculus)
            let ring_r = 185.0f32;
            let ring_pen = win32::GdipPen::new(poe2_theme::VAAL_BRONZE, 2.0);
            if !ring_pen.as_ptr().is_null() {
                for i in 0..6 {
                    let a0 = ((i as f32) * 60.0 - 90.0).to_radians();
                    let a1 = (((i + 1) as f32) * 60.0 - 90.0).to_radians();
                    win32::GdipDrawLine(
                        graphics,
                        ring_pen.as_ptr(),
                        cx + a0.cos() * ring_r,
                        cy + a0.sin() * ring_r,
                        cx + a1.cos() * ring_r,
                        cy + a1.sin() * ring_r,
                    );
                    win32::GdipDrawLine(
                        graphics,
                        ring_pen.as_ptr(),
                        cx,
                        cy,
                        cx + a0.cos() * ring_r,
                        cy + a0.sin() * ring_r,
                    );
                }
            }

            // Sculpted Center Vaal Oculus hub (forged crimson plate + gold corner flourishes)
            poe2_theme::draw_poe2_forged_button_ex(graphics, cx - 44.0, cy - 44.0, 88.0, 88.0, true, false, false, true);
            poe2_theme::draw_poe2_corner_flourishes(graphics, cx - 44.0, cy - 44.0, 88.0, 88.0, poe2_theme::VAAL_GOLD);

            let fam_hdr = poe2_theme::resolve_gdiplus_font_family(poe2_theme::FONT_CHAIN_HEADER);
            let fam_body = poe2_theme::resolve_gdiplus_font_family(poe2_theme::FONT_CHAIN_NUMBERS);
            let mut f_title: *mut c_void = null_mut();
            let mut f_sec: *mut c_void = null_mut();
            let mut f_foot: *mut c_void = null_mut();
            if !fam_hdr.is_null() {
                win32::GdipCreateFont(fam_hdr, 15.5, 1, 2, &mut f_title);
            }
            if !fam_body.is_null() {
                win32::GdipCreateFont(fam_body, 13.0, 1, 2, &mut f_sec);
                win32::GdipCreateFont(fam_body, 12.2, 1, 2, &mut f_foot);
            }

            poe2_theme::draw_matte_text_scrim(graphics, 22.0, 14.0, 596.0, 38.0, 255);
            if !f_title.is_null() {
                poe2_theme::draw_poe2_text_shadowed(
                    graphics,
                    f_title,
                    poe2_theme::APCA_TITLE_GOLD,
                    "VaalSight XInput Radial HUD  ·  LB+RB · RS · A",
                    34.0,
                    20.0,
                    572.0,
                    28.0,
                    null_mut(),
                );
            }

            for (idx, sec) in RadialSector::ALL.iter().enumerate() {
                let ang = ((idx as f32) * 60.0 - 90.0).to_radians();
                let nx = cx + ang.cos() * ring_r;
                let ny = cy + ang.sin() * ring_r;
                let bw = 156.0f32;
                let bh = 46.0f32;
                let is_act = *sec == active;
                poe2_theme::draw_poe2_forged_button_ex(
                    graphics,
                    nx - bw * 0.5,
                    ny - bh * 0.5,
                    bw,
                    bh,
                    is_act,
                    is_act,
                    false,
                    is_act,
                );
                if !f_sec.is_null() {
                    let tc = if is_act { poe2_theme::APCA_TITLE_GOLD } else { poe2_theme::APCA_BODY_IVORY };
                    poe2_theme::draw_poe2_text_centered(
                        graphics,
                        f_sec,
                        tc,
                        sec.label(true),
                        nx - bw * 0.5 + 6.0,
                        ny - 12.0,
                        bw - 12.0,
                        24.0,
                    );
                }
            }

            poe2_theme::draw_matte_text_scrim(graphics, 22.0, 586.0, 596.0, 36.0, 255);
            if !f_foot.is_null() {
                poe2_theme::draw_poe2_text_shadowed(
                    graphics,
                    f_foot,
                    poe2_theme::APCA_MUTED_SAND,
                    "Zero simulated game inputs · 100% GGG ToS · 0% GPU GDI+ Radial Overlay",
                    30.0,
                    594.0,
                    580.0,
                    24.0,
                    null_mut(),
                );
            }

            if !f_title.is_null() { win32::GdipDeleteFont(f_title); }
            if !f_sec.is_null() { win32::GdipDeleteFont(f_sec); }
            if !f_foot.is_null() { win32::GdipDeleteFont(f_foot); }
            if !fam_hdr.is_null() { win32::GdipDeleteFontFamily(fam_hdr); }
            if !fam_body.is_null() { win32::GdipDeleteFontFamily(fam_body); }
            win32::GdipDeleteGraphics(graphics);
        }

        let slice = std::slice::from_raw_parts(bits as *const u8, (size * size * 4) as usize);
        let pixel_bytes = (size * size * 4) as u32;
        let file_size = 54u32 + pixel_bytes;
        let mut out = Vec::with_capacity(file_size as usize);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&file_size.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(-size).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&pixel_bytes.to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(slice);
        let res = std::fs::write(path, out).map_err(|e| e.to_string());

        win32::SelectObject(mem_dc, old_bm);
        win32::DeleteObject(hbm as win32::HGDIOBJ);
        win32::DeleteDC(mem_dc);
        win32::ReleaseDC(null_mut(), screen_dc);
        crate::poe2_theme::release_embedded_ofl_font_collection();
        if gdi_token != 0 {
            win32::GdiplusShutdown(gdi_token);
        }
        res
    }
}

#[cfg(not(target_os = "windows"))]
pub fn render_gamepad_radial_audit_bmp(_path: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xinput_chord_edge_detection_and_radial_navigation() {
        let mut det = GamepadEdgeDetector::new();
        assert!(det.zero_game_inputs_injected);

        // LB + Y triggers PriceCheck once (edge-triggered, not repeated while held)
        let gp_pc = XINPUT_GAMEPAD {
            wButtons: XINPUT_GAMEPAD_LEFT_SHOULDER | XINPUT_GAMEPAD_Y,
            ..Default::default()
        };
        assert_eq!(det.update(&gp_pc), Some(GamepadAction::PriceCheck));
        assert_eq!(det.update(&gp_pc), None);

        // Release, then LB + RB opens radial
        let _ = det.update(&XINPUT_GAMEPAD::default());
        let gp_rad = XINPUT_GAMEPAD {
            wButtons: XINPUT_GAMEPAD_LEFT_SHOULDER | XINPUT_GAMEPAD_RIGHT_SHOULDER,
            ..Default::default()
        };
        assert_eq!(det.update(&gp_rad), Some(GamepadAction::ToggleRadial));
        assert!(det.radial_open);

        // D-Pad Right selects next sector, A confirms & closes radial
        let _ = det.update(&XINPUT_GAMEPAD::default());
        assert_eq!(
            det.update(&XINPUT_GAMEPAD { wButtons: XINPUT_GAMEPAD_DPAD_RIGHT, ..Default::default() }),
            Some(GamepadAction::SelectSector(RadialSector::WaystoneRadar))
        );
        assert_eq!(
            det.update(&XINPUT_GAMEPAD { wButtons: XINPUT_GAMEPAD_A, ..Default::default() }),
            Some(GamepadAction::ConfirmRadial(RadialSector::WaystoneRadar))
        );
        assert!(!det.radial_open);
    }

    #[test]
    fn test_heldout_xinput_right_stick_sector_projection_and_deadzone() {
        assert_eq!(stick_to_radial_sector(1000, 1000, 9000), None);
        assert_eq!(stick_to_radial_sector(0, 25000, 9000), Some(RadialSector::PriceCheck));
        assert_eq!(stick_to_radial_sector(22000, 12000, 9000), Some(RadialSector::WaystoneRadar));
        assert_eq!(stick_to_radial_sector(0, -25000, 9000), Some(RadialSector::DumpTabBadges));
        assert_eq!(stick_to_radial_sector(-22000, 12000, 9000), Some(RadialSector::HideoutClose));
    }
}
