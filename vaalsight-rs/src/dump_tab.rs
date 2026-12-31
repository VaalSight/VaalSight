#![allow(dead_code)]
//! Stash / Merchant Dump-Tab Bulk Grid Badges Engine (12x12 Standard & 24x24 Quad).
//! Visual-only price-tier overlay (100% GGG ToS compliant: zero automated clicks/inputs).
//! Integrates with Merchant cadence repricing (Divine -> Chaos -> Exalt).

use crate::poe2_theme;
#[cfg(target_os = "windows")]
use crate::win32;
#[cfg(target_os = "windows")]
use std::ffi::c_void;
use std::path::Path;
#[cfg(target_os = "windows")]
use std::ptr::{null, null_mut};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StashTabKind {
    Standard12x12,
    Quad24x24,
}

impl StashTabKind {
    pub fn grid_dim(self) -> u8 {
        match self {
            StashTabKind::Standard12x12 => 12,
            StashTabKind::Quad24x24 => 24,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTier {
    JackpotDiv, // >= 1.0 Divine (Ruby + Burnished Gold)
    HighEx,     // >= 20 Exalted (PoE2 Rare Gold)
    MidEx,      // >= 5 Exalted (PoE2 Gem Teal/Cyan)
    BulkLow,    // < 5 Exalted (Muted Currency Tan)
}

impl BadgeTier {
    pub fn argb_bg(self) -> u32 {
        match self {
            BadgeTier::JackpotDiv => 0xE88F_111B,
            BadgeTier::HighEx => 0xE07A_5212,
            BadgeTier::MidEx => 0xDD13_5E63,
            BadgeTier::BulkLow => 0xCC24_2428,
        }
    }

    pub fn argb_border(self) -> u32 {
        match self {
            BadgeTier::JackpotDiv => poe2_theme::VAAL_GOLD,
            BadgeTier::HighEx => poe2_theme::RARITY_RARE,
            BadgeTier::MidEx => poe2_theme::RARITY_GEM,
            BadgeTier::BulkLow => poe2_theme::APCA_LABEL_WARM,
        }
    }

    pub fn argb_text(self) -> u32 {
        match self {
            BadgeTier::JackpotDiv => poe2_theme::VAAL_BONE_SPARK,
            BadgeTier::HighEx => poe2_theme::RARITY_RARE,
            BadgeTier::MidEx => 0xFFC4_F7F4,
            BadgeTier::BulkLow => poe2_theme::MOD_VALUE,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct StashBounds {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone)]
pub struct DumpTabItemInput {
    pub name: String,
    pub col: u8,
    pub row: u8,
    pub w_cells: u8,
    pub h_cells: u8,
    pub median_ex: f64,
    pub hours_listed: f64,
}

#[derive(Debug, Clone)]
pub struct DumpTabBadge {
    pub name: String,
    pub rect: CellRect,
    pub label: String,
    pub tier: BadgeTier,
    pub effective_ex: f64,
    pub cadence_discounted: bool,
}

#[derive(Debug, Clone)]
pub struct DumpTabPlan {
    pub tab_kind: StashTabKind,
    pub badges: Vec<DumpTabBadge>,
    pub total_estimated_ex: f64,
    pub total_estimated_div: f64,
    pub jackpot_count: usize,
    pub tos_automated_clicks: usize, // Always 0 (strict GGG ToS guarantee)
}

pub fn classify_badge_tier(median_ex: f64, div_in_ex: f64) -> BadgeTier {
    let div_rate = div_in_ex.max(1.0);
    if median_ex >= div_rate {
        BadgeTier::JackpotDiv
    } else if median_ex >= 20.0 {
        BadgeTier::HighEx
    } else if median_ex >= 5.0 {
        BadgeTier::MidEx
    } else {
        BadgeTier::BulkLow
    }
}

pub fn format_badge_price(median_ex: f64, div_in_ex: f64) -> String {
    let div_rate = div_in_ex.max(1.0);
    if median_ex >= div_rate {
        let d = median_ex / div_rate;
        if d >= 10.0 {
            format!("{:.0}d", d)
        } else {
            format!("{:.1}d", d)
        }
    } else if median_ex >= 1.0 {
        format!("{:.0}e", median_ex.round())
    } else {
        "<1e".to_string()
    }
}

/// Projects (col, row, w_cells, h_cells) onto pixel coordinates inside `bounds`.
pub fn compute_cell_rect(
    bounds: StashBounds,
    tab_kind: StashTabKind,
    col: u8,
    row: u8,
    w_cells: u8,
    h_cells: u8,
) -> Option<CellRect> {
    let dim = tab_kind.grid_dim();
    if col >= dim || row >= dim || w_cells == 0 || h_cells == 0 {
        return None;
    }
    let cw = bounds.width as f64 / dim as f64;
    let ch = bounds.height as f64 / dim as f64;
    let clamped_w = w_cells.min(dim.saturating_sub(col));
    let clamped_h = h_cells.min(dim.saturating_sub(row));
    Some(CellRect {
        x: bounds.left + (col as f64 * cw).round() as i32,
        y: bounds.top + (row as f64 * ch).round() as i32,
        w: (clamped_w as f64 * cw).round().max(1.0) as i32,
        h: (clamped_h as f64 * ch).round().max(1.0) as i32,
    })
}

/// Builds a complete visual-only Dump-Tab pricing badge plan with optional Merchant cadence decay.
pub fn build_dump_tab_plan(
    bounds: StashBounds,
    tab_kind: StashTabKind,
    items: &[DumpTabItemInput],
    div_in_ex: f64,
) -> DumpTabPlan {
    let div_rate = div_in_ex.max(1.0);
    let mut badges = Vec::new();
    let mut total_ex = 0.0;
    let mut jackpot_count = 0usize;

    for it in items {
        let Some(rect) = compute_cell_rect(bounds, tab_kind, it.col, it.row, it.w_cells, it.h_cells)
        else {
            continue;
        };
        // Merchant cadence gentle decay: -10% after 24h, -20% after 48h
        let (eff_ex, discounted) = if it.hours_listed >= 48.0 {
            ((it.median_ex * 0.80).max(1.0), true)
        } else if it.hours_listed >= 24.0 {
            ((it.median_ex * 0.90).max(1.0), true)
        } else {
            (it.median_ex.max(0.0), false)
        };
        let tier = classify_badge_tier(eff_ex, div_rate);
        if tier == BadgeTier::JackpotDiv {
            jackpot_count += 1;
        }
        total_ex += eff_ex;
        let label = format_badge_price(eff_ex, div_rate);
        badges.push(DumpTabBadge {
            name: it.name.clone(),
            rect,
            label,
            tier,
            effective_ex: eff_ex,
            cadence_discounted: discounted,
        });
    }

    DumpTabPlan {
        tab_kind,
        badges,
        total_estimated_ex: total_ex,
        total_estimated_div: total_ex / div_rate,
        jackpot_count,
        tos_automated_clicks: 0,
    }
}

/// Renders a real GDI+ visual audit BMP of a 12x12 PoE 2 Dump-Tab with live price badges.
#[cfg(target_os = "windows")]
pub fn render_dump_tab_audit_bmp(path: &Path) -> Result<(), String> {
    let width = 760i32;
    let height = 780i32;
    let bounds = StashBounds {
        left: 38,
        top: 86,
        width: 684,
        height: 624,
    };
    let sample_items = vec![
        DumpTabItemInput { name: "Astramentis".into(), col: 0, row: 0, w_cells: 1, h_cells: 1, median_ex: 16200.0, hours_listed: 2.0 },
        DumpTabItemInput { name: "Stormrender Crossbow".into(), col: 2, row: 0, w_cells: 2, h_cells: 4, median_ex: 480.0, hours_listed: 4.0 },
        DumpTabItemInput { name: "Expert Hexer's Robe".into(), col: 5, row: 0, w_cells: 2, h_cells: 3, median_ex: 165.0, hours_listed: 26.0 },
        DumpTabItemInput { name: "Waystone T15".into(), col: 8, row: 0, w_cells: 1, h_cells: 1, median_ex: 18.0, hours_listed: 1.0 },
        DumpTabItemInput { name: "Soul Core of Azcapa".into(), col: 10, row: 1, w_cells: 1, h_cells: 1, median_ex: 95.0, hours_listed: 3.0 },
        DumpTabItemInput { name: "Breach Ring i82".into(), col: 1, row: 5, w_cells: 1, h_cells: 1, median_ex: 42.0, hours_listed: 50.0 },
        DumpTabItemInput { name: "Expert Stone Greaves".into(), col: 4, row: 5, w_cells: 2, h_cells: 2, median_ex: 24.0, hours_listed: 6.0 },
        DumpTabItemInput { name: "Low Rare Belt".into(), col: 7, row: 6, w_cells: 2, h_cells: 1, median_ex: 2.0, hours_listed: 12.0 },
        DumpTabItemInput { name: "Ruby Jewel".into(), col: 10, row: 7, w_cells: 1, h_cells: 1, median_ex: 12.0, hours_listed: 5.0 },
        DumpTabItemInput { name: "Headhunter".into(), col: 2, row: 9, w_cells: 2, h_cells: 1, median_ex: 8400.0, hours_listed: 1.0 },
    ];
    let plan = build_dump_tab_plan(bounds, StashTabKind::Standard12x12, &sample_items, 120.0);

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
                biWidth: width,
                biHeight: -height,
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
            return Err("CreateDIBSection failed for dump_tab audit".into());
        }
        let old_bm = win32::SelectObject(mem_dc, hbm);

        let mut graphics: *mut c_void = null_mut();
        if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
            win32::GdipSetSmoothingMode(graphics, 4);
            win32::GdipSetTextRenderingHint(graphics, 3); // AntiAliasGridFit (Onda J)
            win32::GdipGraphicsClear(graphics, poe2_theme::CHROME_BG_SOLID);

            poe2_theme::draw_poe2_tooltip_chrome(
                graphics,
                8.0,
                8.0,
                (width - 16) as f32,
                (height - 16) as f32,
                56.0,
                poe2_theme::VAAL_GOLD,
                false,
                false,
            );

            // Recessed PoE 2 Stash Well + 12x12 beveled slot grid
            poe2_theme::draw_poe2_recessed_well(
                graphics,
                bounds.left as f32,
                bounds.top as f32,
                bounds.width as f32,
                bounds.height as f32,
                Some(poe2_theme::VAAL_BRONZE),
            );
            let grid_sh = win32::GdipPen::new(0xFF06_0504, 1.0);
            let grid_hi = win32::GdipPen::new(0xFF28_231C, 1.0);
            if !grid_sh.as_ptr().is_null() && !grid_hi.as_ptr().is_null() {
                let cw = bounds.width as f32 / 12.0;
                let ch = bounds.height as f32 / 12.0;
                for i in 1..12 {
                    let gx = bounds.left as f32 + i as f32 * cw;
                    let gy = bounds.top as f32 + i as f32 * ch;
                    win32::GdipDrawLine(graphics, grid_sh.as_ptr(), gx, bounds.top as f32 + 1.0, gx, (bounds.top + bounds.height) as f32 - 1.0);
                    win32::GdipDrawLine(graphics, grid_hi.as_ptr(), gx + 1.0, bounds.top as f32 + 1.0, gx + 1.0, (bounds.top + bounds.height) as f32 - 1.0);
                    win32::GdipDrawLine(graphics, grid_sh.as_ptr(), bounds.left as f32 + 1.0, gy, (bounds.left + bounds.width) as f32 - 1.0, gy);
                    win32::GdipDrawLine(graphics, grid_hi.as_ptr(), bounds.left as f32 + 1.0, gy + 1.0, (bounds.left + bounds.width) as f32 - 1.0, gy + 1.0);
                }
            }

            let fam_hdr = poe2_theme::resolve_gdiplus_font_family(poe2_theme::FONT_CHAIN_HEADER);
            let fam_num = poe2_theme::resolve_gdiplus_font_family(poe2_theme::FONT_CHAIN_NUMBERS);
            let mut f_title: *mut c_void = null_mut();
            let mut f_badge: *mut c_void = null_mut();
            let mut f_foot: *mut c_void = null_mut();
            if !fam_hdr.is_null() {
                win32::GdipCreateFont(fam_hdr, 16.0, 1, 2, &mut f_title);
            }
            if !fam_num.is_null() {
                win32::GdipCreateFont(fam_num, 12.0, 1, 2, &mut f_badge);
                win32::GdipCreateFont(fam_num, 12.2, 1, 2, &mut f_foot);
            }

            let mut sfmt: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sfmt) == 0 && !sfmt.is_null() {
                win32::GdipSetStringFormatTrimming(sfmt, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                win32::GdipSetStringFormatLineAlign(sfmt, win32::STRING_ALIGNMENT_CENTER);
            }

            poe2_theme::draw_matte_text_scrim(graphics, 22.0, 16.0, 716.0, 38.0, 255);
            if !f_title.is_null() {
                let hdr = format!(
                    "VaalSight Dump-Tab Badges (12x12)  ·  Total {:.1} Div ({} Jackpots)",
                    plan.total_estimated_div, plan.jackpot_count
                );
                poe2_theme::draw_poe2_text_shadowed(graphics, f_title, poe2_theme::APCA_TITLE_GOLD, &hdr, 34.0, 20.0, 692.0, 30.0, sfmt);
            }

            // Draw item tiles & forged live price badges
            for b in &plan.badges {
                let bx = (b.rect.x + 2) as f32;
                let by = (b.rect.y + 2) as f32;
                let bw = (b.rect.w - 4).max(4) as f32;
                let bh = (b.rect.h - 4).max(4) as f32;
                let fill = win32::GdipBrush::solid(b.tier.argb_bg());
                if !fill.as_ptr().is_null() {
                    win32::GdipFillRectangle(graphics, fill.as_ptr(), bx, by, bw, bh);
                }
                let p_hi = win32::GdipPen::new(0x77FF_F2D8, 1.0);
                if !p_hi.as_ptr().is_null() {
                    win32::GdipDrawLine(graphics, p_hi.as_ptr(), bx + 1.0, by + 1.0, bx + bw - 1.0, by + 1.0);
                    win32::GdipDrawLine(graphics, p_hi.as_ptr(), bx + 1.0, by + 1.0, bx + 1.0, by + bh - 1.0);
                }
                let pen = win32::GdipPen::new(b.tier.argb_border(), 1.6);
                if !pen.as_ptr().is_null() {
                    win32::GdipDrawRectangle(graphics, pen.as_ptr(), bx, by, bw, bh);
                }
                if !f_badge.is_null() {
                    let tag = if b.cadence_discounted {
                        format!("{}*", b.label)
                    } else {
                        b.label.clone()
                    };
                    poe2_theme::draw_poe2_text_shadowed(
                        graphics,
                        f_badge,
                        b.tier.argb_text(),
                        &tag,
                        (b.rect.x + 5) as f32,
                        (b.rect.y + 4) as f32,
                        (b.rect.w - 10).max(16) as f32,
                        22.0,
                        sfmt,
                    );
                }
            }

            poe2_theme::draw_matte_text_scrim(graphics, 22.0, 724.0, 716.0, 38.0, 255);
            if !f_foot.is_null() {
                let foot = format!("Visual-only 1-click ToS · *Merchant 24h+ cadence decay · {}", poe2_theme::GGG_DISCLAIMER_EN);
                poe2_theme::draw_poe2_text_shadowed(graphics, f_foot, poe2_theme::APCA_MUTED_SAND, &foot, 30.0, 731.0, 700.0, 24.0, sfmt);
            }

            if !sfmt.is_null() { win32::GdipDeleteStringFormat(sfmt); }

            if !f_title.is_null() { win32::GdipDeleteFont(f_title); }
            if !f_badge.is_null() { win32::GdipDeleteFont(f_badge); }
            if !f_foot.is_null() { win32::GdipDeleteFont(f_foot); }
            if !fam_hdr.is_null() { win32::GdipDeleteFontFamily(fam_hdr); }
            if !fam_num.is_null() { win32::GdipDeleteFontFamily(fam_num); }
            win32::GdipDeleteGraphics(graphics);
        }

        let slice = std::slice::from_raw_parts(bits as *const u8, (width * height * 4) as usize);
        let res = write_bmp_32(path, width, height, slice);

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
pub fn render_dump_tab_audit_bmp(_path: &Path) -> Result<(), String> {
    Ok(())
}

fn write_bmp_32(path: &Path, width: i32, height: i32, bgra: &[u8]) -> Result<(), String> {
    let pixel_bytes = (width * height * 4) as u32;
    let file_size = 54u32 + pixel_bytes;
    let mut out = Vec::with_capacity(file_size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&(-height).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&pixel_bytes.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(bgra);
    std::fs::write(path, out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dump_tab_grid_projection_and_badge_tiers() {
        let bounds = StashBounds { left: 100, top: 200, width: 480, height: 480 };
        let r12 = compute_cell_rect(bounds, StashTabKind::Standard12x12, 3, 4, 2, 3)
            .expect("valid 12x12 cell");
        assert_eq!(r12, CellRect { x: 220, y: 360, w: 80, h: 120 });

        let r24 = compute_cell_rect(bounds, StashTabKind::Quad24x24, 12, 12, 2, 2)
            .expect("valid 24x24 cell");
        assert_eq!(r24, CellRect { x: 340, y: 440, w: 40, h: 40 });

        assert_eq!(classify_badge_tier(150.0, 120.0), BadgeTier::JackpotDiv);
        assert_eq!(classify_badge_tier(25.0, 120.0), BadgeTier::HighEx);
        assert_eq!(classify_badge_tier(8.0, 120.0), BadgeTier::MidEx);
        assert_eq!(classify_badge_tier(2.0, 120.0), BadgeTier::BulkLow);
    }

    #[test]
    fn test_heldout_dump_tab_cadence_decay_and_tos_zero_clicks() {
        let bounds = StashBounds { left: 0, top: 0, width: 240, height: 240 };
        let items = vec![
            DumpTabItemInput { name: "Div Item".into(), col: 0, row: 0, w_cells: 1, h_cells: 1, median_ex: 240.0, hours_listed: 2.0 },
            DumpTabItemInput { name: "Stale 48h".into(), col: 1, row: 0, w_cells: 1, h_cells: 1, median_ex: 100.0, hours_listed: 50.0 },
            DumpTabItemInput { name: "OutOfBounds".into(), col: 20, row: 0, w_cells: 1, h_cells: 1, median_ex: 50.0, hours_listed: 1.0 },
        ];
        let plan = build_dump_tab_plan(bounds, StashTabKind::Standard12x12, &items, 120.0);
        assert_eq!(plan.badges.len(), 2);
        assert_eq!(plan.jackpot_count, 1);
        assert_eq!(plan.tos_automated_clicks, 0);
        assert!((plan.badges[1].effective_ex - 80.0).abs() < 0.01);
        assert!(plan.badges[1].cadence_discounted);
        assert_eq!(format_badge_price(240.0, 120.0), "2.0d");
    }
}
