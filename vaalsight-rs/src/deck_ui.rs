//! Standalone Native Win32 + GDI+ ARPG Command Deck & Launcher for VaalSight.
//! ZERO Microsoft Edge, ZERO Chromium, ZERO WebView2, ZERO GPU/VRAM context.
//! Authentic Path of Exile 2 visual language: 0px sharp obsidian/stone frames,
//! 1px tarnished brass hairlines, Fontin/Georgia serif headers, tabular keycaps,
//! zero glossy gradients, zero nested rounded cards, 100% single-locale EN/PT-BR.

use crate::data;
use crate::installer;
use crate::poe2;
use crate::state::AppState;
use crate::win32;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

static DECK_STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();
static DECK_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static ACTIVE_TAB: AtomicUsize = AtomicUsize::new(0); // 0=Home, 1=Items/Trade2, 2=Session, 3=Regex, 4=Acts, 5=Setup
static HOVER_ID: AtomicI32 = AtomicI32::new(-1);
static FOCUSED_IDX: AtomicI32 = AtomicI32::new(-1);
static MOUSE_TRACKING: AtomicBool = AtomicBool::new(false);
static SCROLL_Y: AtomicI32 = AtomicI32::new(0);
static WHEEL_ACCUM: Mutex<win32::WheelAccumulator> = Mutex::new(win32::WheelAccumulator::new_const());
static TRADE_MODE: AtomicUsize = AtomicUsize::new(0); // 0=similar, 1=exact, 2=base
static STATUS_NOTE: Mutex<Option<String>> = Mutex::new(None);

// Authentic PoE 2 ARPG Palette Tokens (ARGB — APCA Lc >= 75 calibrated)
const C_OBSIDIAN: u32 = 0xFF0C_0B0A;
#[allow(dead_code)]
const C_PANEL: u32 = 0xFF15_1310;
const C_PANEL_HOVER: u32 = 0xFF1C_1914;
const C_DIVIDER: u32 = 0xFF4A_3D2A;
const C_BRASS: u32 = 0xFFFF_F0B2;
const C_BTN_GOLD: u32 = 0xFFE8_D3A0;
const C_INK: u32 = 0xFFFF_FCF6;
const C_INK_SUB: u32 = 0xFFEB_E1CE;
const C_INK_MUTED: u32 = 0xFFD8_CDB8;
const C_EMERALD: u32 = 0xFF8E_F2B4;
const C_CRIMSON: u32 = 0xFFFF_A8A0;
const C_CRIMSON_BG: u32 = 0xFF24_1110;
const C_RARE: u32 = 0xFFFF_FF8C;
const C_MAGIC: u32 = 0xFFB4_CAFF;
const C_UNIQUE: u32 = 0xFFF0_A864;

#[derive(Clone)]
struct HitZone {
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

static HIT_ZONES: Mutex<Vec<HitZone>> = Mutex::new(Vec::new());

const ID_TAB_BASE: i32 = 100; // 100..105
const ID_LANG_PT: i32 = 200;
const ID_LANG_EN: i32 = 201;
const ID_LEAGUE_NEXT: i32 = 202;
const ID_HOME_COLORBLIND: i32 = 203;
const ID_HOME_HUD_DENSITY: i32 = 204;
const ID_BTN_ANALYZER: i32 = 300;
const ID_BTN_TRAY: i32 = 301;
const ID_BTN_INSTALL: i32 = 302;
const ID_BTN_UNINSTALL: i32 = 303;
const ID_BTN_COPY_REGEX: i32 = 304;
const ID_BTN_SYNC_ECON: i32 = 305;
const ID_BTN_OPEN_TRADE2: i32 = 306;
const ID_BTN_COPY_WHISPER: i32 = 307;
const ID_BTN_TRADE_MODE: i32 = 308;
const ID_BTN_TOOLTIP_ALIGN: i32 = 309;
const ID_BTN_TOOLTIP_SCALE: i32 = 310;
const ID_BTN_CAPTURE_SAFE: i32 = 311;
const ID_BTN_EXPERT_MODE: i32 = 312;
const ID_BTN_CLOUDFLARE_RECOVER: i32 = 313;
const ID_ACT_REWARD_BASE: i32 = 400;
const ID_REGEX_PRESET_BASE: i32 = 500;

fn create_font_family_prefer(names: &[&str]) -> *mut c_void {
    unsafe {
        for n in names {
            let w = win32::to_wide(n);
            let mut fam: *mut c_void = null_mut();
            if win32::GdipCreateFontFamilyFromName(w.as_ptr(), null_mut(), &mut fam) == 0 && !fam.is_null() {
                return fam;
            }
        }
        null_mut()
    }
}

fn fill_rect(g: *mut c_void, color: u32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut br: *mut c_void = null_mut();
        win32::GdipCreateSolidFill(color, &mut br);
        win32::GdipFillRectangle(g, br, x, y, w, h);
        win32::GdipDeleteBrush(br);
    }
}

fn stroke_rect(g: *mut c_void, color: u32, thickness: f32, x: f32, y: f32, w: f32, h: f32) {
    unsafe {
        let mut pen: *mut c_void = null_mut();
        win32::GdipCreatePen1(color, thickness, 2, &mut pen);
        win32::GdipDrawRectangle(g, pen, x, y, w, h);
        win32::GdipDeletePen(pen);
    }
}

fn draw_line(g: *mut c_void, color: u32, thickness: f32, x1: f32, y1: f32, x2: f32, y2: f32) {
    unsafe {
        let mut pen: *mut c_void = null_mut();
        win32::GdipCreatePen1(color, thickness, 2, &mut pen);
        win32::GdipDrawLine(g, pen, x1, y1, x2, y2);
        win32::GdipDeletePen(pen);
    }
}

fn draw_text(g: *mut c_void, font: *mut c_void, color: u32, text: &str, x: f32, y: f32, w: f32, h: f32) {
    if font.is_null() || text.is_empty() || w <= 2.0 {
        return;
    }
    unsafe {
        let mut fmt: *mut c_void = null_mut();
        if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut fmt) == 0 && !fmt.is_null() {
            win32::GdipSetStringFormatTrimming(fmt, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
            win32::GdipSetStringFormatLineAlign(fmt, win32::STRING_ALIGNMENT_CENTER);
        }
        // Dark ink on bright gold plaque uses subtle light emboss; light ink on obsidian uses PoE 2 1px black drop-shadow
        let lum = ((color >> 16) & 0xFF) + ((color >> 8) & 0xFF) + (color & 0xFF);
        if lum < 96 {
            let mut br_hi: *mut c_void = null_mut();
            let mut br: *mut c_void = null_mut();
            win32::GdipCreateSolidFill(0x66FF_F2C8, &mut br_hi);
            win32::GdipCreateSolidFill(color, &mut br);
            let wt = win32::to_wide(text);
            let r_hi = win32::RectF { X: x, Y: y + 1.0, Width: w, Height: h };
            let r = win32::RectF { X: x, Y: y, Width: w, Height: h };
            win32::GdipDrawString(g, wt.as_ptr(), (wt.len() - 1) as i32, font, &r_hi, fmt, br_hi);
            win32::GdipDrawString(g, wt.as_ptr(), (wt.len() - 1) as i32, font, &r, fmt, br);
            win32::GdipDeleteBrush(br_hi);
            win32::GdipDeleteBrush(br);
        } else {
            crate::poe2_theme::draw_poe2_text_shadowed(g, font, color, text, x, y, w, h, fmt);
        }
        if !fmt.is_null() {
            win32::GdipDeleteStringFormat(fmt);
        }
    }
}

#[allow(dead_code)]
fn draw_corner_brackets(g: *mut c_void, x: f32, y: f32, w: f32, h: f32, len: f32, color: u32) {
    // Top-left
    draw_line(g, color, 1.5, x, y, x + len, y);
    draw_line(g, color, 1.5, x, y, x, y + len);
    // Top-right
    draw_line(g, color, 1.5, x + w - len, y, x + w, y);
    draw_line(g, color, 1.5, x + w, y, x + w, y + len);
    // Bottom-left
    draw_line(g, color, 1.5, x, y + h, x + len, y + h);
    draw_line(g, color, 1.5, x, y + h - len, x, y + h);
    // Bottom-right
    draw_line(g, color, 1.5, x + w - len, y + h, x + w, y + h);
    draw_line(g, color, 1.5, x + w, y + h - len, x + w, y + h);
}

fn collect_campaign_rewards(is_en: bool) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let crate::json_mini::JVal::Arr(acts) = data::campaign_acts() {
        for (act_i, act) in acts.iter().enumerate() {
            if let Some(crate::json_mini::JVal::Arr(zones)) = act.get("zones") {
                for z in zones {
                    let zname = z
                        .get("names")
                        .and_then(|n| n.get_str(if is_en { "en" } else { "pt_br" }))
                        .unwrap_or("Zone");
                    if let Some(crate::json_mini::JVal::Arr(rews)) = z.get("permanent_rewards") {
                        for r in rews {
                            let id = r.get_str("id").unwrap_or("");
                            let boss = r.get_str("boss").unwrap_or("");
                            let rew = r.get_str("reward").unwrap_or("");
                            if !id.is_empty() {
                                out.push((
                                    id.to_string(),
                                    format!("A{} · {} — {} ({})", act_i + 1, zname, boss, rew),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn paint_deck_surface(
    g: *mut c_void,
    w: i32,
    h: i32,
    st: &AppState,
    tab: usize,
    hover_id: i32,
    dpi_scale: f32,
    scroll_y: i32,
    record_hits: bool,
) {
    let is_en = st.lang == "en";
    let sc = dpi_scale.clamp(1.0, 2.25);
    let wf = w as f32;
    let hf = h as f32;

    if record_hits {
        if let Ok(mut hz) = HIT_ZONES.lock() {
            hz.clear();
        }
    }
    unsafe {
        win32::GdipSetSmoothingMode(g, 4);
        // AntiAlias (4) for crisp, halo-free text on dark basalt & obsidian surfaces
        win32::GdipSetTextRenderingHint(g, 4);
        win32::GdipGraphicsClear(g, C_OBSIDIAN);
    }

    let push_hit = |id: i32, x: i32, y: i32, bw: i32, bh: i32| {
        if record_hits {
            if let Ok(mut hz) = HIT_ZONES.lock() {
                hz.push(HitZone { id, x, y, w: bw, h: bh });
            }
        }
    };

    // Resolve embedded SIL OFL 1.1 Cinzel (headers/titles) + Alegreya SC (tabs/labels) + system sans/mono
    let fam_serif = unsafe { crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_HEADER) };
    let fam_sc = unsafe { crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_BODY) };
    let fam_sans = create_font_family_prefer(&["Segoe UI", "Arial"]);
    let fam_mono = create_font_family_prefer(&["Cascadia Mono", "Consolas", "Courier New"]);

    unsafe {
        let mut f_brand: *mut c_void = null_mut();
        let mut f_sec: *mut c_void = null_mut();
        let mut f_tab: *mut c_void = null_mut();
        let mut f_body: *mut c_void = null_mut();
        let mut f_body_b: *mut c_void = null_mut();
        let mut f_sub: *mut c_void = null_mut();
        let mut f_mono: *mut c_void = null_mut();

        let vw = w.max(800) as u32;
        let vh = h.max(600) as u32;
        let sp = (sc * 100.0).round() as u32;
        if !fam_serif.is_null() {
            win32::GdipCreateFont(fam_serif, deck_clamped_font_px(18.0, vw, vh, sp), 0, 2, &mut f_brand);
            win32::GdipCreateFont(fam_serif, deck_clamped_font_px(13.5, vw, vh, sp), 0, 2, &mut f_sec);
        }
        if !fam_sans.is_null() {
            win32::GdipCreateFont(fam_sans, deck_clamped_font_px(13.0, vw, vh, sp), 1, 2, &mut f_tab);
            win32::GdipCreateFont(fam_sans, deck_clamped_font_px(13.4, vw, vh, sp), 0, 2, &mut f_body);
            win32::GdipCreateFont(fam_sans, deck_clamped_font_px(13.4, vw, vh, sp), 1, 2, &mut f_body_b);
            win32::GdipCreateFont(fam_sans, deck_clamped_font_px(12.4, vw, vh, sp), 0, 2, &mut f_sub);
        } else if !fam_sc.is_null() {
            win32::GdipCreateFont(fam_sc, deck_clamped_font_px(13.0, vw, vh, sp), 1, 2, &mut f_tab);
        }
        if !fam_mono.is_null() {
            win32::GdipCreateFont(fam_mono, deck_clamped_font_px(12.4, vw, vh, sp), 0, 2, &mut f_mono);
        }

        let s = |v: f32| v * sc;

        // ── Chiseled 256x256 Dark Basalt Stone Outer Frame (Onda I PoE 2 Materiality) ──
        crate::poe2_theme::draw_poe2_stone_frame(g, 0.0, 0.0, wf, hf, 55);

        // ── Top Header Strip: Centered Brushed-Gold VAALSIGHT Cartouche + Crimson Enamel X ──
        fill_rect(g, 0xCC0D_0B09, s(4.0), s(4.0), wf - s(8.0), s(48.0));
        draw_line(g, 0xFF7C_643A, 1.4 * sc, s(4.0), s(52.0), wf - s(4.0), s(52.0));

        // Quiet top-left PT | EN toggle
        let pt_col = if !is_en { C_BRASS } else { C_INK_MUTED };
        let en_col = if is_en { C_BRASS } else { C_INK_MUTED };
        draw_text(g, if !is_en { f_body_b } else { f_sub }, pt_col, "PT", s(18.0), s(17.0), s(26.0), s(22.0));
        draw_text(g, f_sub, C_DIVIDER, "|", s(44.0), s(17.0), s(12.0), s(22.0));
        draw_text(g, if is_en { f_body_b } else { f_sub }, en_col, "EN", s(54.0), s(17.0), s(26.0), s(22.0));
        push_hit(ID_LANG_PT, s(14.0) as i32, s(10.0) as i32, s(30.0) as i32, s(32.0) as i32);
        push_hit(ID_LANG_EN, s(50.0) as i32, s(10.0) as i32, s(30.0) as i32, s(32.0) as i32);

        // Refined PoE 2 dark-obsidian title crest with antique-gold hairline & real VaalSight icon
        let plaque_w = (wf * 0.36).clamp(s(220.0), s(360.0));
        let plaque_h = s(34.0);
        let plaque_x = (wf - plaque_w) * 0.5;
        let plaque_y = s(10.0);
        fill_rect(g, 0xFF14_110D, plaque_x, plaque_y, plaque_w, plaque_h);
        draw_line(g, 0xFF9C_7E48, 1.3 * sc, plaque_x, plaque_y, plaque_x + plaque_w, plaque_y);
        draw_line(g, 0xFF9C_7E48, 1.3 * sc, plaque_x, plaque_y + plaque_h, plaque_x + plaque_w, plaque_y + plaque_h);
        draw_line(g, 0xFF6B_5530, 1.2 * sc, plaque_x, plaque_y, plaque_x, plaque_y + plaque_h);
        draw_line(g, 0xFF6B_5530, 1.2 * sc, plaque_x + plaque_w, plaque_y, plaque_x + plaque_w, plaque_y + plaque_h);
        let icon_sz = s(22.0).round() as i32;
        let hicon = win32::load_app_icon();
        if !hicon.is_null() {
            let mut gp_bmp: *mut c_void = null_mut();
            if win32::GdipCreateBitmapFromHICON(hicon, &mut gp_bmp) == 0 && !gp_bmp.is_null() {
                let text_est_w = s(148.0);
                let total_w = icon_sz as f32 + s(8.0) + text_est_w;
                let ix = (plaque_x + (plaque_w - total_w) * 0.5).round() as i32;
                let iy = (plaque_y + (plaque_h - icon_sz as f32) * 0.5).round() as i32;
                win32::GdipDrawImageRectI(g, gp_bmp, ix, iy, icon_sz, icon_sz);
                win32::GdipDisposeImage(gp_bmp);
                let tx = ix as f32 + icon_sz as f32 + s(8.0);
                crate::poe2_theme::draw_poe2_text_centered(
                    g,
                    f_brand,
                    0xFFE8_C97E,
                    "VAALSIGHT",
                    tx,
                    plaque_y,
                    text_est_w,
                    plaque_h,
                );
            } else {
                crate::poe2_theme::draw_poe2_text_centered(g, f_brand, 0xFFE8_C97E, "VAALSIGHT", plaque_x, plaque_y, plaque_w, plaque_h);
            }
            win32::DestroyIcon(hicon);
        } else {
            crate::poe2_theme::draw_poe2_text_centered(g, f_brand, 0xFFE8_C97E, "VAALSIGHT", plaque_x, plaque_y, plaque_w, plaque_h);
        }

        // Top-right circular crimson enamel X close button
        let close_r = s(13.0);
        let close_cx = wf - s(26.0);
        let close_cy = s(27.0);
        crate::poe2_theme::draw_poe2_crimson_close_btn(g, close_cx, close_cy, close_r, hover_id == ID_BTN_TRAY);
        push_hit(ID_BTN_TRAY, (close_cx - close_r - 2.0) as i32, (close_cy - close_r - 2.0) as i32, (close_r * 2.0 + 4.0) as i32, (close_r * 2.0 + 4.0) as i32);

        // ── Main Content Well Geometry + 6 Beveled Trapezoidal Stone Tabs ──
        let pad = s(20.0).round() as i32;
        let fx = pad as f32;
        let tab_y = s(58.0);
        let tab_h = s(28.0);
        let fy = tab_y + tab_h;
        let fw = (w - pad * 2) as f32;
        let fh = (hf - fy - s(74.0)).max(s(200.0));

        let tabs: [&str; 6] = if is_en {
            ["HOME", "TRADE 2", "SESSION", "REGEX", "ACTS 1-6", "SETUP"]
        } else {
            ["INÍCIO", "TRADE 2", "SESSÃO", "REGEX", "ATOS 1-6", "SETUP"]
        };
        let tab_gap = s(4.0);
        let total_tab_w = fw - s(8.0);
        let each_tw = (total_tab_w - tab_gap * 5.0) / 6.0;
        for (i, label) in tabs.iter().enumerate() {
            let tx = fx + s(4.0) + (i as f32) * (each_tw + tab_gap);
            let id = ID_TAB_BASE + i as i32;
            let active = tab == i;
            let hovered = hover_id == id;
            crate::poe2_theme::draw_poe2_trapezoid_tab(g, tx, tab_y, each_tw, tab_h + 1.0, active, hovered);
            let col = if active { 0xFFF4_D896 } else if hovered { C_BRASS } else { C_INK_MUTED };
            crate::poe2_theme::draw_poe2_text_centered(g, f_tab, col, label, tx + s(9.0), tab_y + 1.0, each_tw - s(18.0), tab_h - 1.0);
            push_hit(id, tx as i32, tab_y as i32, each_tw as i32, tab_h as i32);
        }

        crate::poe2_theme::draw_poe2_obsidian_well(g, fx, fy, fw, fh, 309, true);

        match tab {
            0 => {
                // ── TAB 0: HOME (1:1 PoE 2 Options / image_a29498 Materiality & Controls) ──
                let poe_live = win32::is_poe2_running();
                let log_ok = poe2::detect_client_txt_path().is_some();
                let mut cy = fy + s(16.0);
                let sec_x = fx + s(24.0);
                let inner_w = fw - s(48.0);

                // Section 1: OVERLAY & ECONOMY ENGINE
                draw_text(
                    g,
                    f_sec,
                    C_BRASS,
                    if is_en { "OVERLAY & ECONOMY ENGINE" } else { "MOTOR OVERLAY & ECONOMIA" },
                    sec_x,
                    cy,
                    inner_w,
                    s(24.0),
                );
                cy += s(24.0);
                crate::poe2_theme::draw_poe2_bronze_divider(g, sec_x, cy, inner_w, crate::poe2_theme::VAAL_BRONZE);
                cy += s(14.0);

                let lbl_w = (inner_w * 0.36).clamp(s(180.0), s(310.0));
                let ctrl_x = sec_x + lbl_w + s(12.0);
                let ctrl_w = inner_w - lbl_w - s(12.0);
                let row_h = s(34.0);

                let league_val = format!("{} (PoE 2)", st.league);
                let cvd_val = if st.colorblind_mode {
                    if is_en { "Okabe-Ito Colorblind [U]/[R]/[M]" } else { "Daltônico Okabe-Ito [U]/[R]/[M]" }
                } else if is_en {
                    "PoE 2 Native Palette"
                } else {
                    "Paleta Nativa PoE 2"
                };
                let density_val = if st.hud_density == "detailed" {
                    if is_en { "Detailed (4 lines + hotkeys)" } else { "Detalhado (4 linhas + atalhos)" }
                } else if is_en {
                    "Compact (clean 3-line micro-card)"
                } else {
                    "Compacto (micro-card limpo 3 linhas)"
                };
                let mode_val = if st.expert_mode {
                    if is_en { "Expert (Endgame tiers & craft always on)" } else { "Avançado (tiers e craft sempre ativos)" }
                } else if is_en {
                    "Auto-Adaptive (Act 1-3 -> Act 4-6 -> Endgame)"
                } else {
                    "Auto-Adaptativo (Ato 1-3 -> Ato 4-6 -> Endgame)"
                };

                let dropdown_rows: [(&str, &str, i32); 4] = [
                    (if is_en { "ACTIVE LEAGUE" } else { "LIGA ATIVA" }, &league_val, ID_LEAGUE_NEXT),
                    (if is_en { "COLOR PALETTE" } else { "PALETA DE CORES" }, cvd_val, ID_HOME_COLORBLIND),
                    (if is_en { "HUD DENSITY" } else { "DENSIDADE DO HUD" }, density_val, ID_HOME_HUD_DENSITY),
                    (if is_en { "PROGRESSION MODE" } else { "MODO DE PROGRESSÃO" }, mode_val, ID_BTN_EXPERT_MODE),
                ];

                for (lbl, val, hid) in dropdown_rows {
                    let is_hov = hover_id == hid;
                    draw_text(g, f_tab, C_INK_SUB, lbl, sec_x, cy + s(5.0), lbl_w, s(24.0));
                    crate::poe2_theme::draw_poe2_dropdown_box(g, ctrl_x, cy + s(1.0), ctrl_w, s(26.0), f_body, val, is_hov);
                    push_hit(hid, ctrl_x as i32, cy as i32, ctrl_w as i32, s(28.0) as i32);
                    cy += row_h;
                }

                // Clean read-only live status strip (zero fake dropdown arrows)
                cy += s(8.0);
                crate::poe2_theme::draw_poe2_recessed_well(g, sec_x, cy, inner_w, s(32.0), Some(C_DIVIDER));
                let poe_tag = if poe_live {
                    if is_en { "● PoE 2 Live" } else { "● PoE 2 Ativo" }
                } else if is_en {
                    "○ PoE 2 Standby"
                } else {
                    "○ PoE 2 Aguardando"
                };
                let zone_tag = match st.current_zone.as_deref() {
                    Some(z) => format!("Act {} ({})", st.current_act, z),
                    None if log_ok => "Client.txt OK".to_string(),
                    None => if is_en { "Client.txt Standby" } else { "Client.txt Aguardando" }.to_string(),
                };
                let status_line = format!("{}   ·   {}   ·   RePoE2 v1.0.1 Ed25519   ·   Trade2 + poe.ninja", poe_tag, zone_tag);
                draw_text(g, f_sub, if poe_live { C_EMERALD } else { C_INK_SUB }, &status_line, sec_x + s(12.0), cy + s(7.0), inner_w - s(24.0), s(20.0));
                cy += s(44.0);

                // Section 2: PROTECTIONS & PLATFORM
                draw_text(
                    g,
                    f_sec,
                    C_BRASS,
                    if is_en { "PROTECTIONS & PLATFORM" } else { "PROTEÇÕES & PLATAFORMA" },
                    sec_x,
                    cy,
                    inner_w,
                    s(24.0),
                );
                cy += s(24.0);
                crate::poe2_theme::draw_poe2_bronze_divider(g, sec_x, cy, inner_w, crate::poe2_theme::VAAL_BRONZE);
                cy += s(14.0);

                let toggles: [&str; 3] = if is_en {
                    [
                        "SPIRIT BUDGET HARD-GATE",
                        "MERCHANT DIVINE/EXALTED ANTI-SCAM GUARD",
                        "ZERO-GPU CPU RASTER (FREESYNC / G-SYNC SAFE)",
                    ]
                } else {
                    [
                        "TRAVA DE ORÇAMENTO DE SPIRIT",
                        "ESCUDO ANTI-GOLPE DIVINE/EXALTED",
                        "RASTER CPU 0% GPU (FREESYNC / G-SYNC SAFE)",
                    ]
                };
                for tlabel in toggles {
                    if cy + s(28.0) > fy + fh - s(8.0) {
                        break;
                    }
                    draw_text(g, f_tab, C_INK, tlabel, sec_x, cy + s(3.0), inner_w - s(44.0), s(24.0));
                    crate::poe2_theme::draw_poe2_circular_checkbox(g, sec_x + inner_w - s(16.0), cy + s(12.0), s(10.0), true, false);
                    cy += s(30.0);
                }
            }
            1 => {
                // ── TAB 1: ITEMS & LIVE TRADE2 FULL LISTINGS ──
                let mut cy = fy + s(14.0);
                let mode_idx = TRADE_MODE.load(Ordering::Relaxed) % 3;
                let mode_lbl = match mode_idx {
                    1 => if is_en { "Mode: Exact" } else { "Modo: Exato" },
                    2 => if is_en { "Mode: Base" } else { "Modo: Base" },
                    _ => if is_en { "Mode: Similar" } else { "Modo: Similar" },
                };
                let btn_h1 = s(24.0);
                let my0 = (cy - s(2.0)) as i32;
                let bw_cf = s(96.0);
                let bw_m = s(108.0);
                let bw_w = s(116.0);
                let bw_o = s(106.0);
                let gap1 = s(6.0);
                let cf_x = (fx + fw - s(20.0) - bw_cf - bw_m - bw_w - bw_o - gap1 * 3.0) as i32;
                let title_w1 = ((cf_x as f32) - (fx + s(28.0))).max(s(120.0));
                draw_text(
                    g,
                    f_sec,
                    C_BRASS,
                    if is_en { "LAST INSPECTED ITEM & TRADE2 LIVE" } else { "ÚLTIMO ITEM & TRADE2 AO VIVO" },
                    fx + s(20.0),
                    cy,
                    title_w1,
                    s(22.0),
                );
                crate::poe2_theme::draw_poe2_forged_button_ex(g, cf_x as f32, my0 as f32, bw_cf, btn_h1, false, hover_id == ID_BTN_CLOUDFLARE_RECOVER, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_sub, C_BRASS, if is_en { "CF Auth" } else { "Auth CF" }, cf_x as f32 + s(4.0), my0 as f32, bw_cf - s(8.0), btn_h1);
                push_hit(ID_BTN_CLOUDFLARE_RECOVER, cf_x, my0, bw_cf as i32, btn_h1 as i32);

                let mx0 = cf_x + (bw_cf + gap1) as i32;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, mx0 as f32, my0 as f32, bw_m, btn_h1, false, hover_id == ID_BTN_TRADE_MODE, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_sub, C_BRASS, mode_lbl, mx0 as f32 + s(4.0), my0 as f32, bw_m - s(8.0), btn_h1);
                push_hit(ID_BTN_TRADE_MODE, mx0, my0, bw_m as i32, btn_h1 as i32);

                let wx0 = mx0 + (bw_m + gap1) as i32;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, wx0 as f32, my0 as f32, bw_w, btn_h1, false, hover_id == ID_BTN_COPY_WHISPER, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_sub, C_INK, if is_en { "Copy Whisper" } else { "Copiar Whisper" }, wx0 as f32 + s(4.0), my0 as f32, bw_w - s(8.0), btn_h1);
                push_hit(ID_BTN_COPY_WHISPER, wx0, my0, bw_w as i32, btn_h1 as i32);

                let ox0 = wx0 + (bw_w + gap1) as i32;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, ox0 as f32, my0 as f32, bw_o, btn_h1, true, hover_id == ID_BTN_OPEN_TRADE2, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_sub, C_INK, if is_en { "Open Trade2" } else { "Abrir Trade2" }, ox0 as f32 + s(4.0), my0 as f32, bw_o - s(8.0), btn_h1);
                push_hit(ID_BTN_OPEN_TRADE2, ox0, my0, bw_o as i32, btn_h1 as i32);
                cy += s(26.0);

                if let Some(dec) = &st.last_decision {
                    let rarity_col = match dec.item.rarity.as_str() {
                        "Rare" => C_RARE,
                        "Magic" => C_MAGIC,
                        "Unique" => C_UNIQUE,
                        _ => C_INK,
                    };
                    let head = format!("{}  ·  {}  [{}]", dec.verdict, dec.item.name, dec.item.rarity);
                    draw_text(g, f_body_b, rarity_col, &head, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                    cy += s(22.0);
                    let sub = format!(
                        "ilvl {}  ·  Q20 DPS: {:.1}  ·  Score: {:.0}  ·  {}",
                        dec.item.item_level, dec.item.projected_q20_dps, dec.score, dec.reason
                    );
                    draw_text(g, f_body, C_INK, &sub, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                    cy += s(24.0);
                } else {
                    draw_text(
                        g,
                        f_body,
                        C_INK,
                        if is_en {
                            "Press Ctrl+C on any item in Path of Exile 2 to inspect affixes, tiers, and upgrades."
                        } else {
                            "Aperte Ctrl+C sobre qualquer item no Path of Exile 2 para ver afixos, tiers e upgrades."
                        },
                        fx + s(20.0),
                        cy,
                        fw - s(40.0),
                        s(22.0),
                    );
                    cy += s(26.0);
                }

                let mut base_div_for_precraft = 1.0f64;
                if let Some(pc) = &st.last_price_check {
                    if pc.ok && !pc.listings.is_empty() {
                        base_div_for_precraft = pc.median_div.max(0.10);
                        let summary = if is_en {
                            format!(
                                "Median: {:.1} Ex ({:.2} Div)  ·  Range: {:.0}-{:.0} Ex  ·  {} listings  [{}]",
                                pc.median_ex, pc.median_div, pc.range_low_ex, pc.range_high_ex, pc.total_found, pc.confidence
                            )
                        } else {
                            format!(
                                "Mediana: {:.1} Ex ({:.2} Div)  ·  Faixa: {:.0}-{:.0} Ex  ·  {} anúncios  [{}]",
                                pc.median_ex, pc.median_div, pc.range_low_ex, pc.range_high_ex, pc.total_found, pc.confidence
                            )
                        };
                        draw_text(g, f_body_b, C_EMERALD, &summary, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                        cy += s(22.0);
                        let skip_rows = (scroll_y / 24).max(0) as usize;
                        for row in pc.listings.iter().skip(skip_rows).take(4) {
                            let seller_col = if row.is_stale_fixer { C_CRIMSON } else { C_INK };
                            let tag = if row.is_stale_fixer {
                                if is_en { " (price-fixer filtered)" } else { " (price-fixer filtrado)" }
                            } else {
                                ""
                            };
                            draw_text(g, f_body, seller_col, &format!("{}{}", row.seller, tag), fx + s(24.0), cy + s(2.0), fw - s(240.0), s(20.0));
                            let price_txt = format!("{:.1} {}", row.price, row.currency);
                            draw_text(g, f_mono, if row.is_stale_fixer { C_CRIMSON } else { C_BRASS }, &price_txt, fx + fw - s(200.0), cy + s(2.0), s(170.0), s(20.0));
                            draw_line(g, C_DIVIDER, 1.0 * sc, fx + s(20.0), cy + s(22.0), fx + fw - s(20.0), cy + s(22.0));
                            cy += s(23.0);
                        }
                    } else {
                        fill_rect(g, C_CRIMSON_BG, fx + s(20.0), cy, fw - s(40.0), s(30.0));
                        stroke_rect(g, C_CRIMSON, 1.0 * sc, fx + s(20.0), cy, fw - s(40.0), s(30.0));
                        let err = pc.error.as_deref().unwrap_or("No listings found.");
                        draw_text(g, f_body, C_CRIMSON, err, fx + s(28.0), cy + s(6.0), fw - s(56.0), s(20.0));
                        cy += s(34.0);
                    }
                } else {
                    draw_text(
                        g,
                        f_body,
                        C_INK,
                        if is_en {
                            "Press Ctrl+D over any item in PoE 2 to query Trade2 API and list live prices here."
                        } else {
                            "Aperte Ctrl+D sobre um item no PoE 2 para consultar a API Trade2 e listar os preços aqui."
                        },
                        fx + s(20.0),
                        cy,
                        fw - s(40.0),
                        s(22.0),
                    );
                    cy += s(24.0);
                }

                // ── Onda W1 & W2: PoE 2 1.0 Crafting Oracle, Spirit Guard, Pre-Craft & History ──
                cy += s(6.0);
                crate::poe2_theme::draw_poe2_bronze_divider(g, fx + s(20.0), cy, fw - s(40.0), crate::poe2_theme::VAAL_BRONZE);
                cy += s(10.0);
                draw_text(
                    g,
                    f_sec,
                    C_BRASS,
                    if is_en { "POE 2 1.0 CRAFT ORACLE · SPIRIT GUARD · PRE-CRAFT" } else { "ORÁCULO CRAFT 1.0 · SPIRIT GUARD · PRÉ-CRAFT" },
                    fx + s(20.0),
                    cy,
                    fw - s(40.0),
                    s(22.0),
                );
                cy += s(23.0);

                let (frac_ok, frac_line) = if let Some(ref dec) = st.last_decision {
                    if dec.item.rarity != "Rare" {
                        (
                            false,
                            if is_en {
                                format!("Fracturing Orb 1.0: N/A ({} item — Rare with 4+ mods required)", dec.item.rarity)
                            } else {
                                format!("Fracturing Orb 1.0: N/A (item {} — exige Rare com 4+ mods)", dec.item.rarity)
                            },
                        )
                    } else {
                        let f = crate::poe2::evaluate_fracturing_orb_1_0(
                            dec.item.explicit_mods.len(),
                            dec.item.fractured_mods.len(),
                            dec.item.is_corrupted,
                        );
                        let note = if is_en {
                            if f.eligible {
                                format!("Eligible ({:.1}% chance per mod, {} explicit mods)", f.target_odds_pct, dec.item.explicit_mods.len())
                            } else {
                                format!("Not eligible (needs >= 4 uncorrupted explicit mods, currently {})", dec.item.explicit_mods.len())
                            }
                        } else {
                            f.note
                        };
                        (f.eligible, format!("Fracturing Orb 1.0: {}", note))
                    }
                } else {
                    (
                        false,
                        if is_en {
                            "Fracturing Orb 1.0: Copy a Rare item (Ctrl+C / F2) to evaluate".to_string()
                        } else {
                            "Fracturing Orb 1.0: Copie um item Rare (Ctrl+C / F2) para avaliar".to_string()
                        },
                    )
                };
                let whittle_sample = [("+116 to maximum Life", 78u32), ("+14% Light Radius", 15u32), ("+39% Cold Resistance", 62u32)];
                let whittle = crate::poe2::predict_omen_of_whittling_target(&whittle_sample);
                let whittle_txt = match whittle {
                    Some((m, lvl)) => format!("Omen of Whittling -> {} (ilvl {} min)", m, lvl),
                    None => "Omen of Whittling: N/A".to_string(),
                };
                let sanct = crate::poe2::evaluate_sanctify_vs_vaal_odds(5);
                let sanct_line = if is_en {
                    "Sanctify 1.0: 41 steps (0.80x–1.20x) · Locks item permanently (unmodifiable)".to_string()
                } else {
                    sanct.summary
                };
                let spirit = crate::pob2::check_weapon_set_spirit_break(130, 90, 130, st.spirit_reserved.max(100) as i32);
                let spirit_line = if is_en {
                    if spirit.breaks_persistent_buffs {
                        "Spirit Guard: Weapon Set II drops below reserved Spirit — persistent buffs will deactivate!".to_string()
                    } else {
                        "Spirit Guard: Weapon Set I & II Spirit reservation safe.".to_string()
                    }
                } else {
                    spirit.warning
                };
                let precraft = crate::hud::simulate_precraft_delta_label("Q20 + Iron Rune", base_div_for_precraft);

                let oracle_rows: [(u32, String); 5] = [
                    (if frac_ok { C_EMERALD } else { C_CRIMSON }, frac_line),
                    (C_INK, whittle_txt),
                    (C_BRASS, sanct_line),
                    (if spirit.breaks_persistent_buffs { C_CRIMSON } else { C_EMERALD }, spirit_line),
                    (C_INK, format!("Pre-Craft Sim: {}", precraft)),
                ];
                for (col, line) in oracle_rows {
                    if cy + s(21.0) > fy + fh - s(10.0) {
                        break;
                    }
                    draw_text(g, f_body, col, &line, fx + s(22.0), cy, fw - s(44.0), s(21.0));
                    cy += s(22.0);
                }

                if !st.price_check_history.is_empty() && cy + s(24.0) <= fy + fh - s(6.0) {
                    let hist_str: Vec<String> = st.price_check_history.iter().take(2).map(|h| {
                        format!("{} ({:.1} Ex · {} list · {})", h.item_name, h.median_ex, h.listings, h.verdict)
                    }).collect();
                    let prefix = if is_en { "Recent History: " } else { "Histórico Recente: " };
                    draw_text(g, f_body_b, C_INK, &format!("{}{}", prefix, hist_str.join("  |  ")), fx + s(22.0), cy + s(2.0), fw - s(44.0), s(21.0));
                }
            }
            2 => {
                // ── TAB 2: SESSION, STATLAS ZERO-OCR & ALVA GOLD-TAX ROUTER ──
                let mut cy = fy + s(16.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "LIVE SESSION & ECONOMY" } else { "SESSÃO AO VIVO & ECONOMIA" }, fx + s(20.0), cy, s(360.0), s(22.0));
                let bx = (fx + fw - s(240.0)) as i32;
                let by = (cy - s(4.0)) as i32;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, bx as f32, by as f32, s(220.0), s(28.0), true, hover_id == ID_BTN_SYNC_ECON, false, false);
                draw_text(g, f_body_b, C_BTN_GOLD, if is_en { "Sync Economy (poe2scout)" } else { "Sincronizar Economia" }, bx as f32 + s(12.0), by as f32 + s(5.0), s(196.0), s(20.0));
                push_hit(ID_BTN_SYNC_ECON, bx, by, s(220.0) as i32, s(28.0) as i32);
                cy += s(28.0);

                let zone = st.current_zone.as_deref().unwrap_or(if is_en { "Waiting for Client.txt..." } else { "Aguardando Client.txt..." });
                let rows = [
                    (if is_en { "Current Act / Zone" } else { "Ato / Zona Atual" }, format!("Act {}  ·  {}", st.current_act, zone)),
                    (if is_en { "Elemental Penalty" } else { "Penalidade Elemental" }, format!("{}%", st.current_penalty)),
                    (if is_en { "Active Build Profile" } else { "Perfil de Build Ativo" }, format!("{} ({})", st.build_profile.name, st.build_profile.class_name)),
                    (if is_en { "Economy Rate" } else { "Cotação da Liga" }, format!("1 Divine = {:.0} Exalted  ({})", st.economy.div_in_ex, st.economy.source_label)),
                    (if is_en { "Session Counters" } else { "Contadores da Sessão" }, format!("Zones: {}  ·  Deaths: {}  ·  Weapon Set {}", st.zones_visited, st.death_count, st.active_weapon_set)),
                ];
                for (k, v) in rows {
                    draw_text(g, f_body, C_INK_SUB, k, fx + s(20.0), cy + s(4.0), s(220.0), s(22.0));
                    draw_text(g, f_body_b, C_INK, &v, fx + s(250.0), cy + s(4.0), fw - s(280.0), s(22.0));
                    draw_line(g, C_DIVIDER, 1.0 * sc, fx + s(20.0), cy + s(29.0), fx + fw - s(20.0), cy + s(29.0));
                    cy += s(31.0);
                }

                // ── Onda X1: Statlas Zero-OCR Telemetry & Alva Anti-Gold-Tax Router ──
                cy += s(8.0);
                crate::poe2_theme::draw_poe2_bronze_divider(g, fx + s(20.0), cy, fw - s(40.0), crate::poe2_theme::VAAL_BRONZE);
                cy += s(12.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "STATLAS ZERO-OCR TELEMETRY (CLIENT.TXT)" } else { "STATLAS ZERO-OCR (CLIENT.TXT)" }, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(24.0);
                let (runs, avg_s, rip_pct, div_hr) = st.statlas_summary();
                let statlas_line = if is_en {
                    format!("Map Runs: {}  ·  Avg Clear: {:.0}s  ·  RIP Rate: {:.1}%  ·  Net Profit: {:.2} Div/hr", runs, avg_s, rip_pct, div_hr)
                } else {
                    format!("Mapas: {}  ·  Tempo Médio: {:.0}s  ·  Taxa RIP: {:.1}%  ·  Lucro Líquido: {:.2} Div/h", runs, avg_s, rip_pct, div_hr)
                };
                draw_text(g, f_body_b, C_EMERALD, &statlas_line, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(28.0);

                crate::poe2_theme::draw_poe2_bronze_divider(g, fx + s(20.0), cy, fw - s(40.0), crate::poe2_theme::VAAL_BRONZE);
                cy += s(12.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "ANGE / ALVA CURRENCY EXCHANGE · ANTI-GOLD-TAX ROUTER" } else { "ANGE / ALVA CURRENCY EXCHANGE · ROTEADOR ANTI-GOLD-TAX" }, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(24.0);
                let route_div = crate::economy::evaluate_currency_gold_tax_route("Divine Orb", 1);
                let route_ex = crate::economy::evaluate_currency_gold_tax_route("Exalted Orb", 298);
                draw_text(g, f_body_b, C_EMERALD, &format!("1x Divine Orb -> {}", route_div.advice), fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(24.0);
                draw_text(g, f_body_b, if route_ex.high_tax_warning { C_CRIMSON } else { C_INK }, &format!("298x Exalted Orb -> {}", route_ex.advice), fx + s(20.0), cy, fw - s(40.0), s(22.0));
            }
            3 => {
                // ── TAB 3: WAYSTONE REGEX & 6 BUILD-AWARE DANGER CATEGORIES ──
                let mut cy = fy + s(16.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "WAYSTONE SAFETY REGEX (250-CHAR CAP)" } else { "REGEX DE SEGURANÇA P/ WAYSTONES (250 CHARS)" }, fx + s(20.0), cy, s(480.0), s(22.0));
                let bx = (fx + fw - s(230.0)) as i32;
                let by = (cy - s(4.0)) as i32;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, bx as f32, by as f32, s(210.0), s(28.0), true, hover_id == ID_BTN_COPY_REGEX, false, false);
                draw_text(g, f_body_b, C_INK, if is_en { "Copy Regex (Ctrl+V)" } else { "Copiar Regex (Ctrl+V)" }, bx as f32 + s(14.0), by as f32 + s(5.0), s(186.0), s(20.0));
                push_hit(ID_BTN_COPY_REGEX, bx, by, s(210.0) as i32, s(28.0) as i32);
                cy += s(28.0);

                crate::poe2_theme::draw_poe2_recessed_well(g, fx + s(20.0), cy, fw - s(40.0), s(38.0), Some(C_BRASS));
                draw_text(g, f_mono, C_BRASS, &st.active_regex, fx + s(30.0), cy + s(10.0), fw - s(60.0), s(22.0));
                cy += s(48.0);

                draw_text(g, f_sec, C_BRASS, if is_en { "PRESET PROFILES — CLICK [COPY] THEN CTRL+V IN STASH SEARCH" } else { "PERFIS PRONTOS — CLIQUE [COPIAR] E USE CTRL+V NA BUSCA DO STASH" }, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(24.0);
                for (pidx, preset) in poe2::default_regex_presets().iter().enumerate() {
                    let plbl = if is_en { preset.label_en } else { preset.label_pt };
                    let pid = ID_REGEX_PRESET_BASE + pidx as i32;
                    let is_hov = hover_id == pid;
                    if is_hov {
                        fill_rect(g, C_PANEL_HOVER, fx + s(18.0), cy - s(2.0), fw - s(36.0), s(24.0));
                    }
                    let btn_w_p = s(76.0);
                    let btn_x_p = fx + fw - s(20.0) - btn_w_p;
                    draw_text(g, f_body_b, C_INK, plbl, fx + s(22.0), cy, s(245.0), s(20.0));
                    draw_text(g, f_mono, C_INK_SUB, preset.regex, fx + s(272.0), cy, (btn_x_p - (fx + s(280.0))).max(s(80.0)), s(20.0));
                    crate::poe2_theme::draw_poe2_forged_button_ex(g, btn_x_p, cy - s(2.0), btn_w_p, s(22.0), false, is_hov, false, false);
                    crate::poe2_theme::draw_poe2_text_centered(g, f_sub, C_BTN_GOLD, if is_en { "COPY" } else { "COPIAR" }, btn_x_p, cy - s(2.0), btn_w_p, s(22.0));
                    push_hit(pid, (fx + s(18.0)) as i32, (cy - s(2.0)) as i32, (fw - s(36.0)) as i32, s(24.0) as i32);
                    draw_line(g, C_DIVIDER, 1.0 * sc, fx + s(20.0), cy + s(23.0), fx + fw - s(20.0), cy + s(23.0));
                    cy += s(26.0);
                }

                cy += s(8.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "BUILD-AWARE WAYSTONE DANGER MATRIX (6 CATEGORIES)" } else { "MATRIZ DE PERIGO DE WAYSTONES (6 CATEGORIAS)" }, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(22.0);
                let danger_samples = [
                    "Monster Damage Penetrates 25% Elemental Resistances",
                    "Players have 60% less Recovery Rate of Life and Energy Shield",
                    "Monsters have 300% increased Critical Strike Chance",
                    "Monsters Reflect 15% of Elemental Damage",
                    "Players are Cursed with Temporal Chains",
                    "Monsters Poison on Hit and deal extra Chaos Damage",
                ];
                for sample in danger_samples {
                    if cy + s(22.0) > fy + fh - s(6.0) {
                        break;
                    }
                    let cat_lbl = poe2::classify_waystone_danger(sample)
                        .map(|c| c.label(is_en))
                        .unwrap_or("General");
                    draw_text(g, f_body_b, C_CRIMSON, &format!("[{}]", cat_lbl), fx + s(22.0), cy, s(210.0), s(20.0));
                    draw_text(g, f_body, C_INK, sample, fx + s(240.0), cy, fw - s(260.0), s(20.0));
                    cy += s(22.0);
                }
            }
            4 => {
                // ── TAB 4: ACTS 1-6 PERMANENT REWARDS CHECKLIST ──
                let mut cy = fy + s(18.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "PERMANENT CAMPAIGN REWARDS (CLICK TO TOGGLE)" } else { "RECOMPENSAS PERMANENTES DA CAMPANHA (CLIQUE P/ MARCAR)" }, fx + s(20.0), cy, fw - s(40.0), s(20.0));
                cy += s(28.0);
                let row_step = s(29.0);
                let skip_acts = (scroll_y / (row_step.round() as i32).max(1)).max(0) as usize;
                for (idx, (rid, label)) in collect_campaign_rewards(is_en).into_iter().enumerate().skip(skip_acts) {
                    if cy + s(30.0) > fy + fh - s(16.0) {
                        break;
                    }
                    let done = st.completed_rewards.contains(&rid);
                    let id = ID_ACT_REWARD_BASE + idx as i32;
                    if hover_id == id {
                        fill_rect(g, C_PANEL_HOVER, fx + s(18.0), cy, fw - s(36.0), s(28.0));
                    }
                    // PoE 2 circular double-ring gold checkbox (image_a29498 1:1)
                    crate::poe2_theme::draw_poe2_circular_checkbox(g, fx + s(29.0), cy + s(14.0), s(8.5), done, hover_id == id);
                    draw_text(g, f_body, if done { C_INK_MUTED } else { C_INK }, &label, fx + s(48.0), cy + s(5.0), fw - s(72.0), s(20.0));
                    draw_line(g, C_DIVIDER, 1.0 * sc, fx + s(20.0), cy + s(28.0), fx + fw - s(20.0), cy + s(28.0));
                    push_hit(id, (fx + s(18.0)) as i32, cy as i32, (fw - s(36.0)) as i32, s(28.0) as i32);
                    cy += row_step;
                }
            }
            _ => {
                // ── TAB 5: SETUP / INSTALL / UNINSTALL ──
                let mut cy = fy + s(20.0);
                draw_text(g, f_sec, C_BRASS, if is_en { "INSTALLATION & SYSTEM" } else { "INSTALAÇÃO & SISTEMA" }, fx + s(20.0), cy, fw - s(40.0), s(20.0));
                cy += s(30.0);
                let installed = installer::is_installed_and_current();
                let status_lbl = if installed {
                    if is_en { "Status: Installed & Current (%LOCALAPPDATA%)" } else { "Status: Instalado e Atualizado (%LOCALAPPDATA%)" }
                } else {
                    if is_en { "Status: Portable Mode (click below to install)" } else { "Status: Modo Portátil (clique abaixo para instalar)" }
                };
                draw_text(g, f_body_b, if installed { C_EMERALD } else { C_BRASS }, status_lbl, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(26.0);
                let dir_str = installer::install_dir().to_string_lossy().to_string();
                draw_text(g, f_body, C_INK_SUB, &format!("Install Path: {}", dir_str), fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(36.0);

                let bx = fx + s(20.0);
                let by = cy;
                let ibw = s(240.0);
                let ibh = s(36.0);
                crate::poe2_theme::draw_poe2_forged_button_ex(g, bx, by, ibw, ibh, true, hover_id == ID_BTN_INSTALL, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body_b, C_BTN_GOLD, if is_en { "Install / Update Shortcuts" } else { "Instalar / Atualizar Atalhos" }, bx + s(8.0), by, ibw - s(16.0), ibh);
                push_hit(ID_BTN_INSTALL, bx as i32, by as i32, ibw as i32, ibh as i32);

                let ux = bx + s(260.0);
                let ubw = s(160.0);
                crate::poe2_theme::draw_poe2_forged_button_ex(g, ux, by, ubw, ibh, false, hover_id == ID_BTN_UNINSTALL, false, true);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body, C_CRIMSON, if is_en { "Uninstall" } else { "Desinstalar" }, ux + s(8.0), by, ubw - s(16.0), ibh);
                push_hit(ID_BTN_UNINSTALL, ux as i32, by as i32, ubw as i32, ibh as i32);

                // ── Horizon Display, Tooltip & Capture-Safe Controls (Onda T3) ──
                cy += s(54.0);
                draw_line(g, C_DIVIDER, 1.0 * sc, fx + s(20.0), cy - s(8.0), fx + fw - s(20.0), cy - s(8.0));
                draw_text(
                    g,
                    f_sec,
                    C_BRASS,
                    if is_en { "HORIZON TOOLTIP, DISPLAY & CAPTURE-SAFE" } else { "HORIZONTE · TOOLTIP, DISPLAY & CAPTURA SEGURA" },
                    fx + s(20.0),
                    cy,
                    fw - s(40.0),
                    s(22.0),
                );
                cy += s(30.0);

                let align_lbl = match st.tooltip_align {
                    crate::state::TooltipAlign::LeftScannable => if is_en { "Align: Left Scannable" } else { "Alinhamento: Esquerda Escaneável" },
                    crate::state::TooltipAlign::CenteredClassic => if is_en { "Align: Centered Classic" } else { "Alinhamento: Centralizado Clássico" },
                };
                let scale_lbl = if is_en {
                    format!("Scale: Tooltip {}% · HUD {}%", st.tooltip_scale_pct, st.hud_scale_pct)
                } else {
                    format!("Escala: Tooltip {}% · HUD {}%", st.tooltip_scale_pct, st.hud_scale_pct)
                };
                let cap_lbl = if st.capture_safe_mode {
                    if is_en { "Capture: OBS Safe" } else { "Captura: OBS Safe" }
                } else {
                    if is_en { "Capture: Private" } else { "Captura: Privado" }
                };
                let mode_lbl = if st.expert_mode {
                    if is_en { "Mode: Expert" } else { "Modo: Expert" }
                } else {
                    if is_en { "Mode: Beginner" } else { "Modo: Iniciante" }
                };

                let t_by = cy as i32;
                let t_bh = s(34.0);
                let gap4 = s(10.0);
                let avail4 = fw - s(40.0) - gap4 * 3.0;
                let bw1 = avail4 * 0.27;
                let bw2 = avail4 * 0.27;
                let bw3 = avail4 * 0.23;
                let bw4 = avail4 - bw1 - bw2 - bw3;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, fx + s(20.0), cy, bw1, t_bh, true, hover_id == ID_BTN_TOOLTIP_ALIGN, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body_b, C_INK, align_lbl, fx + s(24.0), cy, bw1 - s(8.0), t_bh);
                push_hit(ID_BTN_TOOLTIP_ALIGN, (fx + s(20.0)) as i32, t_by, bw1 as i32, t_bh as i32);

                let sx2 = fx + s(20.0) + bw1 + gap4;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, sx2, cy, bw2, t_bh, false, hover_id == ID_BTN_TOOLTIP_SCALE, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body_b, C_INK, &scale_lbl, sx2 + s(4.0), cy, bw2 - s(8.0), t_bh);
                push_hit(ID_BTN_TOOLTIP_SCALE, sx2 as i32, t_by, bw2 as i32, t_bh as i32);

                let sx3 = sx2 + bw2 + gap4;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, sx3, cy, bw3, t_bh, st.capture_safe_mode, hover_id == ID_BTN_CAPTURE_SAFE, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body_b, C_INK, cap_lbl, sx3 + s(4.0), cy, bw3 - s(8.0), t_bh);
                push_hit(ID_BTN_CAPTURE_SAFE, sx3 as i32, t_by, bw3 as i32, t_bh as i32);

                let sx4 = sx3 + bw3 + gap4;
                crate::poe2_theme::draw_poe2_forged_button_ex(g, sx4, cy, bw4, t_bh, st.expert_mode, hover_id == ID_BTN_EXPERT_MODE, false, false);
                crate::poe2_theme::draw_poe2_text_centered(g, f_body_b, C_INK, mode_lbl, sx4 + s(4.0), cy, bw4 - s(8.0), t_bh);
                push_hit(ID_BTN_EXPERT_MODE, sx4 as i32, t_by, bw4 as i32, t_bh as i32);

                cy += s(48.0);
                let hdr_nits = win32::query_hdr_sdr_white_nits();
                let diag1 = if is_en {
                    format!("Display Engine: Per-Monitor V2 DPI · HDR SDR White {:.0} nits · 0% GPU GDI+ Layered", hdr_nits)
                } else {
                    format!("Motor de Tela: DPI Per-Monitor V2 · HDR SDR White {:.0} nits · 0% GPU GDI+ Layered", hdr_nits)
                };
                draw_text(g, f_body_b, C_INK, &diag1, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(26.0);
                let diag2 = if is_en {
                    "Security & Trust: Reproducible Build (/Brepro) · Ed25519 Anti-Downgrade · WinGet & Scoop SHA256SUMS"
                } else {
                    "Segurança & Confiança: Build Reproduzível (/Brepro) · Ed25519 Anti-Downgrade · WinGet & Scoop SHA256SUMS"
                };
                draw_text(g, f_body, C_INK_SUB, diag2, fx + s(20.0), cy, fw - s(40.0), s(22.0));
                cy += s(26.0);
                let diag3 = if is_en {
                    "GGG ToS Compliance: Zero memory reading · 1 keypress = 1 action · Client.txt Statlas Zero-OCR"
                } else {
                    "Conformidade ToS GGG: Zero leitura de memória · 1 tecla = 1 ação · Statlas Zero-OCR via Client.txt"
                };
                draw_text(g, f_body, C_EMERALD, diag3, fx + s(20.0), cy, fw - s(40.0), s(22.0));
            }
        }

        // ── Bottom 3-Button Forged Dark-Bronze Action Bar (image_a29498 1:1) ──
        let bar_y = fy + fh + s(10.0);
        let btn_h = s(32.0);
        let btn_gap = s(16.0);
        let btn_w = (fw - btn_gap * 2.0) / 3.0;
        let footer_btns: [(i32, &str, bool); 3] = [
            (ID_BTN_ANALYZER, if is_en { "SAVE & APPLY" } else { "SALVAR & APLICAR" }, true),
            (ID_BTN_SYNC_ECON, if is_en { "SYNC REPOE2" } else { "SINC. REPOE2" }, false),
            (ID_BTN_TRAY, if is_en { "CLOSE" } else { "FECHAR" }, false),
        ];
        for (i, (bid, blbl, is_primary)) in footer_btns.iter().enumerate() {
            let bx = fx + (i as f32) * (btn_w + btn_gap);
            crate::poe2_theme::draw_poe2_forged_button_ex(
                g,
                bx,
                bar_y,
                btn_w,
                btn_h,
                *is_primary,
                hover_id == *bid,
                false,
                false,
            );
            crate::poe2_theme::draw_poe2_text_centered(g, f_sec, C_BTN_GOLD, blbl, bx + s(4.0), bar_y, btn_w - s(8.0), btn_h);
            push_hit(*bid, bx as i32, bar_y as i32, btn_w as i32, btn_h as i32);
        }

        // ── Quiet Footer Strip (single line, APCA Lc >= 75) ──
        let note_owned = STATUS_NOTE.lock().ok().and_then(|g| g.clone());
        let note = note_owned.as_deref().unwrap_or(if is_en {
            concat!("VaalSight v", env!("CARGO_PKG_VERSION"), " · Native Win32/GDI+ (0% GPU) · Esc minimizes to tray · Not affiliated with GGG.")
        } else {
            concat!("VaalSight v", env!("CARGO_PKG_VERSION"), " · Nativo Win32/GDI+ (0% GPU) · Esc minimiza p/ bandeja · Sem afiliação com a GGG.")
        });
        draw_text(g, f_sub, C_INK_MUTED, note, fx, hf - s(24.0), fw, s(16.0));

        if !f_brand.is_null() { win32::GdipDeleteFont(f_brand); }
        if !f_sec.is_null() { win32::GdipDeleteFont(f_sec); }
        if !f_tab.is_null() { win32::GdipDeleteFont(f_tab); }
        if !f_body.is_null() { win32::GdipDeleteFont(f_body); }
        if !f_body_b.is_null() { win32::GdipDeleteFont(f_body_b); }
        if !f_sub.is_null() { win32::GdipDeleteFont(f_sub); }
        if !f_mono.is_null() { win32::GdipDeleteFont(f_mono); }
        if !fam_serif.is_null() { win32::GdipDeleteFontFamily(fam_serif); }
        if !fam_sc.is_null() { win32::GdipDeleteFontFamily(fam_sc); }
        if !fam_sans.is_null() { win32::GdipDeleteFontFamily(fam_sans); }
        if !fam_mono.is_null() { win32::GdipDeleteFontFamily(fam_mono); }
    }
}

fn set_status_note(msg: String) {
    if let Ok(mut n) = STATUS_NOTE.lock() {
        *n = Some(msg);
    }
}

fn handle_click(hwnd: win32::HWND, id: i32) {
    let Some(st_arc) = DECK_STATE.get() else {
        return;
    };
    let is_en = st_arc.lock().map(|s| s.lang == "en").unwrap_or(false);
    unsafe {
        if (ID_TAB_BASE..ID_TAB_BASE + 6).contains(&id) {
            ACTIVE_TAB.store((id - ID_TAB_BASE) as usize, Ordering::Relaxed);
            SCROLL_Y.store(0, Ordering::Relaxed);
        } else if id == ID_LANG_PT {
            if let Ok(mut st) = st_arc.lock() {
                st.lang = "pt".to_string();
                st.save_config();
            }
        } else if id == ID_LANG_EN {
            if let Ok(mut st) = st_arc.lock() {
                st.lang = "en".to_string();
                st.save_config();
            }
        } else if id == ID_LEAGUE_NEXT {
            let leagues = ["Conquerors of Wraeclast", "Standard", "Hardcore"];
            let cur = st_arc.lock().ok().map(|st| st.league.clone()).unwrap_or_default();
            let opts: Vec<(&str, bool)> = leagues.iter().map(|l| (*l, *l == cur)).collect();
            if let Some(pick) = show_dropdown_menu(hwnd, ID_LEAGUE_NEXT, &opts) {
                if let Ok(mut st) = st_arc.lock() {
                    st.league = leagues[pick].to_string();
                    st.save_config();
                }
            }
        } else if id == ID_HOME_COLORBLIND {
            let cur = st_arc.lock().ok().map(|st| st.colorblind_mode).unwrap_or(false);
            let opts: [(&str, bool); 2] = if is_en {
                [("PoE 2 Native Palette", !cur), ("Okabe-Ito Colorblind", cur)]
            } else {
                [("Paleta Nativa PoE 2", !cur), ("Daltônico Okabe-Ito", cur)]
            };
            if let Some(pick) = show_dropdown_menu(hwnd, ID_HOME_COLORBLIND, &opts) {
                let cb_now = pick == 1;
                if let Ok(mut st) = st_arc.lock() {
                    st.colorblind_mode = cb_now;
                    st.save_config();
                }
                set_status_note(if cb_now {
                    if is_en { "Color palette: Okabe-Ito Colorblind ON.".into() } else { "Paleta de cores: Daltônico Okabe-Ito ATIVO.".into() }
                } else if is_en {
                    "Color palette: PoE 2 Native ON.".into()
                } else {
                    "Paleta de cores: Nativa PoE 2 ATIVA.".into()
                });
            }
        } else if id == ID_HOME_HUD_DENSITY {
            let cur_det = st_arc.lock().ok().map(|st| st.hud_density == "detailed").unwrap_or(false);
            let opts: [(&str, bool); 2] = if is_en {
                [("Compact (3-line card)", !cur_det), ("Detailed (4-line card)", cur_det)]
            } else {
                [("Compacto (3 linhas)", !cur_det), ("Detalhado (4 linhas)", cur_det)]
            };
            if let Some(pick) = show_dropdown_menu(hwnd, ID_HOME_HUD_DENSITY, &opts) {
                let det = pick == 1;
                if let Ok(mut st) = st_arc.lock() {
                    st.hud_density = if det { "detailed".to_string() } else { "compact".to_string() };
                    st.save_config();
                }
                set_status_note(if det {
                    if is_en { "HUD density: Detailed (4 lines).".into() } else { "Densidade do HUD: Detalhado (4 linhas).".into() }
                } else if is_en {
                    "HUD density: Compact (3-line micro-card).".into()
                } else {
                    "Densidade do HUD: Compacto (micro-card 3 linhas).".into()
                });
            }
        } else if id == ID_BTN_ANALYZER {
            if let Ok(st) = st_arc.lock() {
                st.save_config();
            }
            set_status_note(if is_en { "Settings saved and applied.".into() } else { "Configurações salvas e aplicadas.".into() });
        } else if id == ID_BTN_TRAY {
            win32::ShowWindow(hwnd, win32::SW_HIDE);
            return;
        } else if id == ID_BTN_COPY_REGEX {
            if let Ok(st) = st_arc.lock() {
                win32::write_clipboard_text(&st.active_regex);
            }
            set_status_note(if is_en { "Regex copied to clipboard. Press Ctrl+V in Stash search.".into() } else { "Regex copiado! Use Ctrl+V na busca do Stash.".into() });
        } else if (ID_REGEX_PRESET_BASE..ID_REGEX_PRESET_BASE + 10).contains(&id) {
            let pidx = (id - ID_REGEX_PRESET_BASE) as usize;
            let presets = poe2::default_regex_presets();
            if let Some(p) = presets.get(pidx) {
                win32::write_clipboard_text(p.regex);
                if let Ok(mut st) = st_arc.lock() {
                    st.active_regex = p.regex.to_string();
                }
                let lbl = if is_en { p.label_en } else { p.label_pt };
                set_status_note(if is_en {
                    format!("Copied preset '{}' — press Ctrl+V in Stash search!", lbl)
                } else {
                    format!("Perfil '{}' copiado — use Ctrl+V na busca do Stash!", lbl)
                });
            }
        } else if id == ID_BTN_SYNC_ECON {
            let (ok, src) = if let Ok(mut st) = st_arc.lock() {
                let league = st.league.clone();
                let synced = st.economy.sync_best_available(&league);
                (synced, st.economy.source_label.clone())
            } else {
                (false, String::new())
            };
            set_status_note(if ok {
                if is_en { format!("Economy synced ({}).", src) } else { format!("Economia sincronizada ({}).", src) }
            } else if is_en {
                "Offline: using local economy baseline.".into()
            } else {
                "Offline: usando baseline local de economia.".into()
            });
        } else if id == ID_BTN_TRADE_MODE {
            let next = (TRADE_MODE.load(Ordering::Relaxed) + 1) % 3;
            TRADE_MODE.store(next, Ordering::Relaxed);
            let m_txt = match next {
                1 => if is_en { "Exact (2% roll tol)" } else { "Exato (2% tol)" },
                2 => if is_en { "Base only" } else { "Apenas Base" },
                _ => if is_en { "Similar (10% stat filters)" } else { "Similar (filtros ±10%)" },
            };
            set_status_note(if is_en { format!("Trade2 mode: {}", m_txt) } else { format!("Modo Trade2: {}", m_txt) });
        } else if id == ID_BTN_COPY_WHISPER {
            let whisper = st_arc.lock().ok().and_then(|st| {
                let item_name = st.last_decision.as_ref().map(|d| d.item.name.clone()).unwrap_or_else(|| "item".into());
                st.last_price_check.as_ref().and_then(|pc| pc.listings.iter().find(|r| !r.is_stale_fixer)).map(|row| {
                    format!("@{} Hi, I would like to buy your {} listed for {:.1} {} in {}.", row.seller, item_name, row.price, row.currency, st.league)
                })
            });
            if let Some(w) = whisper {
                win32::write_clipboard_text(&w);
                set_status_note(if is_en { "Trade whisper copied to clipboard.".into() } else { "Whisper de compra copiado.".into() });
            } else {
                set_status_note(if is_en { "Run Ctrl+D first to fetch listings.".into() } else { "Aperte Ctrl+D antes para buscar anúncios.".into() });
            }
        } else if id == ID_BTN_OPEN_TRADE2 {
            let url = st_arc.lock().ok().map(|st| crate::economy::build_trade2_search_url(&st.league, "")).unwrap_or_default();
            if url.starts_with("https://") && !url.chars().any(|c| c.is_control() || c.is_whitespace()) {
                let op = win32::to_wide("open");
                let wu = win32::to_wide(&url);
                win32::ShellExecuteW(null_mut(), op.as_ptr(), wu.as_ptr(), null(), null(), win32::SW_SHOW);
                set_status_note(if is_en { "Opened Trade2 search in default browser.".into() } else { "Busca Trade2 aberta no navegador padrão.".into() });
            }
        } else if id == ID_BTN_CLOUDFLARE_RECOVER {
            let url = st_arc.lock().ok().map(|st| crate::economy::build_cloudflare_recovery_url(&st.league)).unwrap_or_default();
            if url.starts_with("https://") && !url.chars().any(|c| c.is_control() || c.is_whitespace()) {
                let op = win32::to_wide("open");
                let wu = win32::to_wide(&url);
                win32::ShellExecuteW(null_mut(), op.as_ptr(), wu.as_ptr(), null(), null(), win32::SW_SHOW);
                set_status_note(if is_en { "Opened Cloudflare Trade2 session recovery in browser.".into() } else { "Recuperação Cloudflare Trade2 aberta no navegador.".into() });
            }
        } else if id == ID_BTN_INSTALL {
            match installer::install_self_to_localappdata(true, true, false) {
                Ok(p) => set_status_note(if is_en { format!("Installed to {}", p.display()) } else { format!("Instalado em {}", p.display()) }),
                Err(e) => set_status_note(if is_en { format!("Install error: {}", e) } else { format!("Erro na instalação: {}", e) }),
            }
        } else if id == ID_BTN_UNINSTALL {
            installer::run_uninstall();
            win32::PostQuitMessage(0);
            return;
        } else if id == ID_BTN_TOOLTIP_ALIGN {
            if let Ok(mut st) = st_arc.lock() {
                st.tooltip_align = match st.tooltip_align {
                    crate::state::TooltipAlign::LeftScannable => crate::state::TooltipAlign::CenteredClassic,
                    crate::state::TooltipAlign::CenteredClassic => crate::state::TooltipAlign::LeftScannable,
                };
                st.save_config();
            }
        } else if id == ID_BTN_TOOLTIP_SCALE {
            if let Ok(mut st) = st_arc.lock() {
                st.tooltip_scale_pct = match st.tooltip_scale_pct {
                    100 => 115,
                    115 => 130,
                    _ => 100,
                };
                st.save_config();
            }
        } else if id == ID_BTN_CAPTURE_SAFE {
            let cap_now = if let Ok(mut st) = st_arc.lock() {
                st.capture_safe_mode = !st.capture_safe_mode;
                st.save_config();
                st.capture_safe_mode
            } else {
                true
            };
            let ok = win32::apply_capture_safe_affinity(hwnd, cap_now);
            crate::hud::sync_capture_safe_affinity(cap_now);
            set_status_note(if !ok {
                if is_en { "Capture-Safe warning: Win11 affinity verification failed.".into() } else { "Aviso Captura Segura: falha ao verificar afinidade no Win11.".into() }
            } else if cap_now {
                if is_en { "Capture-Safe ON: visible to OBS/ShadowPlay.".into() } else { "Captura Segura ON: visível no OBS/ShadowPlay.".into() }
            } else {
                if is_en { "Capture-Safe EXCLUDE: hidden from screen capture.".into() } else { "Captura Segura OCULTAR: invisível para captura de tela.".into() }
            });
        } else if id == ID_BTN_EXPERT_MODE {
            let cur_exp = st_arc.lock().ok().map(|st| st.expert_mode).unwrap_or(false);
            let opts: [(&str, bool); 2] = if is_en {
                [("Beginner (plain verdicts)", !cur_exp), ("Expert (numeric triage)", cur_exp)]
            } else {
                [("Iniciante (vereditos claros)", !cur_exp), ("Expert (triagem numérica)", cur_exp)]
            };
            if let Some(pick) = show_dropdown_menu(hwnd, ID_BTN_EXPERT_MODE, &opts) {
                let exp_now = pick == 1;
                if let Ok(mut st) = st_arc.lock() {
                    st.expert_mode = exp_now;
                    st.save_config();
                }
                set_status_note(if exp_now {
                    if is_en { "Expert Mode ON: compact numeric triage & smart mod filters.".into() } else { "Modo Expert ON: triagem numérica compacta e filtros inteligentes.".into() }
                } else {
                    if is_en { "Beginner Mode ON: plain-language verdicts & safety cues.".into() } else { "Modo Iniciante ON: vereditos claros e alertas de segurança.".into() }
                });
            }
        } else if id >= ID_ACT_REWARD_BASE {
            let target_idx = (id - ID_ACT_REWARD_BASE) as usize;
            let rewards = collect_campaign_rewards(true);
            if let Some((rid, _)) = rewards.get(target_idx) {
                if let Ok(mut st) = st_arc.lock() {
                    if st.completed_rewards.contains(rid) {
                        st.completed_rewards.remove(rid);
                    } else {
                        st.completed_rewards.insert(rid.clone());
                    }
                    if let Some(cur_zone) = st.current_zone.clone() {
                        if poe2::zone_hint_reward_id(&cur_zone) == Some(rid.as_str()) {
                            let is_en = st.lang == "en";
                            let guide = poe2::lookup_campaign_zone_guide(&cur_zone, st.current_act, st.current_penalty, is_en);
                            let done = st.completed_rewards.contains(rid);
                            if let Some(ref mut zb) = st.zone_guide_bar {
                                zb.bonus_tip = if done {
                                    if is_en {
                                        "✓ Permanent bonus already completed (F9).".to_string()
                                    } else {
                                        "✓ Bônus permanente já concluído (F9).".to_string()
                                    }
                                } else {
                                    guide.bonus_tip
                                };
                            }
                            crate::hud::notify_zone_bar_refresh(&st);
                        }
                    }
                    st.save_config();
                }
            }
        }
        win32::InvalidateRect(hwnd, null(), 0);
    }
}

unsafe fn show_dropdown_menu(hwnd: win32::HWND, hit_id: i32, options: &[(&str, bool)]) -> Option<usize> {
    let menu = win32::CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    for (idx, (label, checked)) in options.iter().enumerate() {
        let flags = win32::MF_STRING | if *checked { win32::MF_CHECKED } else { 0 };
        let w = win32::to_wide(label);
        win32::AppendMenuW(menu, flags, idx + 1, w.as_ptr());
    }
    let mut pt = win32::POINT { x: 0, y: 0 };
    if let Ok(hz) = HIT_ZONES.lock() {
        if let Some(z) = hz.iter().find(|z| z.id == hit_id) {
            pt.x = z.x;
            pt.y = z.y + z.h;
            win32::ClientToScreen(hwnd, &mut pt);
        } else {
            win32::GetCursorPos(&mut pt);
        }
    } else {
        win32::GetCursorPos(&mut pt);
    }
    win32::SetForegroundWindow(hwnd);
    let cmd = win32::TrackPopupMenu(
        menu,
        win32::TPM_LEFTALIGN | win32::TPM_TOPALIGN | win32::TPM_NONOTIFY | win32::TPM_RETURNCMD,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    win32::DestroyMenu(menu);
    if cmd > 0 {
        Some((cmd - 1) as usize)
    } else {
        None
    }
}

unsafe extern "system" fn deck_wnd_proc(
    hwnd: win32::HWND,
    msg: win32::UINT,
    wparam: win32::WPARAM,
    lparam: win32::LPARAM,
) -> win32::LRESULT {
    match msg {
        win32::WM_ERASEBKGND => 1,
        win32::WM_CLOSE => {
            win32::ShowWindow(hwnd, win32::SW_HIDE);
            0
        }
        win32::WM_GETMINMAXINFO => {
            let mmi = lparam as *mut win32::MINMAXINFO;
            if !mmi.is_null() {
                let dpi = win32::GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
                (*mmi).ptMinTrackSize.x = (820.0 * dpi) as i32;
                (*mmi).ptMinTrackSize.y = (520.0 * dpi) as i32;
            }
            0
        }
        win32::WM_GETDPISCALEDSIZE => {
            let new_dpi = (wparam as u32).max(96) as f32;
            let cur_dpi = win32::GetDpiForWindow(hwnd).max(96) as f32;
            let sz = lparam as *mut win32::SIZE;
            if !sz.is_null() && cur_dpi > 0.0 {
                let mut rc = win32::RECT { left: 0, top: 0, right: 0, bottom: 0 };
                win32::GetWindowRect(hwnd, &mut rc);
                let scale = new_dpi / cur_dpi;
                (*sz).cx = (((rc.right - rc.left) as f32) * scale).round().max(820.0 * new_dpi / 96.0) as i32;
                (*sz).cy = (((rc.bottom - rc.top) as f32) * scale).round().max(520.0 * new_dpi / 96.0) as i32;
                return 1;
            }
            0
        }
        win32::WM_DPICHANGED => {
            let suggested = lparam as *const win32::RECT;
            if !suggested.is_null() {
                let r = &*suggested;
                win32::SetWindowPos(
                    hwnd,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    0x0004 | 0x0010,
                );
            }
            win32::InvalidateRect(hwnd, null(), 0);
            0
        }
        win32::WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
            let notches = WHEEL_ACCUM.lock().map(|mut a| a.feed(delta)).unwrap_or(0);
            if notches != 0 {
                let cur = SCROLL_Y.load(Ordering::Relaxed);
                let next = (cur - notches * 36).clamp(0, 360);
                if next != cur {
                    SCROLL_Y.store(next, Ordering::Relaxed);
                    win32::InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        win32::WM_SIZE => {
            win32::InvalidateRect(hwnd, null(), 0);
            0
        }
        win32::WM_MOUSEMOVE => {
            if !MOUSE_TRACKING.swap(true, Ordering::Relaxed) {
                let _ = win32::request_mouse_leave(hwnd);
            }
            let mx = win32::get_x_lparam(lparam);
            let my = win32::get_y_lparam(lparam);
            let mut found = -1;
            if let Ok(zones) = HIT_ZONES.lock() {
                for hz in zones.iter() {
                    if mx >= hz.x && mx <= hz.x + hz.w && my >= hz.y && my <= hz.y + hz.h {
                        found = hz.id;
                        break;
                    }
                }
            }
            let cur_cursor = if found != -1 { win32::IDC_HAND } else { win32::IDC_ARROW as *const u16 };
            win32::SetCursor(win32::LoadCursorW(null_mut(), cur_cursor));
            if found != HOVER_ID.load(Ordering::Relaxed) {
                HOVER_ID.store(found, Ordering::Relaxed);
                win32::InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        win32::WM_MOUSELEAVE => {
            MOUSE_TRACKING.store(false, Ordering::Relaxed);
            if HOVER_ID.swap(-1, Ordering::Relaxed) != -1 {
                win32::InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        win32::WM_LBUTTONDOWN => {
            let mx = win32::get_x_lparam(lparam);
            let my = win32::get_y_lparam(lparam);
            let zones_copy = HIT_ZONES.lock().map(|z| z.clone()).unwrap_or_default();
            for hz in zones_copy {
                if mx >= hz.x && mx <= hz.x + hz.w && my >= hz.y && my <= hz.y + hz.h {
                    FOCUSED_IDX.store(-1, Ordering::Relaxed);
                    handle_click(hwnd, hz.id);
                    break;
                }
            }
            0
        }
        win32::WM_KEYDOWN => {
            if wparam == win32::VK_ESCAPE {
                if FOCUSED_IDX.swap(-1, Ordering::Relaxed) >= 0 {
                    win32::InvalidateRect(hwnd, null(), 0);
                } else {
                    win32::ShowWindow(hwnd, win32::SW_HIDE);
                }
                return 0;
            }
            if wparam == win32::VK_TAB {
                let total = HIT_ZONES.lock().map(|z| z.len() as i32).unwrap_or(0);
                if total > 0 {
                    let shift = (win32::GetKeyState(win32::VK_SHIFT) as u16 & 0x8000) != 0;
                    let cur = FOCUSED_IDX.load(Ordering::Relaxed);
                    let next = if shift {
                        if cur <= 0 { total - 1 } else { cur - 1 }
                    } else {
                        (cur + 1) % total
                    };
                    FOCUSED_IDX.store(next, Ordering::Relaxed);
                    win32::InvalidateRect(hwnd, null(), 0);
                }
                return 0;
            }
            if wparam == win32::VK_RETURN as usize {
                let focused_idx = FOCUSED_IDX.load(Ordering::Relaxed);
                if focused_idx >= 0 {
                    let target_id = HIT_ZONES.lock().ok().and_then(|z| z.get(focused_idx as usize).map(|h| h.id));
                    if let Some(id) = target_id {
                        handle_click(hwnd, id);
                        return 0;
                    }
                }
            }
            if (0x31..=0x36).contains(&wparam) {
                ACTIVE_TAB.store(wparam - 0x31, Ordering::Relaxed);
                SCROLL_Y.store(0, Ordering::Relaxed);
                FOCUSED_IDX.store(-1, Ordering::Relaxed);
                win32::InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            win32::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        win32::WM_PAINT => {
            let mut ps: win32::PAINTSTRUCT = std::mem::zeroed();
            let hdc = win32::BeginPaint(hwnd, &mut ps);
            let mut rc = win32::RECT { left: 0, top: 0, right: 0, bottom: 0 };
            win32::GetClientRect(hwnd, &mut rc);
            let w = (rc.right - rc.left).max(1);
            let h = (rc.bottom - rc.top).max(1);
            let dpi = win32::GetDpiForWindow(hwnd).max(96);
            let scale = dpi as f32 / 96.0;

            let mem_dc = win32::CreateCompatibleDC(hdc);
            let bmi = win32::BITMAPINFO {
                bmiHeader: win32::BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<win32::BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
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
            let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = win32::SelectObject(mem_dc, hbmp);

            let mut g: *mut c_void = null_mut();
            if win32::GdipCreateFromHDC(mem_dc, &mut g) == 0 && !g.is_null() {
                if let Some(st_arc) = DECK_STATE.get() {
                    if let Ok(st) = st_arc.lock() {
                        paint_deck_surface(
                            g,
                            w,
                            h,
                            &st,
                            ACTIVE_TAB.load(Ordering::Relaxed),
                            HOVER_ID.load(Ordering::Relaxed),
                            scale,
                            SCROLL_Y.load(Ordering::Relaxed),
                            true,
                        );
                        let focused_idx = FOCUSED_IDX.load(Ordering::Relaxed);
                        if focused_idx >= 0 {
                            if let Ok(zones) = HIT_ZONES.lock() {
                                if let Some(hz) = zones.get(focused_idx as usize) {
                                    stroke_rect(g, C_BRASS, 2.0, hz.x as f32, hz.y as f32, hz.w as f32, hz.h as f32);
                                }
                            }
                        }
                    }
                }
                win32::GdipDeleteGraphics(g);
            }

            win32::BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, win32::SRCCOPY);
            win32::SelectObject(mem_dc, old);
            win32::DeleteObject(hbmp);
            win32::DeleteDC(mem_dc);
            win32::EndPaint(hwnd, &ps);
            0
        }
        _ => win32::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn init_native_deck(state: Arc<Mutex<AppState>>, show_initially: bool) {
    let _ = DECK_STATE.set(Arc::clone(&state));
    unsafe {
        let hinst = win32::GetModuleHandleW(null());
        let cls = win32::to_wide("VaalSightNativeDeckClass");
        let icon = win32::load_app_icon();
        let wc = win32::WNDCLASSEXW {
            cbSize: std::mem::size_of::<win32::WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(deck_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: icon,
            hCursor: win32::LoadCursorW(null_mut(), win32::IDC_ARROW as *const u16),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: cls.as_ptr(),
            hIconSm: icon,
        };
        win32::RegisterClassExW(&wc);

        let w = 940;
        let h = 600;
        let sx = win32::GetSystemMetrics(win32::SM_CXSCREEN);
        let sy = win32::GetSystemMetrics(win32::SM_CYSCREEN);
        let x = ((sx - w) / 2).max(40);
        let y = ((sy - h) / 2).max(40);

        let title = win32::to_wide("VaalSight — Path of Exile 2");
        let created = win32::CreateWindowExW(
            0,
            cls.as_ptr(),
            title.as_ptr(),
            win32::WS_OVERLAPPEDWINDOW,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        DECK_HWND.store(created, Ordering::Release);

        if !created.is_null() {
            win32::apply_dark_titlebar(created);
            let caption_col: u32 = 0x000A_0B0C;
            let border_col: u32 = 0x0024_343F;
            let text_col: u32 = 0x00CE_DFE8;
            let _ = win32::DwmSetWindowAttribute(created, win32::DWMWA_CAPTION_COLOR, &caption_col as *const u32 as *const c_void, 4);
            let _ = win32::DwmSetWindowAttribute(created, win32::DWMWA_BORDER_COLOR, &border_col as *const u32 as *const c_void, 4);
            let _ = win32::DwmSetWindowAttribute(created, win32::DWMWA_TEXT_COLOR, &text_col as *const u32 as *const c_void, 4);
            let cap_safe = state.lock().map(|s| s.capture_safe_mode).unwrap_or(true);
            let _ = win32::apply_capture_safe_affinity(created, cap_safe);

            if show_initially {
                win32::ShowWindow(created, win32::SW_SHOW);
            }
        }
    }
}

/// Shows and focuses the native Command Deck instantly (optionally jumping to Items & Trade2 tab).
pub fn show_or_focus_deck(tab_override: Option<usize>) {
    unsafe {
        let hwnd = DECK_HWND.load(Ordering::Acquire);
        if hwnd.is_null() {
            return;
        }
        if let Some(t) = tab_override {
            ACTIVE_TAB.store(t, Ordering::Relaxed);
            SCROLL_Y.store(0, Ordering::Relaxed);
        }
        win32::ShowWindow(hwnd, win32::SW_SHOW);
        win32::ShowWindow(hwnd, win32::SW_RESTORE);
        win32::SetWindowPos(
            hwnd,
            win32::HWND_TOPMOST,
            0,
            0,
            0,
            0,
            win32::SWP_NOMOVE | win32::SWP_NOSIZE,
        );
        win32::SetForegroundWindow(hwnd);
        win32::SetWindowPos(
            hwnd,
            win32::HWND_NOTOPMOST,
            0,
            0,
            0,
            0,
            win32::SWP_NOMOVE | win32::SWP_NOSIZE | win32::SWP_NOACTIVATE,
        );
        win32::InvalidateRect(hwnd, null(), 0);
    }
}

pub fn invalidate_deck() {
    unsafe {
        let hwnd = DECK_HWND.load(Ordering::Acquire);
        if !hwnd.is_null() && win32::IsWindowVisible(hwnd) != 0 {
            win32::InvalidateRect(hwnd, null(), 0);
        }
    }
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

/// Renders 3 desktop-resolution BMPs of the new standalone native ARPG Command Deck for visual audit.
pub fn render_deck_audit_pngs(out_dir: &Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let mut st = AppState::new(0);
    st.lang = "pt".to_string();
    let sample_weapon = crate::item_engine::evaluate_item(
        crate::data::sample_items()[0].1,
        &st.equipped,
        None,
        &st.league,
        "pt",
        Some(&st.build_profile),
    );
    st.last_decision = sample_weapon;
    st.last_price_check = Some(crate::economy::PriceCheckResult {
        ok: true,
        source: "trade2-live".into(),
        mode: "similar".into(),
        status_used: "securable".into(),
        median_ex: 14.5,
        median_div: 0.12,
        range_low_ex: 12.0,
        range_high_ex: 18.0,
        confidence: "HIGH".into(),
        filtered_fixers: 1,
        deduped_accounts: 0,
        total_found: 42,
        guardrails_applied: vec!["Base: Bombard Crossbow".into(), "Q20 DPS >= 410".into()],
        listings: vec![
            crate::economy::ListingRow { price: 4.0, currency: "exalted".into(), exalted_equiv: 4.0, seller: "PriceFixer99".into(), indexed: "2026-12-30".into(), is_stale_fixer: true },
            crate::economy::ListingRow { price: 12.0, currency: "exalted".into(), exalted_equiv: 12.0, seller: "ExileMerc".into(), indexed: "2026-12-30".into(), is_stale_fixer: false },
            crate::economy::ListingRow { price: 14.5, currency: "exalted".into(), exalted_equiv: 14.5, seller: "WraeclastCraft".into(), indexed: "2026-12-30".into(), is_stale_fixer: false },
            crate::economy::ListingRow { price: 18.0, currency: "exalted".into(), exalted_equiv: 18.0, seller: "VaalTrader".into(), indexed: "2026-12-30".into(), is_stale_fixer: false },
        ],
        error: None,
    });
    st.push_price_check_history(crate::state::PriceCheckHistoryEntry {
        item_name: "Woe Bite Bombard Crossbow".into(),
        median_ex: 14.5,
        currency: "exalted".into(),
        listings: 42,
        verdict: "HIGH".into(),
    });
    st.push_price_check_history(crate::state::PriceCheckHistoryEntry {
        item_name: "The Adorned Diamond".into(),
        median_ex: 480.0,
        currency: "divine".into(),
        listings: 19,
        verdict: "GG ROLL".into(),
    });
    st.record_map_run("Savannah (T15)", 185, 0, 0.45);
    st.record_map_run("Crypt (T15)", 210, 0, 0.62);
    st.record_map_run("Mire (T16)", 240, 1, 0.38);

    let shots: [(&str, &str, usize, i32, i32, f32); 10] = [
        ("06_deck_home_pt.bmp", "pt", 0, 940, 600, 1.0),
        ("07_deck_items_trade2.bmp", "pt", 1, 940, 600, 1.0),
        ("08_deck_home_en.bmp", "en", 0, 940, 600, 1.0),
        ("09_deck_session.bmp", "pt", 2, 940, 600, 1.0),
        ("10_deck_regex.bmp", "pt", 3, 940, 600, 1.0),
        ("11_deck_acts.bmp", "pt", 4, 940, 600, 1.0),
        ("12_deck_setup.bmp", "pt", 5, 940, 600, 1.0),
        ("13_deck_dpi150.bmp", "en", 0, 1410, 900, 1.5),
        ("14_deck_dpi125.bmp", "pt", 0, 1175, 750, 1.25),
        ("15_deck_dpi200.bmp", "en", 1, 1880, 1200, 2.0),
    ];

    let mut written = Vec::new();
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

        for (fname, lang, tab, w, h, scale) in shots {
            st.lang = lang.to_string();
            st.last_decision = crate::item_engine::evaluate_item(
                crate::data::sample_items()[0].1,
                &st.equipped,
                None,
                &st.league,
                lang,
                Some(&st.build_profile),
            );
            let mem_dc = win32::CreateCompatibleDC(screen_dc);
            let bmi = win32::BITMAPINFO {
                bmiHeader: win32::BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<win32::BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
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
            let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = win32::SelectObject(mem_dc, hbmp);
            let mut g: *mut c_void = null_mut();
            if win32::GdipCreateFromHDC(mem_dc, &mut g) == 0 && !g.is_null() {
                paint_deck_surface(g, w, h, &st, tab, -1, scale, 0, false);
                win32::GdipDeleteGraphics(g);
            }
            if !bits.is_null() {
                let slice = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
                let out_path = out_dir.join(fname);
                write_bmp_32(&out_path, w, h, slice)?;
                written.push(out_path.to_string_lossy().to_string());
            }
            win32::SelectObject(mem_dc, old);
            win32::DeleteObject(hbmp);
            win32::DeleteDC(mem_dc);
        }

        win32::ReleaseDC(null_mut(), screen_dc);
        crate::poe2_theme::release_embedded_ofl_font_collection();
        if gdi_token != 0 {
            win32::GdiplusShutdown(gdi_token);
        }
    }
    Ok(written)
}

/// Computes a display-safe font size in px for Deck UI elements via `platform::clamp_font_px_for_display`.
pub fn deck_clamped_font_px(base_px: f32, viewport_w: u32, viewport_h: u32, scale_pct: u32) -> f32 {
    let dpi = (scale_pct as f32 / 100.0).clamp(1.0, 2.0);
    crate::platform::clamp_font_px_for_display(base_px, viewport_w, viewport_h, dpi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deck_clamped_font_px_steam_deck_and_4k() {
        let deck_px = deck_clamped_font_px(10.0, 1280, 800, 100);
        assert!(deck_px >= 12.0, "Steam Deck 800p font floor must be >= 12px, got {}", deck_px);
        let uhd_px = deck_clamped_font_px(14.0, 3840, 2160, 150);
        assert!(uhd_px >= 14.0, "4K HiDPI font must scale safely, got {}", uhd_px);
    }

    #[test]
    fn test_deck_bmp_header_writer_valid_magic() {
        let tmp = std::env::temp_dir().join("vaalsight_deck_unit_test.bmp");
        let px = vec![0xFFu8; 4 * 4 * 4];
        write_bmp_32(&tmp, 4, 4, &px).expect("write_bmp_32 must succeed");
        let raw = std::fs::read(&tmp).expect("bmp must exist");
        assert_eq!(&raw[0..2], b"BM");
        let _ = std::fs::remove_file(&tmp);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_deck_visual_qa_all_tabs_and_dpi() {
        let mut st = AppState::new(0);
        st.lang = "pt".to_string();
        st.last_decision = crate::item_engine::evaluate_item(
            crate::data::sample_items()[0].1,
            &st.equipped,
            None,
            &st.league,
            "pt",
            Some(&st.build_profile),
        );
        st.record_map_run("Savannah (T15)", 180, 0, 0.48);

        let cases: [(&str, usize, i32, i32, f32); 9] = [
            ("HOME@100%", 0, 940, 600, 1.0),
            ("ITEMS@100%", 1, 940, 600, 1.0),
            ("SESSION@100%", 2, 940, 600, 1.0),
            ("REGEX@100%", 3, 940, 600, 1.0),
            ("ACTS@100%", 4, 940, 600, 1.0),
            ("SETUP@100%", 5, 940, 600, 1.0),
            ("HOME@125%", 0, 1175, 750, 1.25),
            ("HOME@150%", 0, 1410, 900, 1.5),
            ("ITEMS@200%", 1, 1880, 1200, 2.0),
        ];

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

            for (label, tab, w, h, scale) in cases {
                let mem_dc = win32::CreateCompatibleDC(screen_dc);
                let bmi = win32::BITMAPINFO {
                    bmiHeader: win32::BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<win32::BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h,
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
                let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                let old = win32::SelectObject(mem_dc, hbmp);
                let mut g: *mut c_void = null_mut();
                if win32::GdipCreateFromHDC(mem_dc, &mut g) == 0 && !g.is_null() {
                    paint_deck_surface(g, w, h, &st, tab, -1, scale, 0, false);
                    win32::GdipDeleteGraphics(g);
                }
                assert!(!bits.is_null(), "{} failed DIB allocation", label);
                let bgra = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
                let lum = |r: u8, g: u8, b: u8| -> f32 {
                    0.2126 * (r as f32 / 255.0) + 0.7152 * (g as f32 / 255.0) + 0.0722 * (b as f32 / 255.0)
                };
                let hdr_h = (52.0 * scale) as i32;
                let side_w = (176.0 * scale) as i32;
                let mut body_max = 0.0f32;
                let mut body_bg_sum = 0.0f32;
                let mut body_bg_cnt = 0u32;
                let mut side_max = 0.0f32;
                let mut right_clip = 0u32;
                let mut bottom_clip = 0u32;
                for y in (hdr_h + 4)..(h - 4) {
                    for x in 8..(w - 4) {
                        let idx = ((y * w + x) * 4) as usize;
                        let l = lum(bgra[idx + 2], bgra[idx + 1], bgra[idx]);
                        if x < side_w - 6 {
                            if l > side_max { side_max = l; }
                        } else if x > side_w + 8 {
                            if l > body_max { body_max = l; }
                            if l < 0.10 {
                                body_bg_sum += l;
                                body_bg_cnt += 1;
                            }
                            if x >= w - 8 && l > 0.55 { right_clip += 1; }
                        }
                        if y >= h - 6 && x > side_w + 8 && x < w - 10 && l > 0.55 {
                            bottom_clip += 1;
                        }
                    }
                }
                let bg_avg = if body_bg_cnt > 0 { body_bg_sum / body_bg_cnt as f32 } else { 0.03 };
                let cr = (body_max + 0.05) / (bg_avg + 0.05);
                println!(
                    "DECK_QA[{}] {}x{} | side_peak={:.2} body_peak={:.2} CR={:.1}:1 | right_clip={} bottom_clip={}",
                    label, w, h, side_max, body_max, cr, right_clip, bottom_clip
                );
                assert!(cr >= 4.5, "{} failed WCAG AA contrast: {:.1}:1", label, cr);
                assert!(side_max >= 0.35, "{} sidebar text too dim: {:.2}", label, side_max);
                assert!(right_clip == 0, "{} right-edge clipping detected: {} px", label, right_clip);
                assert!(bottom_clip == 0, "{} bottom-edge clipping detected: {} px", label, bottom_clip);

                win32::SelectObject(mem_dc, old);
                win32::DeleteObject(hbmp);
                win32::DeleteDC(mem_dc);
            }

            win32::ReleaseDC(null_mut(), screen_dc);
            crate::poe2_theme::release_embedded_ofl_font_collection();
            if gdi_token != 0 {
                win32::GdiplusShutdown(gdi_token);
            }
        }
    }
}
