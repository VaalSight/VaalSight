#![allow(dead_code)]
//! Native 0% GPU/VRAM Win32 UpdateLayeredWindow + GDI+ In-Game HUD,
//! Multi-Monitor PoE 2 Anchoring, Cursor-Anchored Ctrl+D / Ctrl+Alt+D Pin Cards,
//! GGG ToS-Compliant 1-Action Chat Macros (Alt+H /hideout, F4 /exit),
//! System Tray (Shell_NotifyIconW + TaskbarCreated recovery),
//! Global Hotkeys (F4..F11, Ctrl+D, Ctrl+Alt+D, Alt+H), and Passive Clipboard Listener.

use crate::deck_ui;
use crate::economy;
use crate::item_engine::evaluate_item;
use crate::state::AppState;
use crate::win32;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;

static GLOBAL_STATE: OnceLock<Arc<Mutex<AppState>>> = OnceLock::new();
static HUD_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static ZONE_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static ALT_PEEK_HIDDEN: AtomicBool = AtomicBool::new(false);
static ZONE_BAR_SHOWN: AtomicBool = AtomicBool::new(false);

/// Updates Win32 `SetWindowDisplayAffinity` on the live HUD and Zone Bar overlay windows immediately.
pub fn sync_capture_safe_affinity(capture_safe: bool) {
    let hwnd = HUD_HWND.load(Ordering::Acquire);
    if !hwnd.is_null() {
        let _ = win32::apply_capture_safe_affinity(hwnd, capture_safe);
    }
    let zhwnd = ZONE_HWND.load(Ordering::Acquire);
    if !zhwnd.is_null() {
        let _ = win32::apply_capture_safe_affinity(zhwnd, capture_safe);
    }
}
static OWNER_HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);
static FADE_ALPHA: AtomicU8 = AtomicU8::new(255);

const TIMER_HOLD: usize = 101;
const TIMER_FADE: usize = 102;
const TIMER_FG_WATCH: usize = 103;

const HK_PIN: i32 = 1;
const HK_WEAPON: i32 = 2;
const HK_HUD: i32 = 3;
const HK_EQUIP: i32 = 4;
const HK_LAUNCHER: i32 = 5;
const HK_LANG: i32 = 6;
const HK_REGEX: i32 = 7;
const HK_PRICE_CHECK: i32 = 8;      // Ctrl+D
const HK_PRICE_PIN: i32 = 9;        // Ctrl+Alt+D
const HK_HIDEOUT: i32 = 10;         // Alt+H
const HK_LOGOUT: i32 = 11;          // F4 (/exit when PoE 2 is foreground)
const HK_PRICE_CHECK_ALT: i32 = 12; // F2 (WASD-safe Price Check)
const HK_PRICE_PIN_ALT: i32 = 13;   // Shift+F2 (WASD-safe Pin Card)

const MENU_OPEN: usize = 1001;
const MENU_TOGGLE_HUD: usize = 1002;
const MENU_EDIT_LAYOUT: usize = 1003;
const MENU_DENSITY: usize = 1004;
const MENU_TWINK: usize = 1005;
const MENU_LANG: usize = 1006;
const MENU_COLORBLIND: usize = 1007;
const MENU_EXIT: usize = 1099;

pub const POPOVER_CHECK_BASE: usize = 2000;
pub const POPOVER_BTN_WHISPER: usize = 2101;
pub const POPOVER_BTN_TRADE2: usize = 2102;
pub const POPOVER_BTN_PIN: usize = 2103;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopoverSection {
    Implicit,
    Augment,
    Explicit,
}

#[derive(Debug, Clone)]
pub struct PopoverModRow {
    pub section: PopoverSection,
    pub text: String,
    pub checked: bool,
    pub tier_badge: String,
    pub is_top_tier: bool,
}

/// Onda K Layer-1 Ultra-Compact Micro-Card layout (<= 360x82px at 100% DPI).
#[derive(Debug, Clone)]
pub struct MicroCardLayout {
    pub width: i32,
    pub height: i32,
    pub title: String,
    pub subtitle: String,
    pub cvd_glyph: &'static str,
    pub severity: String,
}

/// Corridor-safe Micro-Card max width (`<= 320px`) leaving >= 37px breathing margin on each side
/// inside the 394px center corridor between PoE 2's pinned Stash Dropdown and Inventory at 1080p.
pub const MICRO_CARD_MAX_W: i32 = 320;

/// Onda 3 (#6): Detects Salvage Bench (sockets/quality) or Reforging Bench 3-to-1 candidates
/// so players never vendor Artificer/Quality scraps or stackable Waystones/Runes by accident.
pub fn detect_salvage_or_reforge_tag(item: &crate::item_engine::ParsedItem) -> Option<&'static str> {
    let cls = item.item_class.to_ascii_lowercase();
    if cls.contains("waystone") || cls.contains("rune") || cls.contains("soul core") {
        return Some("[REFORGE 3:1]");
    }
    if item.rune_sockets > 0 || item.quality >= 5 {
        return Some("[SALVAGE]");
    }
    None
}

pub fn build_micro_card_layout(dec: &crate::item_engine::ItemDecision, is_en: bool) -> MicroCardLayout {
    build_micro_card_layout_for_mode(dec, is_en, false)
}

/// Mode-aware Micro-Card builder:
/// - Beginner Mode (`expert_mode = false`): plain-language verdict + 1-line "Why?" + Sanctified/Corrupted safety cue.
/// - Expert Mode (`expert_mode = true`): ultra-compact numeric triage (`ilvl | P:x/3 S:y/3 | flags`), zero prose fluff.
pub fn build_micro_card_layout_for_mode(
    dec: &crate::item_engine::ItemDecision,
    is_en: bool,
    expert_mode: bool,
) -> MicroCardLayout {
    let glyph = crate::poe2_theme::verdict_cvd_glyph(&dec.verdict);
    let (title, subtitle) = if expert_mode {
        let mut flags = Vec::new();
        if dec.item.is_sanctified {
            flags.push("SANCT");
        }
        if dec.item.is_corrupted {
            flags.push("CORR");
        }
        if dec.item.is_exceptional {
            flags.push("EXCEP");
        }
        let flag_str = if flags.is_empty() { String::new() } else { format!(" · {}", flags.join("/")) };
        let t = format!("{} {} [i{}]{}", glyph, dec.item.name, dec.item.item_level, flag_str);
        let sub = format!(
            "Mods:{} · Imp:{} · Aug:{} · Ctrl+D Comps",
            dec.item.explicit_mods.len(),
            dec.item.implicit_mods.len(),
            dec.item.augment_mods.len()
        );
        (t, sub)
    } else {
        let t = format!("{} {} · {}", glyph, dec.verdict, dec.item.name);
        let mut sub = if dec.reason.trim().is_empty() {
            if is_en { "Ctrl+D Live Popover · Esc Close".to_string() } else { "Ctrl+D Popover · Esc Fechar".to_string() }
        } else {
            dec.reason.clone()
        };
        if dec.item.is_sanctified {
            sub = if is_en {
                format!("LOCKED (Sanctified 0.8-1.2x) · {}", sub)
            } else {
                format!("TRAVADO (Sanctified 0.8-1.2x) · {}", sub)
            };
        } else if dec.item.is_corrupted {
            sub = if is_en {
                format!("CORRUPTED (No craft) · {}", sub)
            } else {
                format!("CORROMPIDO (Sem craft) · {}", sub)
            };
        }
        if let Some(bench_tag) = detect_salvage_or_reforge_tag(&dec.item) {
            sub = format!("{} · {}", bench_tag, sub);
        }
        (t, sub)
    };
    let est_w = (188.0 + (title.chars().count().min(28) as f32) * 4.6).clamp(260.0, MICRO_CARD_MAX_W as f32) as i32;
    MicroCardLayout {
        width: est_w.min(MICRO_CARD_MAX_W),
        height: 78,
        title,
        subtitle,
        cvd_glyph: glyph,
        severity: dec.severity.clone(),
    }
}

/// Onda J+: True non-colliding cursor placement clearing PoE 2's ~420px native tooltip.
/// - Inventory (cursor > 55% width): docks cleanly to the LEFT of the native tooltip (~235px clearance).
/// - Stash/Vendor (cursor <= 55% width): docks cleanly to the RIGHT of the native tooltip (~235px clearance).
pub fn compute_non_colliding_overlay_pos(
    cursor_x: i32,
    cursor_y: i32,
    card_w: i32,
    card_h: i32,
    mon_left: i32,
    mon_top: i32,
    mon_w: i32,
    mon_h: i32,
) -> (i32, i32) {
    let right_zone_x = mon_left + ((mon_w as f32) * 0.55) as i32;
    // Wide clearance scaled to monitor width so 4-6 mod PoE 2 native tooltips never collide
    let native_half_w = ((mon_w as f32) * 0.165).clamp(275.0, 340.0) as i32;
    let raw_x = if cursor_x > right_zone_x {
        cursor_x - native_half_w - card_w
    } else {
        cursor_x + native_half_w
    };
    let min_x = mon_left + 12;
    let max_x = (mon_left + mon_w - card_w - 12).max(min_x);
    let min_y = mon_top + 12;
    let max_y = (mon_top + mon_h - card_h - 12).max(min_y);
    // Align vertically near the hovered slot so eye travel from native tooltip to VaalSight is purely horizontal
    let raw_y = cursor_y - 24;
    (raw_x.clamp(min_x, max_x), raw_y.clamp(min_y, max_y))
}

fn estimate_wrapped_lines(text: &str, chars_per_line: usize) -> usize {
    if text.trim().is_empty() {
        return 0;
    }
    let cpl = chars_per_line.max(20);
    let mut total = 0usize;
    for para in text.split('\n') {
        let mut cur = 0usize;
        let mut lines = 1usize;
        for word in para.split_whitespace() {
            let wlen = word.chars().count();
            if cur == 0 {
                cur = wlen;
            } else if cur + 1 + wlen <= cpl {
                cur += 1 + wlen;
            } else {
                lines += 1;
                cur = wlen;
            }
        }
        total += lines;
    }
    total.clamp(1, 5)
}

/// Onda K: Auto-hide logic when Path of Exile 2 is not the foreground window.
pub fn should_auto_hide_for_foreground(
    poe2_is_fg: bool,
    overlay_is_fg: bool,
    pinned: bool,
    edit_mode: bool,
) -> bool {
    if poe2_is_fg || overlay_is_fg || pinned || edit_mode {
        return false;
    }
    true
}

#[derive(Debug, Clone)]
pub struct CursorPopoverState {
    pub item_name: String,
    pub base_type: String,
    pub anchor_x: i32,
    pub anchor_y: i32,
    pub visible: bool,
    pub pinned: bool,
    pub roll_tolerance_pct: f64,
    pub rows: Vec<PopoverModRow>,
    pub active_stat_labels: Vec<String>,
    pub active_stat_count: usize,
    pub buyout_median_ex: f64,
    pub buyout_median_div: f64,
    pub buyout_listings: usize,
}

fn infer_popover_mod_tier(mod_text: &str) -> (String, bool) {
    let low = mod_text.to_ascii_lowercase();
    let num: f64 = mod_text
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f64>().ok())
        .next()
        .unwrap_or(0.0);
    if low.contains("maximum life") {
        if num >= 110.0 { ("T1".into(), true) } else if num >= 85.0 { ("T2".into(), false) } else if num >= 60.0 { ("T3".into(), false) } else { ("T5".into(), false) }
    } else if low.contains("resistance") {
        if num >= 36.0 { ("T1".into(), true) } else if num >= 28.0 { ("T2".into(), false) } else if num >= 20.0 { ("T3".into(), false) } else { ("T5".into(), false) }
    } else if low.contains("movement speed") {
        if num >= 30.0 { ("T1".into(), true) } else if num >= 25.0 { ("T2".into(), false) } else { ("T4".into(), false) }
    } else if low.contains("spirit") {
        if num >= 45.0 { ("T1".into(), true) } else if num >= 30.0 { ("T2".into(), false) } else { ("T4".into(), false) }
    } else if low.contains("physical damage") {
        if num >= 20.0 { ("T2".into(), false) } else { ("T4".into(), false) }
    } else if num >= 25.0 {
        ("T2".into(), false)
    } else if num >= 10.0 {
        ("T3".into(), false)
    } else {
        ("T6".into(), false)
    }
}

/// Returns true when an explicit modifier is high-value meta (T1/T2 or key build stat)
/// so the Ctrl+D Trade2 Popover pre-selects only meaningful mods instead of checking dead affixes.
pub fn is_high_value_popover_mod(mod_text: &str, is_top_tier: bool) -> bool {
    if is_top_tier {
        return true;
    }
    let low = mod_text.to_ascii_lowercase();
    low.contains("level of all")
        || low.contains("movement speed")
        || low.contains("spirit")
        || low.contains("maximum life")
        || low.contains("energy shield")
        || low.contains("resistance")
        || low.contains("critical")
        || low.contains("physical damage")
        || low.contains("attack speed")
        || low.contains("cast speed")
}

pub fn partition_item_mods_for_popover(item: &crate::item_engine::ParsedItem) -> Vec<PopoverModRow> {
    let mut out = Vec::new();
    for m in &item.implicit_mods {
        out.push(PopoverModRow { section: PopoverSection::Implicit, text: m.clone(), checked: false, tier_badge: "IMP".into(), is_top_tier: false });
    }
    for m in &item.augment_mods {
        out.push(PopoverModRow { section: PopoverSection::Augment, text: m.clone(), checked: false, tier_badge: "AUG".into(), is_top_tier: false });
    }
    let mut any_checked = false;
    let first_exp_idx = out.len();
    for m in &item.explicit_mods {
        let (tier_badge, is_top_tier) = infer_popover_mod_tier(m);
        let checked = is_high_value_popover_mod(m, is_top_tier);
        if checked {
            any_checked = true;
        }
        out.push(PopoverModRow { section: PopoverSection::Explicit, text: m.clone(), checked, tier_badge, is_top_tier });
    }
    // Guarantee at least the first explicit mod is checked if none matched high-value heuristics
    if !any_checked && out.len() > first_exp_idx {
        out[first_exp_idx].checked = true;
    }
    out
}

impl CursorPopoverState {
    pub fn from_item(item: &crate::item_engine::ParsedItem, anchor_x: i32, anchor_y: i32) -> Self {
        let rows = partition_item_mods_for_popover(item);
        let mut st = Self {
            item_name: item.name.clone(),
            base_type: item.item_class.clone(),
            anchor_x,
            anchor_y,
            visible: true,
            pinned: false,
            roll_tolerance_pct: 10.0,
            rows,
            active_stat_labels: Vec::new(),
            active_stat_count: 0,
            buyout_median_ex: 0.0,
            buyout_median_div: 0.0,
            buyout_listings: 0,
        };
        st.rebuild_live_filters(item, "similar");
        st
    }

    pub fn update_buyout_median(&mut self, listings_ex: &[f64], div_in_ex: f64) {
        if listings_ex.is_empty() {
            self.buyout_median_ex = 0.0;
            self.buyout_median_div = 0.0;
            self.buyout_listings = 0;
            return;
        }
        let mut sorted: Vec<f64> = listings_ex.iter().copied().filter(|v| *v > 0.0).collect();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if sorted.is_empty() {
            return;
        }
        let mid = sorted.len() / 2;
        let med = if sorted.len() % 2 == 1 {
            sorted[mid]
        } else {
            (sorted[mid - 1] + sorted[mid]) * 0.5
        };
        self.buyout_median_ex = med;
        self.buyout_median_div = if div_in_ex > 0.0 { med / div_in_ex } else { 0.0 };
        self.buyout_listings = sorted.len();
    }

    pub fn dismiss_with_esc(&mut self) {
        self.visible = false;
        self.pinned = false;
    }

    pub fn rebuild_live_filters(&mut self, item: &crate::item_engine::ParsedItem, mode: &str) {
        let mut filtered_item = item.clone();
        filtered_item.explicit_mods = self
            .rows
            .iter()
            .filter(|r| r.checked)
            .map(|r| r.text.clone())
            .collect();
        let (filters, labels) = economy::build_trade2_stat_filters(&filtered_item, mode, self.roll_tolerance_pct);
        self.active_stat_count = filters.len();
        self.active_stat_labels = labels;
    }

    pub fn adjust_roll_tolerance(&mut self, wheel_notches: i32, item: &crate::item_engine::ParsedItem) {
        self.roll_tolerance_pct = (self.roll_tolerance_pct + (wheel_notches as f64) * 5.0).clamp(0.0, 40.0);
        self.rebuild_live_filters(item, "similar");
    }

    pub fn toggle_mod_checkbox(&mut self, idx: usize, item: &crate::item_engine::ParsedItem) {
        if let Some(row) = self.rows.get_mut(idx) {
            row.checked = !row.checked;
        }
        self.rebuild_live_filters(item, "similar");
    }

    pub fn should_auto_dismiss(&self, cur_x: i32, cur_y: i32, ctrl_held: bool) -> bool {
        if !self.visible || self.pinned || ctrl_held {
            return false;
        }
        let dx = (cur_x - self.anchor_x) as f64;
        let dy = (cur_y - self.anchor_y) as f64;
        (dx * dx + dy * dy).sqrt() > 220.0
    }
}

/// Instant Esc dismissal helper for both Micro-Card HUD and live Torment Paw Popover.
pub fn dismiss_hud_and_popover(state: &mut AppState, popover: &mut Option<CursorPopoverState>) {
    state.hud_visible = false;
    if let Some(ref mut b) = state.hud_banner {
        b.pinned = false;
    }
    if let Some(ref mut p) = popover {
        p.dismiss_with_esc();
    }
    *popover = None;
}

pub fn notify_hud_refresh(state: &AppState) {
    if state.hud_owner_hwnd != 0 {
        unsafe {
            win32::PostMessageW(state.hud_owner_hwnd as win32::HWND, win32::WM_APP_HUD_REFRESH, 0, 0);
        }
    }
}

pub fn notify_zone_bar_refresh(state: &AppState) {
    if state.hud_owner_hwnd != 0 {
        unsafe {
            win32::PostMessageW(state.hud_owner_hwnd as win32::HWND, win32::WM_APP_ZONE_BAR_REFRESH, 0, 0);
        }
    }
}

pub fn notify_edit_layout(state: &AppState) {
    if state.hud_owner_hwnd != 0 {
        unsafe {
            win32::PostMessageW(state.hud_owner_hwnd as win32::HWND, win32::WM_APP_EDIT_LAYOUT, 0, 0);
        }
    }
}

pub fn notify_toggle_hud(state: &AppState) {
    if state.hud_owner_hwnd != 0 {
        unsafe {
            win32::PostMessageW(state.hud_owner_hwnd as win32::HWND, win32::WM_APP_TOGGLE_HUD, 0, 0);
        }
    }
}

fn add_tray_icon(hwnd: win32::HWND) {
    unsafe {
        let mut nid: win32::NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<win32::NOTIFYICONDATAW>() as win32::DWORD;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = win32::NIF_MESSAGE | win32::NIF_ICON | win32::NIF_TIP;
        nid.uCallbackMessage = win32::WM_APP_TRAY;
        nid.hIcon = win32::load_app_icon();
        let tip = win32::to_wide("VaalSight — PoE 2 Native 0% GPU Overlay (F9 · Ctrl+D)");
        let copy_len = tip.len().min(nid.szTip.len() - 1);
        nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
        win32::Shell_NotifyIconW(win32::NIM_ADD, &nid);
    }
}

fn remove_tray_icon(hwnd: win32::HWND) {
    unsafe {
        let mut nid: win32::NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<win32::NOTIFYICONDATAW>() as win32::DWORD;
        nid.hWnd = hwnd;
        nid.uID = 1;
        win32::Shell_NotifyIconW(win32::NIM_DELETE, &nid);
    }
}

fn show_tray_menu(hwnd: win32::HWND) {
    let (is_en, density, twink, edit_mode, hud_vis, cb_mode) = GLOBAL_STATE
        .get()
        .and_then(|st_arc| st_arc.lock().ok())
        .map(|st| (st.lang == "en", st.hud_density.clone(), st.twink_mode, st.hud_edit_mode, st.hud_visible, st.colorblind_mode))
        .unwrap_or_else(|| (false, "compact".to_string(), false, false, true, false));

    unsafe {
        let menu = win32::CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let add = |id: usize, text: &str, checked: bool| {
            let w = win32::to_wide(text);
            let flags = win32::MF_STRING | if checked { win32::MF_CHECKED } else { 0 };
            win32::AppendMenuW(menu, flags, id, w.as_ptr());
        };
        add(MENU_OPEN, if is_en { "Open VaalSight Deck (F9)" } else { "Abrir VaalSight Deck (F9)" }, false);
        add(MENU_TOGGLE_HUD, if is_en { "Show In-Game HUD (F7)" } else { "Mostrar HUD no Jogo (F7)" }, hud_vis);
        add(MENU_EDIT_LAYOUT, if is_en { "Edit HUD Position (Drag)" } else { "Editar Posição do HUD (Arrastar)" }, edit_mode);
        win32::AppendMenuW(menu, win32::MF_SEPARATOR, 0, null());
        add(
            MENU_DENSITY,
            if is_en {
                if density == "detailed" { "Density: Detailed" } else { "Density: Compact" }
            } else if density == "detailed" {
                "Densidade: Detalhada"
            } else {
                "Densidade: Compacta"
            },
            density == "detailed",
        );
        add(MENU_TWINK, if is_en { "Twink Mode" } else { "Modo Twink" }, twink);
        add(MENU_COLORBLIND, if is_en { "Colorblind Palette (Okabe-Ito)" } else { "Modo Daltônico (Okabe-Ito)" }, cb_mode);
        add(MENU_LANG, if is_en { "Language: EN -> PT-BR (F10)" } else { "Idioma: PT-BR -> EN (F10)" }, false);
        win32::AppendMenuW(menu, win32::MF_SEPARATOR, 0, null());
        add(MENU_EXIT, if is_en { "Exit VaalSight" } else { "Sair do VaalSight" }, false);

        let mut pt = win32::POINT { x: 0, y: 0 };
        win32::GetCursorPos(&mut pt);
        win32::SetForegroundWindow(hwnd);
        win32::TrackPopupMenu(menu, win32::TPM_RIGHTBUTTON | win32::TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, null());
        win32::DestroyMenu(menu);
    }
}

#[inline(always)]
unsafe fn paint_hud_card_dib(
    screen_dc: win32::HDC,
    msg: &crate::state::HudMessage,
    edit_mode: bool,
    hc: bool,
    color_mode: crate::poe2_theme::ColorMode,
    scale: u32,
    density: &str,
    is_en: bool,
    mon_w: u32,
    mon_h: u32,
) -> Option<(win32::HDC, win32::HBITMAP, win32::HGDIOBJ, *mut c_void, i32, i32)> {
    let sf = (scale as f32 / 100.0).clamp(1.0, 1.35);
    let has_l4 = !msg.line4.trim().is_empty();
    let show_footer = has_l4 || density == "detailed";
    let l3_text = if edit_mode {
        if is_en {
            "EDIT LAYOUT: Drag HUD · Right-click tray icon to lock"
        } else {
            "EDIT LAYOUT: Arraste o HUD · Clique direito na bandeja p/ travar"
        }
    } else {
        msg.line3.as_str()
    };
    let max_chars = [
        msg.title.chars().count(),
        msg.line2.chars().count(),
        l3_text.chars().count(),
        if show_footer { msg.line4.chars().count() } else { 0 },
    ]
    .into_iter()
    .max()
    .unwrap_or(40);
    let base_w: f32 = (240.0f32 + (max_chars as f32) * 4.4).clamp(360.0, 420.0);
    let width: i32 = (base_w * sf) as i32;
    let header_h: f32 = 34.0 * sf;
    let chars_per_line = (((width - 32) as f32) / (6.8 * sf)).max(34.0) as usize;
    let l2_lines = estimate_wrapped_lines(&msg.line2, chars_per_line).max(1);
    let l3_lines = estimate_wrapped_lines(l3_text, chars_per_line);
    let l2_h: f32 = (l2_lines as f32) * (19.0 * sf) + 4.0 * sf;
    let l3_h: f32 = if l3_lines > 0 { (l3_lines as f32) * (18.5 * sf) + 4.0 * sf } else { 0.0 };
    let divider_y: f32 = header_h + 10.0 * sf + l2_h + (if l3_lines > 0 { 6.0 * sf + l3_h } else { 0.0 }) + 4.0 * sf;
    let footer_h: f32 = if show_footer { 24.0 * sf } else { 6.0 * sf };
    let height: i32 = (divider_y + footer_h + 6.0 * sf) as i32;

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
    if hbm.is_null() {
        win32::DeleteDC(mem_dc);
        return None;
    }
    let old_bm = win32::SelectObject(mem_dc, hbm);

    let mut graphics: *mut c_void = null_mut();
    if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
        win32::GdipSetSmoothingMode(graphics, 4);
        win32::GdipSetTextRenderingHint(graphics, 4);
        win32::GdipGraphicsClear(graphics, 0x0000_0000);

        let is_destructive = msg.line3.starts_with('⚠') || msg.line3.starts_with('▲');
        let accent_color: u32 = match msg.severity.as_str() {
            "brick" => crate::poe2_theme::MOD_CORRUPTED,
            "warn" => crate::poe2_theme::rarity_argb_for_mode("Rare", color_mode),
            "upgrade" => crate::poe2_theme::rarity_argb_for_mode("Relic", color_mode),
            "trade" => crate::poe2_theme::rarity_argb_for_mode("Unique", color_mode),
            _ => crate::poe2_theme::CHROME_TITLE,
        };
        let title_text_color: u32 = match msg.severity.as_str() {
            "brick" => 0xFFFF_C8C8,
            "warn" => 0xFFFF_E28A,
            "upgrade" => 0xFFB8_FFE6,
            "trade" => 0xFFFF_F0C8,
            _ => 0xFFFF_F6DC,
        };
        let border_color: u32 = if edit_mode {
            crate::poe2_theme::VAAL_GOLD
        } else if msg.pinned {
            crate::poe2_theme::RARITY_MAGIC
        } else if is_destructive {
            crate::poe2_theme::MOD_CORRUPTED
        } else if hc {
            crate::poe2_theme::VAAL_GOLD
        } else {
            crate::poe2_theme::VAAL_BRONZE
        };
        let text_main: u32 = 0xFFFF_FAF0;
        let text_l3: u32 = if is_destructive {
            0xFFFF_9C9C
        } else if l3_text.starts_with('⚒') {
            crate::poe2_theme::APCA_TITLE_GOLD
        } else if l3_text.starts_with('✓') {
            crate::poe2_theme::APCA_UPGRADE_MINT
        } else if hc {
            crate::poe2_theme::APCA_TITLE_GOLD
        } else {
            crate::poe2_theme::APCA_AFFIX_BLUE
        };
        let text_l4: u32 = crate::poe2_theme::APCA_MUTED_SAND;

        crate::poe2_theme::draw_outer_frame_shadow_2px(graphics, 1.0, 1.0, (width - 4) as f32, (height - 4) as f32);
        crate::poe2_theme::draw_poe2_tooltip_chrome(
            graphics,
            1.0,
            1.0,
            (width - 3) as f32,
            (height - 3) as f32,
            header_h,
            accent_color,
            true,
            is_destructive,
        );
        crate::poe2_theme::draw_matte_text_scrim(
            graphics,
            8.0,
            header_h + 2.0,
            (width - 16) as f32,
            (height as f32 - header_h - 10.0).max(20.0),
            242,
        );
        let mut rail_brush: *mut std::ffi::c_void = std::ptr::null_mut();
        if win32::GdipCreateSolidFill(crate::poe2_theme::VAAL_IDENTITY_RAIL, &mut rail_brush) == 0 && !rail_brush.is_null() {
            let _ = win32::GdipFillRectangle(graphics, rail_brush, 2.0, 2.0, 2.0, (height - 5).max(8) as f32);
            let _ = win32::GdipDeleteBrush(rail_brush);
        }
        if show_footer {
            crate::poe2_theme::draw_poe2_bronze_divider(
                graphics,
                12.0,
                divider_y,
                (width - 24) as f32,
                border_color,
            );
        }

        let fam = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_NUMBERS);
        if !fam.is_null() {
            let mut f_title: *mut c_void = null_mut();
            let mut f_body: *mut c_void = null_mut();
            let mut f_sub: *mut c_void = null_mut();
            let mut f_foot: *mut c_void = null_mut();
            let px_title = crate::platform::clamp_font_px_for_display(13.2, mon_w, mon_h, sf);
            let px_body = crate::platform::clamp_font_px_for_display(13.2, mon_w, mon_h, sf);
            let px_sub = crate::platform::clamp_font_px_for_display(12.4, mon_w, mon_h, sf);
            let px_foot = crate::platform::clamp_font_px_for_display(11.4, mon_w, mon_h, sf);
            win32::GdipCreateFont(fam, px_title, 1, 2, &mut f_title);
            win32::GdipCreateFont(fam, px_body, 0, 2, &mut f_body);
            win32::GdipCreateFont(fam, px_sub, if is_destructive { 1 } else { 0 }, 2, &mut f_sub);
            win32::GdipCreateFont(fam, px_foot, 0, 2, &mut f_foot);

            let mut sfmt_single: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sfmt_single) == 0 && !sfmt_single.is_null() {
                win32::GdipSetStringFormatTrimming(sfmt_single, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                win32::GdipSetStringFormatLineAlign(sfmt_single, win32::STRING_ALIGNMENT_CENTER);
            }
            let mut sfmt_wrap: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(0, 0, &mut sfmt_wrap) == 0 && !sfmt_wrap.is_null() {
                win32::GdipSetStringFormatTrimming(sfmt_wrap, win32::STRING_TRIMMING_ELLIPSIS_WORD);
                win32::GdipSetStringFormatLineAlign(sfmt_wrap, win32::STRING_ALIGNMENT_NEAR);
            }

            let title_str = if msg.pinned {
                format!("[PIN] {}", msg.title)
            } else {
                msg.title.clone()
            };
            crate::poe2_theme::draw_poe2_text_shadowed(
                graphics,
                f_title,
                title_text_color,
                &title_str,
                28.0,
                2.0 * sf,
                (width - 56) as f32,
                header_h,
                sfmt_single,
            );
            let l2_y = header_h + 10.0 * sf;
            let has_pos_delta = msg.line2.contains(" +") || msg.line2.starts_with("Score +");
            let has_neg_delta = msg.line2.contains(" -") || msg.line2.starts_with("Score -");
            let l2_color = if msg.line2.starts_with("⚠") {
                crate::poe2_theme::APCA_BRICK_CORAL
            } else if has_pos_delta && !has_neg_delta {
                crate::poe2_theme::APCA_UPGRADE_MINT
            } else if has_neg_delta && !has_pos_delta {
                crate::poe2_theme::APCA_BRICK_CORAL
            } else {
                text_main
            };
            crate::poe2_theme::draw_poe2_text_shadowed(
                graphics,
                f_body,
                l2_color,
                &msg.line2,
                14.0,
                l2_y,
                (width - 28) as f32,
                l2_h,
                sfmt_wrap,
            );
            if l3_lines > 0 {
                crate::poe2_theme::draw_poe2_text_shadowed(
                    graphics,
                    f_sub,
                    text_l3,
                    l3_text,
                    14.0,
                    l2_y + l2_h + 6.0 * sf,
                    (width - 28) as f32,
                    l3_h,
                    sfmt_wrap,
                );
            }
            if has_l4 {
                crate::poe2_theme::draw_poe2_text_shadowed(
                    graphics,
                    f_foot,
                    text_l4,
                    &msg.line4,
                    14.0,
                    divider_y + 4.0 * sf,
                    (width - 28) as f32,
                    20.0 * sf,
                    sfmt_single,
                );
            }

            if !sfmt_single.is_null() {
                win32::GdipDeleteStringFormat(sfmt_single);
            }
            if !sfmt_wrap.is_null() {
                win32::GdipDeleteStringFormat(sfmt_wrap);
            }
            win32::GdipDeleteFont(f_title);
            win32::GdipDeleteFont(f_body);
            win32::GdipDeleteFont(f_sub);
            win32::GdipDeleteFont(f_foot);
            win32::GdipDeleteFontFamily(fam);
        }
        win32::GdipDeleteGraphics(graphics);
    }

    Some((mem_dc, hbm, old_bm, bits, width, height))
}

fn render_hud_card(alpha: u8) {
    let Some(st_arc) = GLOBAL_STATE.get() else {
        return;
    };
    let (visible, edit_mode, base_x, base_y, cursor_anchor, hc, color_mode, scale, banner, density, is_en) = {
        let Ok(st) = st_arc.lock() else {
            return;
        };
        (
            st.hud_visible,
            st.hud_edit_mode,
            st.hud_x,
            st.hud_y,
            st.hud_cursor_anchor,
            st.high_contrast,
            st.color_mode(),
            st.font_scale,
            st.hud_banner.clone(),
            st.hud_density.clone(),
            st.lang == "en",
        )
    };

    let hud_hwnd = HUD_HWND.load(Ordering::Acquire);
    unsafe {
        if hud_hwnd.is_null() {
            return;
        }
        if !visible || alpha == 0 {
            win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
            return;
        }
        let Some(msg) = banner else {
            win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
            return;
        };

        let mon = win32::get_poe2_monitor_rect();
        let mon_w = (mon.right - mon.left).max(1280) as u32;
        let mon_h = (mon.bottom - mon.top).max(720) as u32;
        let screen_dc = win32::GetDC(null_mut());
        let Some((mem_dc, hbm, old_bm, _bits, width, height)) =
            paint_hud_card_dib(screen_dc, &msg, edit_mode, hc, color_mode, scale, &density, is_en, mon_w, mon_h)
        else {
            win32::ReleaseDC(null_mut(), screen_dc);
            return;
        };

        let (x, y) = if let Some((cx, cy)) = cursor_anchor {
            compute_non_colliding_overlay_pos(
                cx,
                cy,
                width,
                height,
                mon.left,
                mon.top,
                (mon.right - mon.left).max(800),
                (mon.bottom - mon.top).max(600),
            )
        } else {
            let px = (mon.left + base_x).clamp(mon.left + 4, (mon.right - width - 4).max(mon.left + 4));
            let py = (mon.top + base_y).clamp(mon.top + 4, (mon.bottom - height - 4).max(mon.top + 4));
            (px, py)
        };

        let dst = win32::POINT { x, y };
        let size = win32::SIZE { cx: width, cy: height };
        let src = win32::POINT { x: 0, y: 0 };
        let blend = win32::BLENDFUNCTION {
            BlendOp: win32::AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: win32::AC_SRC_ALPHA,
        };
        win32::ShowWindow(hud_hwnd, win32::SW_SHOWNOACTIVATE);
        win32::UpdateLayeredWindow(
            hud_hwnd,
            screen_dc,
            &dst,
            &size,
            mem_dc,
            &src,
            0,
            &blend,
            win32::ULW_ALPHA,
        );

        win32::SelectObject(mem_dc, old_bm);
        win32::DeleteObject(hbm);
        win32::DeleteDC(mem_dc);
        win32::ReleaseDC(null_mut(), screen_dc);
    }
}

#[inline(always)]
unsafe fn paint_zone_guide_bar_dib(
    screen_dc: win32::HDC,
    zb: &crate::state::ZoneGuideBanner,
    scale: u32,
    _is_en: bool,
    char_level: u32,
    area_level: u32,
    mon_w: i32,
) -> Option<(win32::HDC, win32::HBITMAP, win32::HGDIOBJ, *mut c_void, i32, i32)> {
    let sf = (scale as f32 / 100.0).clamp(1.0, 1.30);
    let width: i32 = ((580.0 * sf) as i32).min(mon_w - 80);
    let body_line = if zb.bonus_tip.trim().is_empty() {
        zb.objective.clone()
    } else {
        format!("{}  ·  {}", zb.objective, zb.bonus_tip)
    };
    let cpl = (((width - 28) as f32) / (6.6 * sf)).max(48.0) as usize;
    let body_lines = estimate_wrapped_lines(&body_line, cpl).clamp(1, 2);
    let header_h: f32 = 24.0 * sf;
    let body_h: f32 = (body_lines as f32) * (17.5 * sf) + 6.0 * sf;
    let height: i32 = (header_h + body_h + 10.0 * sf) as i32;

    let mem_dc = win32::CreateCompatibleDC(screen_dc);
    let mut bmi: win32::BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<win32::BITMAPINFOHEADER>() as win32::DWORD;
    bmi.bmiHeader.biWidth = width;
    bmi.bmiHeader.biHeight = -height;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = win32::BI_RGB;

    let mut bits: *mut c_void = null_mut();
    let hbm = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if hbm.is_null() {
        win32::DeleteDC(mem_dc);
        return None;
    }
    let old_bm = win32::SelectObject(mem_dc, hbm);

    let mut graphics: *mut c_void = null_mut();
    if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
        win32::GdipSetSmoothingMode(graphics, 4);
        win32::GdipSetTextRenderingHint(graphics, 4);
        win32::GdipGraphicsClear(graphics, 0x0000_0000);

        crate::poe2_theme::draw_outer_frame_shadow_2px(graphics, 1.0, 1.0, (width - 4) as f32, (height - 4) as f32);
        crate::poe2_theme::draw_poe2_tooltip_chrome(
            graphics,
            1.0,
            1.0,
            (width - 3) as f32,
            (height - 3) as f32,
            header_h,
            crate::poe2_theme::CHROME_TITLE,
            true,
            false,
        );
        crate::poe2_theme::draw_matte_text_scrim(
            graphics,
            6.0,
            header_h + 1.0,
            (width - 12) as f32,
            (height as f32 - header_h - 7.0).max(16.0),
            235,
        );
        let mut rail_brush: *mut c_void = null_mut();
        if win32::GdipCreateSolidFill(crate::poe2_theme::VAAL_IDENTITY_RAIL, &mut rail_brush) == 0 && !rail_brush.is_null() {
            let _ = win32::GdipFillRectangle(graphics, rail_brush, 2.0, 2.0, 2.0, (height - 5).max(8) as f32);
            let _ = win32::GdipDeleteBrush(rail_brush);
        }

        let fam = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_NUMBERS);
        if !fam.is_null() {
            let mut f_title: *mut c_void = null_mut();
            let mut f_body: *mut c_void = null_mut();
            let mut f_meta: *mut c_void = null_mut();
            win32::GdipCreateFont(fam, 12.2 * sf, 1, 2, &mut f_title);
            win32::GdipCreateFont(fam, 11.8 * sf, 0, 2, &mut f_body);
            win32::GdipCreateFont(fam, 10.8 * sf, 0, 2, &mut f_meta);

            let mut sfmt_single: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sfmt_single) == 0 && !sfmt_single.is_null() {
                win32::GdipSetStringFormatTrimming(sfmt_single, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                win32::GdipSetStringFormatLineAlign(sfmt_single, win32::STRING_ALIGNMENT_CENTER);
            }
            let mut sfmt_right: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sfmt_right) == 0 && !sfmt_right.is_null() {
                win32::GdipSetStringFormatAlign(sfmt_right, win32::STRING_ALIGNMENT_FAR);
                win32::GdipSetStringFormatLineAlign(sfmt_right, win32::STRING_ALIGNMENT_CENTER);
            }
            let mut sfmt_wrap: *mut c_void = null_mut();
            if win32::GdipCreateStringFormat(0, 0, &mut sfmt_wrap) == 0 && !sfmt_wrap.is_null() {
                win32::GdipSetStringFormatTrimming(sfmt_wrap, win32::STRING_TRIMMING_ELLIPSIS_WORD);
                win32::GdipSetStringFormatLineAlign(sfmt_wrap, win32::STRING_ALIGNMENT_NEAR);
            }

            let lvl_tag = if area_level > 0 && area_level != 72 {
                format!("Lv.{} · A{} · ", char_level, area_level)
            } else {
                format!("Lv.{} · ", char_level)
            };
            let meta_tag = format!("{}Ele {}% · F7", lvl_tag, zb.penalty);
            let body_col = if zb.bonus_tip.starts_with('✓') {
                crate::poe2_theme::APCA_UPGRADE_MINT
            } else if zb.bonus_tip.contains('★') || zb.bonus_tip.contains("Passiv") || zb.bonus_tip.contains("Spirit") || zb.bonus_tip.contains("Res") {
                0xFFFF_E28A
            } else {
                crate::poe2_theme::APCA_BODY_IVORY
            };
            crate::poe2_theme::draw_poe2_text_shadowed(
                graphics,
                f_title,
                0xFFFF_F2CC,
                &zb.title,
                14.0,
                2.0,
                (width - 210) as f32,
                header_h - 2.0,
                sfmt_single,
            );
            crate::poe2_theme::draw_poe2_text_shadowed(
                graphics,
                f_meta,
                crate::poe2_theme::APCA_MUTED_SAND,
                &meta_tag,
                (width - 202) as f32,
                2.0,
                188.0,
                header_h - 2.0,
                sfmt_right,
            );
            crate::poe2_theme::draw_poe2_text_shadowed(
                graphics,
                f_body,
                body_col,
                &body_line,
                14.0,
                header_h + 4.0 * sf,
                (width - 28) as f32,
                body_h,
                sfmt_wrap,
            );

            if !sfmt_single.is_null() { win32::GdipDeleteStringFormat(sfmt_single); }
            if !sfmt_right.is_null() { win32::GdipDeleteStringFormat(sfmt_right); }
            if !sfmt_wrap.is_null() { win32::GdipDeleteStringFormat(sfmt_wrap); }
            win32::GdipDeleteFont(f_title);
            win32::GdipDeleteFont(f_body);
            win32::GdipDeleteFont(f_meta);
            win32::GdipDeleteFontFamily(fam);
        }
        win32::GdipDeleteGraphics(graphics);
    }

    Some((mem_dc, hbm, old_bm, bits, width, height))
}

fn render_zone_guide_bar() {
    let Some(st_arc) = GLOBAL_STATE.get() else { return };
    let (zone_bar, visible, scale, is_en, char_level, area_level) = {
        let Ok(st) = st_arc.lock() else { return };
        (
            st.zone_guide_bar.clone(),
            st.zone_bar_visible,
            st.font_scale,
            st.lang == "en",
            st.char_level,
            st.area_level,
        )
    };
    let zone_hwnd = ZONE_HWND.load(Ordering::Acquire);
    unsafe {
        if zone_hwnd.is_null() {
            return;
        }
        let alt_down = (win32::GetAsyncKeyState(win32::VK_MENU) as u16 & 0x8000) != 0;
        let poe2_fg = win32::is_poe2_foreground();
        if !visible || !poe2_fg || alt_down {
            ZONE_BAR_SHOWN.store(false, Ordering::Release);
            win32::ShowWindow(zone_hwnd, win32::SW_HIDE);
            return;
        }
        let Some(zb) = zone_bar else {
            ZONE_BAR_SHOWN.store(false, Ordering::Release);
            win32::ShowWindow(zone_hwnd, win32::SW_HIDE);
            return;
        };

        let mon = win32::get_poe2_monitor_rect();
        let mon_w = (mon.right - mon.left).max(1280);
        let mon_h = (mon.bottom - mon.top).max(720);
        let screen_dc = win32::GetDC(null_mut());
        let Some((mem_dc, hbm, old_bm, _bits, width, height)) =
            paint_zone_guide_bar_dib(screen_dc, &zb, scale, is_en, char_level, area_level, mon_w)
        else {
            win32::ReleaseDC(null_mut(), screen_dc);
            return;
        };

        let x = mon.left + (mon_w - width) / 2;
        let bottom_margin = ((mon_h as f32) * 0.115).clamp(96.0, 148.0) as i32;
        let y = (mon.bottom - height - bottom_margin).max(mon.top + 12);

        let dst = win32::POINT { x, y };
        let size = win32::SIZE { cx: width, cy: height };
        let src = win32::POINT { x: 0, y: 0 };
        let blend = win32::BLENDFUNCTION {
            BlendOp: win32::AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 238,
            AlphaFormat: win32::AC_SRC_ALPHA,
        };
        ZONE_BAR_SHOWN.store(true, Ordering::Release);
        win32::ShowWindow(zone_hwnd, win32::SW_SHOWNOACTIVATE);
        win32::UpdateLayeredWindow(
            zone_hwnd,
            screen_dc,
            &dst,
            &size,
            mem_dc,
            &src,
            0,
            &blend,
            win32::ULW_ALPHA,
        );

        win32::SelectObject(mem_dc, old_bm);
        win32::DeleteObject(hbm);
        win32::DeleteDC(mem_dc);
        win32::ReleaseDC(null_mut(), screen_dc);
    }
}

fn flash_hud() {
    FADE_ALPHA.store(255, Ordering::Release);
    ALT_PEEK_HIDDEN.store(false, Ordering::Release);
    render_hud_card(255);
    let owner = OWNER_HWND.load(Ordering::Acquire);
    unsafe {
        if !owner.is_null() {
            win32::KillTimer(owner, TIMER_HOLD);
            win32::KillTimer(owner, TIMER_FADE);
            let (edit_mode, pinned) = GLOBAL_STATE
                .get()
                .and_then(|s| s.lock().ok())
                .map(|st| (st.hud_edit_mode, st.hud_banner.as_ref().map(|b| b.pinned).unwrap_or(false)))
                .unwrap_or((false, false));
            if !edit_mode && !pinned {
                win32::SetTimer(owner, TIMER_HOLD, 5200, null());
            }
        }
    }
}

static LAST_PRICE_CHECK_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const MIN_PRICE_CHECK_INTERVAL_MS: u64 = 400;

fn trigger_async_cursor_price_check(st_arc: Arc<Mutex<AppState>>, pinned: bool) {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let prev_ms = LAST_PRICE_CHECK_MS.load(Ordering::Relaxed);
    if now_ms.saturating_sub(prev_ms) < MIN_PRICE_CHECK_INTERVAL_MS {
        return;
    }
    LAST_PRICE_CHECK_MS.store(now_ms, Ordering::Relaxed);

    let mut pt = win32::POINT { x: 24, y: 24 };
    unsafe {
        win32::GetCursorPos(&mut pt);
    }
    let anchor = Some((pt.x, pt.y));

    // Send read-only Ctrl+C when PoE 2 is foreground so hovering an item + F2 / Ctrl+D
    // only checks THAT hovered item — and NEVER price-checks a stale item when hovering empty ground!
    let poe2_fg = win32::is_poe2_foreground();
    let fresh_clip = win32::send_poe2_copy_and_wait(160);
    if poe2_fg && fresh_clip.is_none() {
        if let Ok(mut st) = st_arc.lock() {
            let is_en = st.lang == "en";
            st.set_hud_toast(
                if is_en { "VaalSight · Trade2 Price Check" } else { "VaalSight · Consulta Trade2" },
                if is_en { "No item under cursor." } else { "Nenhum item sob o mouse." },
                if is_en {
                    "Hover an item in your inventory or stash and press F2."
                } else {
                    "Passe o mouse sobre um item no inventário ou baú e aperte F2."
                },
                "info",
            );
            st.hud_cursor_anchor = None;
            drop(st);
            flash_hud();
        }
        return;
    }
    let clip_to_parse = fresh_clip.or_else(win32::read_clipboard_text);

    let (item_opt, league, lang, sess) = {
        let Ok(mut st) = st_arc.lock() else {
            return;
        };
        let mut parsed_fresh = false;
        if let Some(clip) = clip_to_parse {
            if clip.contains("Item Class:") || clip.contains("Rarity:") || clip.contains("Classe do Item:") || clip.contains("Raridade:") {
                let prof = st.build_profile.clone();
                if let Some(dec) = evaluate_item(&clip, &st.equipped, st.pinned_item.as_ref(), &st.league, &st.lang, Some(&prof)) {
                    let prev_name = st.last_decision.as_ref().map(|d| d.item.name.clone());
                    if prev_name.as_deref() != Some(dec.item.name.as_str()) {
                        st.last_price_check = None;
                    }
                    st.last_decision = Some(dec);
                    parsed_fresh = true;
                }
            }
        }
        let item_opt = if parsed_fresh {
            st.last_decision.as_ref().map(|d| d.item.clone())
        } else {
            st.last_decision.as_ref().map(|d| d.item.clone())
        };
        let name = item_opt.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| "Item".into());
        if item_opt.is_some() {
            let is_en = st.lang == "en";
            st.set_hud_card(
                format!("◆ Trade2 Live · {}", name),
                if is_en { "Querying Trade2 API (Anti-Price-Fixer)..." } else { "Consultando Trade2 API (Anti-Price-Fixer)..." },
                if is_en { "Corrupted/Fractured guardrails active." } else { "Guardrails Corrupted/Fractured ativos." },
                if is_en {
                    if pinned { "PINNED · F7 Hide" } else { "F2 / Ctrl+D Price · Shift+F2 Pin" }
                } else if pinned {
                    "FIXADO · F7 fecha"
                } else {
                    "F2 / Ctrl+D Preço · Shift+F2 Fixar"
                },
                "trade",
                pinned,
                anchor,
            );
            notify_hud_refresh(&st);
        }
        (item_opt, st.league.clone(), st.lang.clone(), st.poesessid.clone())
    };

    let Some(item) = item_opt else {
        if let Ok(mut st) = st_arc.lock() {
            let is_en = st.lang == "en";
            st.set_hud_toast(
                if is_en { "VaalSight · Trade2 Price Check" } else { "VaalSight · Consulta Trade2" },
                if is_en { "No item copied yet." } else { "Nenhum item copiado ainda." },
                if is_en {
                    "Hover an item in PoE 2 and press Ctrl+C first, then Ctrl+D."
                } else {
                    "Passe o mouse em um item no PoE 2, aperte Ctrl+C e depois Ctrl+D."
                },
                "info",
            );
            st.hud_cursor_anchor = anchor;
            drop(st);
            flash_hud();
        }
        return;
    };

    thread::spawn(move || {
        let mut gov = economy::RateLimitGovernor::new();
        let econ = {
            let mut copy = economy::LiveEconomyCache::new();
            if let Ok(st) = st_arc.lock() {
                copy.div_in_ex = st.economy.div_in_ex;
            }
            copy
        };
        let res = economy::run_live_trade2_price_check(
            &item,
            &league,
            "similar",
            10.0,
            if sess.is_empty() { None } else { Some(sess.as_str()) },
            &mut gov,
            &econ,
        );
        let Ok(mut st) = st_arc.lock() else {
            return;
        };
        let is_en = lang == "en";
        let (l2, l3, sev) = if res.ok && !res.listings.is_empty() {
            let fixer_note = if res.filtered_fixers > 0 {
                if is_en {
                    format!(" · {} fixer(s) filtered", res.filtered_fixers)
                } else {
                    format!(" · {} fixer(s) filtrados", res.filtered_fixers)
                }
            } else {
                String::new()
            };
            let ange_alert = res.listings.first().and_then(|first| {
                let v = economy::evaluate_merchant_listing(first.price, &first.currency, res.median_ex, st.economy.div_in_ex, item.item_level);
                if v.severity == economy::MerchantScamSeverity::ScamAlert {
                    v.warning
                } else {
                    None
                }
            });
            if let Some(scam_msg) = ange_alert {
                (
                    format!(
                        "Mediana: {:.1} Ex ({:.2} Div) · Faixa {:.0}–{:.0} Ex [{}]",
                        res.median_ex, res.median_div, res.range_low_ex, res.range_high_ex, res.confidence
                    ),
                    format!("⚠ ANGE SCAM: {}", scam_msg),
                    "brick",
                )
            } else {
                let driver_tag = crate::item_engine::top_price_driver_summary(&item, 2)
                    .map(|d| if is_en { format!(" · Drivers: {}", d) } else { format!(" · Destaques: {}", d) })
                    .unwrap_or_default();
                if is_en {
                    (
                        format!(
                            "Median: {:.1} Ex ({:.2} Div) · Range {:.0}–{:.0} Ex [{}]",
                            res.median_ex, res.median_div, res.range_low_ex, res.range_high_ex, res.confidence
                        ),
                        format!("{} listings{}{}", res.total_found, fixer_note, driver_tag),
                        "upgrade",
                    )
                } else {
                    (
                        format!(
                            "Mediana: {:.1} Ex ({:.2} Div) · Faixa {:.0}–{:.0} Ex [{}]",
                            res.median_ex, res.median_div, res.range_low_ex, res.range_high_ex, res.confidence
                        ),
                        format!("{} anúncios{}{}", res.total_found, fixer_note, driver_tag),
                        "upgrade",
                    )
                }
            }
        } else {
            (
                res.error.clone().unwrap_or_else(|| if is_en { "No listings found.".into() } else { "Sem anúncios encontrados.".into() }),
                format!("Guardrails: {}", res.guardrails_applied.join(" · ")),
                "warn",
            )
        };
        let l1 = if is_en {
            format!("◆ Trade2 Price · {}", item.name)
        } else {
            format!("◆ Preço Trade2 · {}", item.name)
        };
        let liq = crate::economy::evaluate_market_liquidity_guard(&res.listings);
        let l3_final = if res.ok && (liq.cornered_market || liq.low_liquidity) {
            format!("{} · {}", l3, liq.summary_badge)
        } else {
            l3
        };
        let l4 = if res.ok && !res.listings.is_empty() && res.median_ex > 0.0 {
            let qs = (res.median_ex * 0.90).max(1.0);
            if is_en {
                format!("Quick-sell ~{:.0} Ex · 1 Div={:.0} Ex · F9 Deck", qs, st.economy.div_in_ex)
            } else {
                format!("Venda rápida ~{:.0} Ex · 1 Div={:.0} Ex · F9 Deck", qs, st.economy.div_in_ex)
            }
        } else if is_en {
            if pinned { "PINNED · F7 Hide · F9 Open Full Deck".into() } else { "F2 / Ctrl+D · Shift+F2 Pin · F9 Deck".into() }
        } else if pinned {
            "FIXADO · F7 Fechar · F9 Abrir Deck Completo".into()
        } else {
            "F2 / Ctrl+D · Shift+F2 Fixar · F9 Deck".into()
        };
        if res.ok {
            st.push_price_check_history(crate::state::PriceCheckHistoryEntry {
                item_name: item.name.clone(),
                median_ex: res.median_ex,
                currency: if res.median_div >= 1.0 { "divine".into() } else { "exalted".into() },
                listings: res.total_found,
                verdict: if liq.cornered_market { "CORNERED".into() } else { res.confidence.clone() },
            });
        }
        st.last_price_check = Some(res);
        st.set_hud_card(
            l1,
            l2,
            l3_final,
            l4,
            sev,
            pinned,
            anchor,
        );
        notify_hud_refresh(&st);
        drop(st);
        deck_ui::invalidate_deck();
    });
}

fn toggle_edit_layout() {
    let Some(st_arc) = GLOBAL_STATE.get() else {
        return;
    };
    let edit_now = {
        let Ok(mut st) = st_arc.lock() else {
            return;
        };
        st.hud_edit_mode = !st.hud_edit_mode;
        st.hud_visible = true;
        st.hud_cursor_anchor = None;
        if st.hud_banner.is_none() {
            let is_en = st.lang == "en";
            st.set_hud_toast(
                if is_en { "★ VaalSight HUD · Edit Layout" } else { "★ VaalSight HUD · Modo Edição" },
                if is_en { "Drag this overlay card to your preferred monitor corner." } else { "Mova este card para o canto preferido do seu monitor." },
                if is_en { "Position is saved automatically on release." } else { "Posição salva automaticamente ao soltar o mouse." },
                "info",
            );
        }
        st.hud_edit_mode
    };

    let hud_hwnd = HUD_HWND.load(Ordering::Acquire);
    unsafe {
        if !hud_hwnd.is_null() {
            let ex = win32::GetWindowLongPtrW(hud_hwnd, win32::GWL_EXSTYLE);
            let new_ex = if edit_now {
                ex & !(win32::WS_EX_TRANSPARENT as isize)
            } else {
                ex | (win32::WS_EX_TRANSPARENT as isize)
            };
            win32::SetWindowLongPtrW(hud_hwnd, win32::GWL_EXSTYLE, new_ex);
            win32::SetWindowPos(
                hud_hwnd,
                win32::HWND_TOPMOST,
                0,
                0,
                0,
                0,
                win32::SWP_NOMOVE | win32::SWP_NOSIZE | win32::SWP_NOACTIVATE | win32::SWP_FRAMECHANGED,
            );
        }
    }
    flash_hud();
}

unsafe extern "system" fn hud_wnd_proc(
    hwnd: win32::HWND,
    msg: win32::UINT,
    wparam: win32::WPARAM,
    lparam: win32::LPARAM,
) -> win32::LRESULT {
    match msg {
        win32::WM_MOUSEACTIVATE => win32::MA_NOACTIVATE,
        win32::WM_NCHITTEST => {
            let edit = GLOBAL_STATE
                .get()
                .and_then(|s| s.lock().ok())
                .map(|st| st.hud_edit_mode)
                .unwrap_or(false);
            if edit {
                return win32::HTCAPTION;
            }
            win32::DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        win32::WM_EXITSIZEMOVE => {
            let mut rc = win32::RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if win32::GetWindowRect(hwnd, &mut rc) != 0 {
                let mon = win32::get_poe2_monitor_rect();
                if let Some(st_arc) = GLOBAL_STATE.get() {
                    if let Ok(mut st) = st_arc.lock() {
                        st.hud_x = (rc.left - mon.left).max(0);
                        st.hud_y = (rc.top - mon.top).max(0);
                        st.save_config();
                    }
                }
            }
            0
        }
        _ => win32::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn owner_wnd_proc(
    hwnd: win32::HWND,
    msg: win32::UINT,
    wparam: win32::WPARAM,
    lparam: win32::LPARAM,
) -> win32::LRESULT {
    if msg != 0 && msg == TASKBAR_CREATED_MSG.load(Ordering::Acquire) {
        add_tray_icon(hwnd);
        return 0;
    }

    match msg {
        win32::WM_APP_SHOW_LAUNCHER => {
            deck_ui::show_or_focus_deck(None);
            0
        }
        win32::WM_APP_HUD_REFRESH => {
            flash_hud();
            0
        }
        win32::WM_APP_ZONE_BAR_REFRESH => {
            render_zone_guide_bar();
            0
        }
        win32::WM_APP_EDIT_LAYOUT => {
            toggle_edit_layout();
            0
        }
        win32::WM_APP_TOGGLE_HUD => {
            let active_tooltip = FADE_ALPHA.load(Ordering::Acquire) > 0;
            if active_tooltip {
                FADE_ALPHA.store(0, Ordering::Release);
                ALT_PEEK_HIDDEN.store(false, Ordering::Release);
                win32::KillTimer(hwnd, TIMER_HOLD);
                win32::KillTimer(hwnd, TIMER_FADE);
                let hud_hwnd = HUD_HWND.load(Ordering::Acquire);
                if !hud_hwnd.is_null() {
                    win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
                }
                if let Some(st_arc) = GLOBAL_STATE.get() {
                    if let Ok(mut st) = st_arc.lock() {
                        if let Some(ref mut b) = st.hud_banner {
                            b.pinned = false;
                        }
                    }
                }
            } else {
                if let Some(st_arc) = GLOBAL_STATE.get() {
                    if let Ok(mut st) = st_arc.lock() {
                        st.zone_bar_visible = !st.zone_bar_visible;
                    }
                }
                render_zone_guide_bar();
            }
            0
        }
        win32::WM_APP_TRAY => {
            let ev = (lparam & 0xFFFF) as win32::UINT;
            if ev == win32::WM_LBUTTONDBLCLK {
                deck_ui::show_or_focus_deck(None);
            } else if ev == win32::WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }
        win32::WM_COMMAND => {
            let cmd = wparam & 0xFFFF;
            match cmd {
                MENU_OPEN => {
                    deck_ui::show_or_focus_deck(None);
                }
                MENU_TOGGLE_HUD => {
                    win32::PostMessageW(hwnd, win32::WM_APP_TOGGLE_HUD, 0, 0);
                }
                MENU_EDIT_LAYOUT => toggle_edit_layout(),
                MENU_DENSITY => {
                    if let Some(st_arc) = GLOBAL_STATE.get() {
                        if let Ok(mut st) = st_arc.lock() {
                            st.hud_density = if st.hud_density == "compact" {
                                "detailed".to_string()
                            } else {
                                "compact".to_string()
                            };
                            st.save_config();
                        }
                    }
                    flash_hud();
                }
                MENU_TWINK => {
                    if let Some(st_arc) = GLOBAL_STATE.get() {
                        if let Ok(mut st) = st_arc.lock() {
                            st.twink_mode = !st.twink_mode;
                            st.save_config();
                        }
                    }
                }
                MENU_COLORBLIND => {
                    if let Some(st_arc) = GLOBAL_STATE.get() {
                        if let Ok(mut st) = st_arc.lock() {
                            st.colorblind_mode = !st.colorblind_mode;
                            let cb = st.colorblind_mode;
                            let is_en = st.lang == "en";
                            st.set_hud_toast(
                                if is_en { "VaalSight · Accessibility" } else { "VaalSight · Acessibilidade" },
                                if cb {
                                    if is_en { "Okabe-Ito Colorblind Mode: ON" } else { "Modo Daltônico Okabe-Ito: ATIVO" }
                                } else if is_en {
                                    "PoE 2 Native Palette: ON"
                                } else {
                                    "Paleta Nativa PoE 2: ATIVA"
                                },
                                if is_en { "Rarity glyph tags [U]/[R]/[M] enabled." } else { "Tags de raridade [U]/[R]/[M] ativadas." },
                                "info",
                            );
                            st.save_config();
                        }
                    }
                    flash_hud();
                    deck_ui::invalidate_deck();
                }
                MENU_LANG => {
                    if let Some(st_arc) = GLOBAL_STATE.get() {
                        if let Ok(mut st) = st_arc.lock() {
                            st.lang = if st.lang == "pt" { "en".to_string() } else { "pt".to_string() };
                            let is_en = st.lang == "en";
                            st.set_hud_toast(
                                if is_en { "VaalSight · Language" } else { "VaalSight · Idioma" },
                                if is_en { "Switched to English (EN)" } else { "Alterado para Português (PT-BR)" },
                                if is_en { "F10 toggles language in real time." } else { "F10 alterna idioma em tempo real." },
                                "info",
                            );
                            st.save_config();
                        }
                    }
                    flash_hud();
                    deck_ui::invalidate_deck();
                }
                MENU_EXIT => {
                    remove_tray_icon(hwnd);
                    win32::PostQuitMessage(0);
                }
                _ => {}
            }
            0
        }
        win32::WM_CLIPBOARDUPDATE => {
            static LAST_CLIP_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let seq = win32::GetClipboardSequenceNumber();
            if seq != 0 && LAST_CLIP_SEQ.swap(seq, Ordering::AcqRel) == seq {
                return 0;
            }
            if let Some(clip) = win32::read_clipboard_text() {
                if clip.len() <= 16_384
                    && (clip.contains("Item Class:")
                        || clip.contains("Rarity:")
                        || clip.contains("Classe do Item:")
                        || clip.contains("Raridade:"))
                {
                    if let Some(st_arc) = GLOBAL_STATE.get() {
                        if let Ok(mut st) = st_arc.lock() {
                            let prof = st.build_profile.clone();
                            if let Some(dec) = evaluate_item(&clip, &st.equipped, st.pinned_item.as_ref(), &st.league, &st.lang, Some(&prof)) {
                                let (l1, l2, l3, l4) = dec.hud_lines_for_stage(&st.lang, st.colorblind_mode, st.current_act, st.expert_mode);
                                let sev = dec.severity.clone();
                                st.history.insert(
                                    0,
                                    crate::json_mini::JVal::obj(vec![
                                        ("item_name", crate::json_mini::JVal::str_v(&dec.item.name)),
                                        ("slot", crate::json_mini::JVal::str_v(&dec.item.slot)),
                                        ("rarity", crate::json_mini::JVal::str_v(&dec.item.rarity)),
                                        ("verdict", crate::json_mini::JVal::str_v(&dec.verdict)),
                                        ("reason", crate::json_mini::JVal::str_v(&dec.reason)),
                                    ]),
                                );
                                st.history.truncate(25);
                                let prev_name = st.last_decision.as_ref().map(|d| d.item.name.clone());
                                if prev_name.as_deref() != Some(dec.item.name.as_str()) {
                                    st.last_price_check = None;
                                }
                                st.last_decision = Some(dec);
                                let mut pt = win32::POINT { x: 24, y: 24 };
                                win32::GetCursorPos(&mut pt);
                                st.set_hud_card(l1, l2, l3, l4, &sev, false, Some((pt.x, pt.y)));
                                drop(st);
                                flash_hud();
                                deck_ui::invalidate_deck();
                            }
                        }
                    }
                }
            }
            0
        }
        win32::WM_HOTKEY => {
            let hk = wparam as i32;
            if let Some(st_arc) = GLOBAL_STATE.get() {
                match hk {
                    HK_PRICE_CHECK | HK_PRICE_CHECK_ALT => {
                        trigger_async_cursor_price_check(Arc::clone(st_arc), false);
                    }
                    HK_PRICE_PIN | HK_PRICE_PIN_ALT => {
                        trigger_async_cursor_price_check(Arc::clone(st_arc), true);
                    }
                    HK_HIDEOUT => {
                        let _ = win32::send_poe2_chat_macro("/hideout");
                    }
                    HK_LOGOUT => {
                        let _ = win32::send_poe2_chat_macro("/exit");
                    }
                    HK_PIN => {
                        if let Ok(mut st) = st_arc.lock() {
                            if let Some(dec) = st.last_decision.clone() {
                                let is_en = st.lang == "en";
                                let name = dec.item.name.clone();
                                st.pinned_item = Some(dec.item);
                                st.set_hud_toast(
                                    "★ Pin-to-Replace (F5)",
                                    if is_en { format!("Pinned for comparison: {}", name) } else { format!("Item fixado p/ comparar: {}", name) },
                                    if is_en { "Press Ctrl+C on the next item of the same slot to see deltas." } else { "Dê Ctrl+C no próximo item do mesmo slot para ver os deltas." },
                                    "info",
                                );
                                drop(st);
                                flash_hud();
                            }
                        }
                    }
                    HK_WEAPON => {
                        if let Ok(mut st) = st_arc.lock() {
                            let is_en = st.lang == "en";
                            st.active_weapon_set = if st.active_weapon_set == 1 { 2 } else { 1 };
                            let ws = st.active_weapon_set;
                            st.set_hud_toast(
                                format!("⚔ Weapon Set {}", if ws == 1 { "I" } else { "II" }),
                                if is_en { "Swapped active weapon set (F6)." } else { "Set de armas ativo alternado (F6)." },
                                if is_en { "Weapon comparisons now reflect the active set." } else { "Comparações de arma agora refletem o set ativo." },
                                "info",
                            );
                            drop(st);
                            flash_hud();
                        }
                    }
                    HK_HUD => {
                        win32::PostMessageW(hwnd, win32::WM_APP_TOGGLE_HUD, 0, 0);
                    }
                    HK_EQUIP => {
                        if let Ok(mut st) = st_arc.lock() {
                            let is_en = st.lang == "en";
                            if let Some(dec) = st.last_decision.clone() {
                                let name = dec.item.name.clone();
                                let slot = st.equip_item(dec.item);
                                st.set_hud_toast(
                                    if is_en { format!("✓ Equipped in [{}] (F8)", slot) } else { format!("✓ Equipado no slot [{}] (F8)", slot) },
                                    name,
                                    if is_en { "Next Ctrl+C items will automatically compare against this slot." } else { "Itens copiados com Ctrl+C serão comparados com este slot." },
                                    "upgrade",
                                );
                            } else {
                                st.set_hud_toast(
                                    if is_en { "VaalSight · Equip Slot (F8)" } else { "VaalSight · Equipar Slot (F8)" },
                                    if is_en { "No item copied yet." } else { "Nenhum item copiado ainda." },
                                    if is_en { "Hover an item in PoE 2 and press Ctrl+C first." } else { "Passe o mouse em um item no PoE 2 e aperte Ctrl+C antes." },
                                    "info",
                                );
                            }
                            drop(st);
                            flash_hud();
                        }
                    }
                    HK_LAUNCHER => {
                        let open_items_tab = st_arc
                            .lock()
                            .ok()
                            .map(|st| st.last_price_check.is_some())
                            .unwrap_or(false);
                        deck_ui::show_or_focus_deck(if open_items_tab { Some(1) } else { None });
                    }
                    HK_LANG => {
                        if let Ok(mut st) = st_arc.lock() {
                            st.lang = if st.lang == "pt" { "en".to_string() } else { "pt".to_string() };
                            let is_en = st.lang == "en";
                            st.set_hud_toast(
                                "VaalSight · F10",
                                if is_en { "Language: English (EN)" } else { "Idioma: Português (PT-BR)" },
                                if is_en { "HUD and Command Deck synchronized." } else { "HUD e Command Deck sincronizados." },
                                "info",
                            );
                            st.save_config();
                            drop(st);
                            flash_hud();
                            deck_ui::invalidate_deck();
                        }
                    }
                    HK_REGEX => {
                        if let Ok(mut st) = st_arc.lock() {
                            let is_en = st.lang == "en";
                            let rx = st.active_regex.clone();
                            win32::write_clipboard_text(&rx);
                            st.set_hud_toast(
                                if is_en { "✓ Regex Copied (F11)" } else { "✓ Regex Copiado (F11)" },
                                rx,
                                if is_en { "Paste (Ctrl+V) in the Stash or Vendor search bar." } else { "Use Ctrl+V na busca do Stash ou Vendor." },
                                "upgrade",
                            );
                            drop(st);
                            flash_hud();
                        }
                    }
                    _ => {}
                }
            }
            0
        }
        win32::WM_TIMER => {
            if wparam == TIMER_FG_WATCH {
                let poe2_fg = win32::is_poe2_foreground();
                let alt_down = (win32::GetAsyncKeyState(win32::VK_MENU) as u16 & 0x8000) != 0;
                let (pinned, edit_mode, cursor_anchor, zone_vis, has_zone) = GLOBAL_STATE
                    .get()
                    .and_then(|s| s.lock().ok())
                    .map(|st| {
                        let p = st.hud_banner.as_ref().map(|b| b.pinned).unwrap_or(false);
                        (p, st.hud_edit_mode, st.hud_cursor_anchor, st.zone_bar_visible, st.zone_guide_bar.is_some())
                    })
                    .unwrap_or((false, false, None, false, false));

                if FADE_ALPHA.load(Ordering::Acquire) > 0 {
                    let hud_hwnd = HUD_HWND.load(Ordering::Acquire);
                    if !hud_hwnd.is_null() {
                        let fg = win32::GetForegroundWindow();
                        let overlay_fg = !fg.is_null() && (fg == hud_hwnd || fg == hwnd);
                        if should_auto_hide_for_foreground(poe2_fg, overlay_fg, pinned, edit_mode) {
                            FADE_ALPHA.store(0, Ordering::Release);
                            ALT_PEEK_HIDDEN.store(false, Ordering::Release);
                            win32::KillTimer(hwnd, TIMER_HOLD);
                            win32::KillTimer(hwnd, TIMER_FADE);
                            win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
                        } else if alt_down && !pinned && !edit_mode {
                            if !ALT_PEEK_HIDDEN.swap(true, Ordering::AcqRel) {
                                win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
                            }
                        } else {
                            if ALT_PEEK_HIDDEN.swap(false, Ordering::AcqRel) {
                                win32::ShowWindow(hud_hwnd, win32::SW_SHOWNOACTIVATE);
                            }
                            if !pinned && !edit_mode {
                                if let Some((ax, ay)) = cursor_anchor {
                                    let mut pt = win32::POINT { x: ax, y: ay };
                                    win32::GetCursorPos(&mut pt);
                                    if (pt.x - ax).abs() > 420 || (pt.y - ay).abs() > 420 {
                                        FADE_ALPHA.store(0, Ordering::Release);
                                        win32::KillTimer(hwnd, TIMER_HOLD);
                                        win32::KillTimer(hwnd, TIMER_FADE);
                                        win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
                                    }
                                }
                            }
                        }
                    }
                }

                // Sync persistent bottom-center Zone Guide Bar with PoE 2 foreground & Alt peek-through
                let zone_hwnd = ZONE_HWND.load(Ordering::Acquire);
                if !zone_hwnd.is_null() {
                    let want_zone = poe2_fg && zone_vis && has_zone && !alt_down;
                    let is_shown = ZONE_BAR_SHOWN.load(Ordering::Acquire);
                    if want_zone && !is_shown {
                        render_zone_guide_bar();
                    } else if !want_zone && is_shown {
                        ZONE_BAR_SHOWN.store(false, Ordering::Release);
                        win32::ShowWindow(zone_hwnd, win32::SW_HIDE);
                    }
                }
            } else if wparam == TIMER_HOLD {
                win32::KillTimer(hwnd, TIMER_HOLD);
                win32::SetTimer(hwnd, TIMER_FADE, 33, null());
            } else if wparam == TIMER_FADE {
                let cur = FADE_ALPHA.load(Ordering::Acquire);
                if cur > 18 {
                    let next = cur - 18;
                    FADE_ALPHA.store(next, Ordering::Release);
                    render_hud_card(next);
                } else {
                    FADE_ALPHA.store(0, Ordering::Release);
                    win32::KillTimer(hwnd, TIMER_FADE);
                    let hud_hwnd = HUD_HWND.load(Ordering::Acquire);
                    if !hud_hwnd.is_null() {
                        win32::ShowWindow(hud_hwnd, win32::SW_HIDE);
                    }
                }
            }
            0
        }
        win32::WM_DPICHANGED => 0,
        win32::WM_DESTROY => {
            win32::KillTimer(hwnd, TIMER_FG_WATCH);
            win32::RemoveClipboardFormatListener(hwnd);
            for id in [
                HK_PIN, HK_WEAPON, HK_HUD, HK_EQUIP, HK_LAUNCHER, HK_LANG, HK_REGEX,
                HK_PRICE_CHECK, HK_PRICE_PIN, HK_PRICE_CHECK_ALT, HK_PRICE_PIN_ALT,
                HK_HIDEOUT, HK_LOGOUT,
            ] {
                win32::UnregisterHotKey(hwnd, id);
            }
            remove_tray_icon(hwnd);
            win32::PostQuitMessage(0);
            0
        }
        _ => win32::DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Simulates a pre-craft Augment / Catalyst / Omen of Whittling delta label for the interactive Popover (Onda S3).
pub fn simulate_precraft_delta_label(craft_action: &str, base_median_div: f64) -> String {
    let low = craft_action.trim().to_ascii_lowercase();
    if low.contains("catalyst") {
        let est = (base_median_div * 1.18 * 10.0).round() / 10.0;
        format!("Sim Catalyst +20%: ~{:.1} DIV (+18%)", est)
    } else if low.contains("whittling") {
        let est = (base_median_div * 1.35 * 10.0).round() / 10.0;
        format!("Sim Whittling (menor ilvl): ~{:.1} DIV (+35%)", est)
    } else {
        let est = (base_median_div * 1.12 * 10.0).round() / 10.0;
        format!("Sim Augment/Rune: ~{:.1} DIV (+12%)", est)
    }
}

pub fn run_native_hud_and_tray_loop(state: Arc<Mutex<AppState>>, show_deck_initially: bool) {
    let _ = GLOBAL_STATE.set(Arc::clone(&state));

    unsafe {
        win32::SetProcessDpiAwarenessContext(win32::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mut gdi_token: usize = 0;
        let gdi_in = win32::GdiplusStartupInput {
            GdiplusVersion: 1,
            DebugEventCallback: null(),
            SuppressBackgroundThread: 0,
            SuppressExternalCodecs: 0,
        };
        win32::GdiplusStartup(&mut gdi_token, &gdi_in, null_mut());

        let hinst = win32::GetModuleHandleW(null());
        let tb_msg = win32::to_wide("TaskbarCreated");
        TASKBAR_CREATED_MSG.store(win32::RegisterWindowMessageW(tb_msg.as_ptr()), Ordering::Release);

        let owner_cls = win32::to_wide("VaalSightHudOwnerClass");
        let wc_owner = win32::WNDCLASSEXW {
            cbSize: std::mem::size_of::<win32::WNDCLASSEXW>() as win32::UINT,
            style: 0,
            lpfnWndProc: Some(owner_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: win32::load_app_icon(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: owner_cls.as_ptr(),
            hIconSm: null_mut(),
        };
        win32::RegisterClassExW(&wc_owner);

        let hud_cls = win32::to_wide("VaalSightHudOverlayClass");
        let wc_hud = win32::WNDCLASSEXW {
            cbSize: std::mem::size_of::<win32::WNDCLASSEXW>() as win32::UINT,
            style: 0,
            lpfnWndProc: Some(hud_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: hud_cls.as_ptr(),
            hIconSm: null_mut(),
        };
        win32::RegisterClassExW(&wc_hud);

        let empty = win32::to_wide("VaalSightOwner");
        let owner_hwnd = win32::CreateWindowExW(
            0,
            owner_cls.as_ptr(),
            empty.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        OWNER_HWND.store(owner_hwnd, Ordering::Release);

        let hud_title = win32::to_wide("VaalSightHUD");
        let hud_hwnd = win32::CreateWindowExW(
            win32::WS_EX_LAYERED
                | win32::WS_EX_TRANSPARENT
                | win32::WS_EX_TOPMOST
                | win32::WS_EX_NOACTIVATE
                | win32::WS_EX_TOOLWINDOW,
            hud_cls.as_ptr(),
            hud_title.as_ptr(),
            win32::WS_POPUP,
            24,
            24,
            540,
            126,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        HUD_HWND.store(hud_hwnd, Ordering::Release);

        let zone_title = win32::to_wide("VaalSightZoneBar");
        let zone_hwnd = win32::CreateWindowExW(
            win32::WS_EX_LAYERED
                | win32::WS_EX_TRANSPARENT
                | win32::WS_EX_TOPMOST
                | win32::WS_EX_NOACTIVATE
                | win32::WS_EX_TOOLWINDOW,
            hud_cls.as_ptr(),
            zone_title.as_ptr(),
            win32::WS_POPUP,
            24,
            24,
            560,
            60,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        ZONE_HWND.store(zone_hwnd, Ordering::Release);

        let cap_safe = if let Ok(mut st) = state.lock() {
            st.hud_owner_hwnd = owner_hwnd as isize;
            st.capture_safe_mode
        } else {
            true
        };
        let _ = win32::apply_capture_safe_affinity(hud_hwnd, cap_safe);
        let _ = win32::apply_capture_safe_affinity(zone_hwnd, cap_safe);

        deck_ui::init_native_deck(Arc::clone(&state), show_deck_initially);
        add_tray_icon(owner_hwnd);
        win32::AddClipboardFormatListener(owner_hwnd);
        win32::SetTimer(owner_hwnd, TIMER_FG_WATCH, 100, null());

        let mut failed_hotkeys: Vec<&str> = Vec::new();
        let simple_hotkeys = [
            (HK_PRICE_CHECK_ALT, win32::VK_F2, "F2"),
            (HK_PIN, win32::VK_F5, "F5"),
            (HK_WEAPON, win32::VK_F6, "F6"),
            (HK_HUD, win32::VK_F7, "F7"),
            (HK_EQUIP, win32::VK_F8, "F8"),
            (HK_LAUNCHER, win32::VK_F9, "F9"),
            (HK_LANG, win32::VK_F10, "F10"),
            (HK_REGEX, win32::VK_F11, "F11"),
            (HK_LOGOUT, win32::VK_F4, "F4"),
        ];
        for (id, vk, label) in simple_hotkeys {
            if win32::RegisterHotKey(owner_hwnd, id, win32::MOD_NOREPEAT, vk) == 0 {
                failed_hotkeys.push(label);
            }
        }
        if win32::RegisterHotKey(owner_hwnd, HK_PRICE_PIN_ALT, win32::MOD_SHIFT | win32::MOD_NOREPEAT, win32::VK_F2) == 0 {
            failed_hotkeys.push("Shift+F2");
        }
        if win32::RegisterHotKey(owner_hwnd, HK_PRICE_CHECK, win32::MOD_CONTROL | win32::MOD_NOREPEAT, win32::VK_D) == 0 {
            failed_hotkeys.push("Ctrl+D");
        }
        if win32::RegisterHotKey(
            owner_hwnd,
            HK_PRICE_PIN,
            win32::MOD_CONTROL | win32::MOD_ALT | win32::MOD_NOREPEAT,
            win32::VK_D,
        ) == 0 {
            failed_hotkeys.push("Ctrl+Alt+D");
        }
        if win32::RegisterHotKey(owner_hwnd, HK_HIDEOUT, win32::MOD_ALT | win32::MOD_NOREPEAT, win32::VK_H) == 0 {
            failed_hotkeys.push("Alt+H");
        }

        if let Ok(mut st) = state.lock() {
            let is_en = st.lang == "en";
            if !failed_hotkeys.is_empty() {
                let list = failed_hotkeys.join(", ");
                st.set_hud_toast(
                    if is_en { "⚠ VaalSight · Hotkey Conflict" } else { "⚠ VaalSight · Conflito de Atalho" },
                    if is_en {
                        format!("Could not register: {}", list)
                    } else {
                        format!("Não foi possível registrar: {}", list)
                    },
                    if is_en {
                        "Another app is holding these keys or PoE 2 needs Admin."
                    } else {
                        "Outro app está usando essas teclas ou feche o conflito."
                    },
                    "warn",
                );
            } else if win32::check_poe2_admin_mismatch() {
                st.set_hud_toast(
                    if is_en { "⚠ VaalSight · Admin Mismatch" } else { "⚠ VaalSight · Permissão Admin" },
                    if is_en {
                        "PoE 2 is running as Administrator."
                    } else {
                        "PoE 2 está rodando como Administrador."
                    },
                    if is_en {
                        "Run VaalSight as Admin so hotkeys & overlay work inside PoE 2."
                    } else {
                        "Abra o VaalSight como Admin para os atalhos funcionarem no PoE 2."
                    },
                    "warn",
                );
            } else {
                st.set_hud_toast(
                    if is_en { "VaalSight · Ready over PoE 2" } else { "VaalSight · Pronto sobre o PoE 2" },
                    if is_en { "Hotkeys registered: F7 HUD · F8 Equip · F9 Deck" } else { "Atalhos ativos: F7 HUD · F8 Equipar · F9 Deck" },
                    if is_en {
                        "Hover an item in PoE 2 and press Ctrl+C to inspect."
                    } else {
                        "Passe o mouse em um item no PoE 2 e aperte Ctrl+C."
                    },
                    "info",
                );
            }
        }
        flash_hud();

        let mut msg: win32::MSG = std::mem::zeroed();
        while win32::GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            win32::TranslateMessage(&msg);
            win32::DispatchMessageW(&msg);
        }

        if gdi_token != 0 {
            win32::GdiplusShutdown(gdi_token);
        }
    }
}

fn write_bgra_bmp(path: &std::path::Path, width: i32, height: i32, bgra: &[u8]) -> Result<(), String> {
    let pixel_bytes = (width * height * 4) as u32;
    let file_size = 54u32 + pixel_bytes;
    let mut out = Vec::with_capacity(file_size as usize);
    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes, negative height = top-down)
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

/// Renders 5 real GDI+ HUD cards to 32-bit BMPs on disk and validates rendering quality.
pub fn run_visual_hud_audit(out_dir: &std::path::Path) -> Result<Vec<String>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    struct AuditCard {
        fname: &'static str,
        title: &'static str,
        meta: &'static str,
        line2: &'static str,
        line3: &'static str,
        line4: &'static str,
        severity: &'static str,
        pinned: bool,
        hc: bool,
    }
    let cards = [
        AuditCard {
            fname: "01_upgrade.bmp",
            title: "[✓] UPGRADE +18.4% · STORMRENDER",
            meta: "Bombard Crossbow  ·  Affixes: P 2/3 · S 2/3  ·  Open: 1P / 1S",
            line2: "DPS Q20: 468.2 (+72.8)  ·  +84 Life  ·  +41% Ele Res",
            line3: "Destaques: T1 Phys% + T1 Lightning Flat · Ideal p/ Exalted ou Omen",
            line4: "Ctrl+D Preço · Ctrl+Alt+D Fixar · F5 Comparar · F8 Equipar · F9 Deck",
            severity: "upgrade",
            pinned: false,
            hc: false,
        },
        AuditCard {
            fname: "02_disenchant.bmp",
            title: "[✕] DISENCHANT · DAMNATION WARD",
            meta: "Quilted Vest  ·  Affixes: P 0/3 · S 3/3  ·  Open: 3P / 0S",
            line2: "+12% Ele Res  ·  Abaixo do equipamento atual (-14.2% EHP)",
            line3: "Sugestão: Desencantar ou vender por Gold (3 prefixos livres)",
            line4: "Ctrl+D Preço · Ctrl+Alt+D Fixar · F5 Comparar · F8 Equipar · F9 Deck",
            severity: "info",
            pinned: false,
            hc: false,
        },
        AuditCard {
            fname: "03_waystone_brick.bmp",
            title: "[✕] BRICK · WAYSTONE TIER 15",
            meta: "2 mods letais detectados  ·  Risco crítico de morte / brick",
            line2: "No Regeneration  ·  -15% Maximum Player Resistances",
            line3: "⚠ NÃO ENTRE NESTE MAPA sem trocar build ou flask!",
            line4: "F11 Regex 250-char · F9 Abrir Scanner de Waystones",
            severity: "brick",
            pinned: false,
            hc: false,
        },
        AuditCard {
            fname: "04_trade2_live.bmp",
            title: "[◆] TRADE2 · STORMRENDER",
            meta: "Bombard Crossbow  ·  42 anúncios ativos · 2 fixers filtrados",
            line2: "Mediana: 14.5 Ex (0.12 Div)  ·  Faixa 12–18 Ex [HIGH]",
            line3: "Alta liquidez · Instant Buyout recomendado (~14 Ex)",
            line4: "Ctrl+Alt+D Fixar · F9 Ver Anúncios no Deck",
            severity: "upgrade",
            pinned: false,
            hc: false,
        },
        AuditCard {
            fname: "05_high_contrast_pinned.bmp",
            title: "[◆] TRADE2 · ASTRAMENTIS",
            meta: "Stellar Amulet  ·  18 anúncios ativos · 1 fixer filtrado",
            line2: "Mediana: 16.200 Ex (135.0 Div)  ·  Faixa 15.6k–17.0k Ex [HIGH]",
            line3: "Item Chase (Unique) · Alta demanda em Trade2",
            line4: "FIXADO · F7 Fechar · F9 Abrir Deck Completo",
            severity: "trade",
            pinned: true,
            hc: true,
        },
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
        for msg in &cards {
            let fname = msg.fname;
            let hc = msg.hc;
            let width = 580i32;
            let height = 178i32;
            let mem_dc = win32::CreateCompatibleDC(screen_dc);
            let bmi = win32::BITMAPINFO {
                bmiHeader: win32::BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<win32::BITMAPINFOHEADER>() as u32,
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
            let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = win32::SelectObject(mem_dc, hbmp);

            let mut graphics: *mut c_void = null_mut();
            if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
                win32::GdipSetSmoothingMode(graphics, 4);
                win32::GdipSetTextRenderingHint(graphics, 4);
                win32::GdipGraphicsClear(graphics, 0xFF0A_0908);

                let is_destructive = msg.line3.starts_with('⚠') || msg.line3.starts_with('▲');
                let accent_color: u32 = match msg.severity {
                    "brick" => crate::poe2_theme::MOD_CORRUPTED,
                    "warn" => crate::poe2_theme::RARITY_RARE,
                    "upgrade" => crate::poe2_theme::RARITY_RELIC,
                    "trade" => crate::poe2_theme::RARITY_UNIQUE,
                    _ => crate::poe2_theme::CHROME_TITLE,
                };
                // High-contrast title ink decoupled from header patina color (zero color-on-same-color collision)
                let title_ink: u32 = match msg.severity {
                    "brick" => crate::poe2_theme::APCA_BRICK_CORAL,
                    "warn" => crate::poe2_theme::APCA_WARN_AMBER,
                    "upgrade" => crate::poe2_theme::APCA_UPGRADE_MINT,
                    _ => crate::poe2_theme::APCA_TITLE_GOLD,
                };
                let border_color: u32 = if msg.pinned {
                    crate::poe2_theme::APCA_AFFIX_BLUE
                } else if is_destructive {
                    crate::poe2_theme::MOD_CORRUPTED
                } else if hc {
                    crate::poe2_theme::VAAL_GOLD
                } else {
                    crate::poe2_theme::VAAL_BRONZE
                };
                let text_main: u32 = crate::poe2_theme::APCA_BODY_IVORY;
                let text_l3: u32 = if is_destructive {
                    crate::poe2_theme::APCA_BRICK_CORAL
                } else if hc {
                    crate::poe2_theme::APCA_TITLE_GOLD
                } else {
                    crate::poe2_theme::APCA_AFFIX_BLUE
                };
                let text_l4: u32 = crate::poe2_theme::APCA_MUTED_SAND;

                // Onda J: 2px Outer Shadow + PoE 2 Native Tooltip Chrome + Deep Matte Text Scrim (RMS < 3.0)
                crate::poe2_theme::draw_outer_frame_shadow_2px(graphics, 1.0, 1.0, (width - 4) as f32, (height - 4) as f32);
                crate::poe2_theme::draw_poe2_tooltip_chrome(
                    graphics,
                    1.0,
                    1.0,
                    (width - 3) as f32,
                    (height - 3) as f32,
                    30.0,
                    accent_color,
                    hc,
                    is_destructive,
                );
                crate::poe2_theme::draw_matte_text_scrim(graphics, 8.0, 34.0, (width - 16) as f32, (height - 42) as f32, 255);
                crate::poe2_theme::draw_poe2_bronze_divider(
                    graphics,
                    14.0,
                    132.0,
                    (width - 28) as f32,
                    border_color,
                );

                let fam = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_NUMBERS);
                let serif_fam = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_HEADER);
                if !fam.is_null() {
                    let mut f_title: *mut c_void = null_mut();
                    let mut f_meta: *mut c_void = null_mut();
                    let mut f_body: *mut c_void = null_mut();
                    let mut f_sub: *mut c_void = null_mut();
                    let mut f_foot: *mut c_void = null_mut();
                    win32::GdipCreateFont(fam, 12.8, 1, 2, &mut f_title);
                    win32::GdipCreateFont(fam, 11.6, 0, 2, &mut f_meta);
                    win32::GdipCreateFont(fam, 13.0, 0, 2, &mut f_body);
                    win32::GdipCreateFont(fam, 12.2, if is_destructive { 1 } else { 0 }, 2, &mut f_sub);
                    win32::GdipCreateFont(fam, 11.2, 0, 2, &mut f_foot);

                    let mut sfmt: *mut c_void = null_mut();
                    if win32::GdipCreateStringFormat(0, 0, &mut sfmt) == 0 && !sfmt.is_null() {
                        win32::GdipSetStringFormatTrimming(sfmt, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                        win32::GdipSetStringFormatLineAlign(sfmt, win32::STRING_ALIGNMENT_CENTER);
                    }

                    let title_str = if msg.pinned { format!("📌 {}", msg.title) } else { msg.title.to_string() };
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_title, title_ink, &title_str, 26.0, 4.0, (width - 52) as f32, 26.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_meta, crate::poe2_theme::APCA_LABEL_WARM, msg.meta, 16.0, 42.0, (width - 32) as f32, 20.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_body, text_main, msg.line2, 16.0, 68.0, (width - 32) as f32, 24.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_sub, text_l3, msg.line3, 16.0, 96.0, (width - 32) as f32, 24.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_foot, text_l4, msg.line4, 16.0, 140.0, (width - 32) as f32, 22.0, sfmt);

                    if !sfmt.is_null() {
                        win32::GdipDeleteStringFormat(sfmt);
                    }
                    win32::GdipDeleteFont(f_title);
                    win32::GdipDeleteFont(f_meta);
                    win32::GdipDeleteFont(f_body);
                    win32::GdipDeleteFont(f_sub);
                    win32::GdipDeleteFont(f_foot);
                    win32::GdipDeleteFontFamily(fam);
                }
                if !serif_fam.is_null() {
                    win32::GdipDeleteFontFamily(serif_fam);
                }
                win32::GdipDeleteGraphics(graphics);
            }

            if !bits.is_null() {
                let slice = std::slice::from_raw_parts(bits as *const u8, (width * height * 4) as usize);
                let out_path = out_dir.join(fname);
                write_bgra_bmp(&out_path, width, height, slice)?;
                written.push(out_path.to_string_lossy().to_string());
            }

            win32::SelectObject(mem_dc, old);
            win32::DeleteObject(hbmp);
            win32::DeleteDC(mem_dc);
        }

        // Render 16_cursor_popover_interactive.bmp (480x496 PoE 2 Native Rare Tooltip — Pixel-Perfect APCA Readability)
        {
            let pw: i32 = 480;
            let ph: i32 = 496;
            let mem_dc = win32::CreateCompatibleDC(screen_dc);
            let mut bmi: win32::BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader.biSize = std::mem::size_of::<win32::BITMAPINFOHEADER>() as win32::DWORD;
            bmi.bmiHeader.biWidth = pw;
            bmi.bmiHeader.biHeight = -ph;
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = win32::BI_RGB;
            let mut bits: *mut c_void = null_mut();
            let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = win32::SelectObject(mem_dc, hbmp);
            let mut graphics: *mut c_void = null_mut();
            if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
                win32::GdipSetSmoothingMode(graphics, 4);
                // Onda J: AntiAliasGridFit (3) for crisp sub-pixel hinted outlines on deep obsidian scrim
                win32::GdipSetTextRenderingHint(graphics, 4);
                win32::GdipGraphicsClear(graphics, 0xFF08_0706);

                // Authentic PoE 2 Rare Double-Line Tooltip Chrome + 2px outer shadow + deep matte reading scrim
                crate::poe2_theme::draw_outer_frame_shadow_2px(graphics, 1.0, 1.0, (pw - 4) as f32, (ph - 4) as f32);
                crate::poe2_theme::draw_poe2_tooltip_chrome(
                    graphics,
                    1.0,
                    1.0,
                    (pw - 3) as f32,
                    (ph - 3) as f32,
                    66.0,
                    crate::poe2_theme::RARITY_RARE,
                    false,
                    false,
                );
                crate::poe2_theme::draw_matte_text_scrim(graphics, 10.0, 70.0, (pw - 20) as f32, (ph - 80) as f32, 255);

                let fam_hdr = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_HEADER);
                let fam_num = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_NUMBERS);
                let h_fam = if !fam_hdr.is_null() { fam_hdr } else { fam_num };
                let n_fam = if !fam_num.is_null() { fam_num } else { h_fam };

                if !n_fam.is_null() {
                    let mut f_title: *mut c_void = null_mut();
                    let mut f_base: *mut c_void = null_mut();
                    let mut f_prop: *mut c_void = null_mut();
                    let mut f_mod: *mut c_void = null_mut();
                    let mut f_badge: *mut c_void = null_mut();
                    let mut f_foot_h: *mut c_void = null_mut();
                    let mut f_foot: *mut c_void = null_mut();
                    let mut f_foot_s: *mut c_void = null_mut();

                    // Pixel-perfect readable sizes (UnitPixel = 2): solid >=1.3px stems, zero hairline fade
                    win32::GdipCreateFont(h_fam, 19.0, 1, 2, &mut f_title);
                    win32::GdipCreateFont(n_fam, 13.5, 1, 2, &mut f_base);
                    win32::GdipCreateFont(n_fam, 13.5, 0, 2, &mut f_prop);
                    win32::GdipCreateFont(n_fam, 14.0, 0, 2, &mut f_mod);
                    win32::GdipCreateFont(n_fam, 11.5, 1, 2, &mut f_badge);
                    win32::GdipCreateFont(n_fam, 13.0, 1, 2, &mut f_foot_h);
                    win32::GdipCreateFont(n_fam, 13.5, 1, 2, &mut f_foot);
                    win32::GdipCreateFont(n_fam, 12.0, 0, 2, &mut f_foot_s);

                    // 1. Centered 2-line Rare Header inside darkened hammered gold bar (WCAG > 12:1)
                    let hw = (pw - 56) as f32;
                    crate::poe2_theme::draw_poe2_text_centered(graphics, f_title, 0xFFFF_F6B8, "TORMENT PAW", 28.0, 7.0, hw, 28.0);
                    crate::poe2_theme::draw_poe2_text_centered(graphics, f_base, crate::poe2_theme::APCA_SUBTITLE_GOLD, "EXPERT JEWELLED GLOVES", 28.0, 36.0, hw, 24.0);

                    // 2. Compact Non-Redundant Craft & Signal Strip (replaces native-duplicated lines)
                    let bw = (pw - 32) as f32;
                    crate::poe2_theme::draw_poe2_text_centered(
                        graphics,
                        f_prop,
                        crate::poe2_theme::APCA_LABEL_WARM,
                        "GLOVES · iLvl 82 · ES 55 (+20%) · Open: 1P / 0S",
                        16.0,
                        78.0,
                        bw,
                        22.0,
                    );
                    crate::poe2_theme::draw_poe2_bronze_divider(graphics, 18.0, 106.0, (pw - 36) as f32, crate::poe2_theme::VAAL_BRONZE);

                    // 3. Frontier Left-Aligned Scannable Mod Rows (Checkbox + [I/P/S] Origin Pill + Roll Bar + Tier)
                    let mut lfmt: *mut c_void = null_mut();
                    win32::GdipCreateStringFormat(0, 0, &mut lfmt);
                    if !lfmt.is_null() {
                        win32::GdipSetStringFormatLineAlign(lfmt, win32::STRING_ALIGNMENT_CENTER);
                        win32::GdipSetStringFormatTrimming(lfmt, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                    }

                    // Implicit row
                    let imp_text = "+12% to Lightning Resistance (implicit)";
                    let imp_origin = crate::poe2::infer_mod_origin(imp_text);
                    let imp_pill = format!("[{}]", imp_origin.pill());
                    crate::poe2_theme::draw_poe2_circular_checkbox(graphics, 28.0, 125.0, 7.5, true, false);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_badge, crate::poe2_theme::APCA_SUBTITLE_GOLD, &imp_pill, 41.0, 114.0, 26.0, 22.0, lfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_mod, crate::poe2_theme::APCA_AFFIX_BLUE, "+12% to Lightning Resistance", 68.0, 114.0, 290.0, 22.0, lfmt);
                    crate::poe2_theme::draw_poe2_roll_bar(graphics, 362.0, 122.0, 50.0, 7.0, 0.85, false);
                    crate::poe2_theme::draw_poe2_tier_badge(graphics, (pw - 56) as f32, 115.0, 36.0, 20.0, f_badge, "IMP", false);

                    crate::poe2_theme::draw_poe2_bronze_divider(graphics, 18.0, 146.0, (pw - 36) as f32, crate::poe2_theme::VAAL_BRONZE);

                    // Explicit rows with auto-triaged lowMods dimming + roll-within-tier bars
                    let mods: [(&str, &str, bool, f32); 5] = [
                        ("Adds 10 to 26 Physical Damage to Attacks", "T2", false, 0.78),
                        ("Adds 1 to 3 Cold Damage to Attacks", "T6", false, 0.22),
                        ("+116 to maximum Life", "T1", true, 0.94),
                        ("+29 to Intelligence", "T2", false, 0.72),
                        ("+39% to Lightning Resistance", "T1", true, 0.91),
                    ];
                    let mut my = 158.0f32;
                    for (mtext, tier, is_t1, roll_pct) in mods {
                        let is_low = crate::poe2::is_low_value_mod(mtext);
                        let origin = crate::poe2::infer_mod_origin(mtext);
                        let pill = format!("[{}]", origin.pill());
                        let checked = !is_low;
                        let txt_col = if is_low {
                            crate::poe2_theme::APCA_LOW_MOD_SLATE
                        } else {
                            crate::poe2_theme::APCA_AFFIX_BLUE
                        };
                        let pill_col = if is_low {
                            crate::poe2_theme::APCA_LOW_MOD_SLATE
                        } else if is_t1 {
                            crate::poe2_theme::APCA_TITLE_GOLD
                        } else {
                            crate::poe2_theme::APCA_LABEL_WARM
                        };
                        crate::poe2_theme::draw_poe2_circular_checkbox(graphics, 28.0, my + 12.0, 7.5, checked, false);
                        crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_badge, pill_col, &pill, 41.0, my, 26.0, 24.0, lfmt);
                        crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_mod, txt_col, mtext, 68.0, my, 290.0, 24.0, lfmt);
                        crate::poe2_theme::draw_poe2_roll_bar(graphics, 362.0, my + 9.0, 50.0, 7.0, roll_pct, is_t1);
                        crate::poe2_theme::draw_poe2_tier_badge(graphics, (pw - 56) as f32, my + 2.0, 36.0, 20.0, f_badge, tier, is_t1);
                        my += 36.0;
                    }

                    crate::poe2_theme::draw_poe2_bronze_divider(graphics, 18.0, 348.0, (pw - 36) as f32, crate::poe2_theme::VAAL_BRONZE);

                    // 4. Recessed VaalSight · Trade2 Instant Buyout + Seller Diversity + PoB2 Verdict Footer
                    let fx = 16.0f32;
                    let fy = 360.0f32;
                    let fw = (pw - 32) as f32;
                    let fh = 122.0f32;
                    crate::poe2_theme::draw_poe2_recessed_well(graphics, fx, fy, fw, fh, Some(0xFFC4_9C50));
                    crate::poe2_theme::draw_matte_text_scrim(graphics, fx + 4.0, fy + 4.0, fw - 8.0, fh - 8.0, 255);

                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_foot_h, crate::poe2_theme::APCA_TITLE_GOLD, "VAALSIGHT · TRADE2 INSTANT BUYOUT", fx + 14.0, fy + 10.0, fw - 28.0, 22.0, lfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_foot, crate::poe2_theme::APCA_BODY_IVORY, "MEDIANA: 4,2 DIV · 38 listagens · 34 vendedores", fx + 14.0, fy + 36.0, fw - 28.0, 22.0, lfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_foot, crate::poe2_theme::APCA_UPGRADE_MINT, "VEREDITO: +14,8% EHP UPGRADE · SPIRIT OK", fx + 14.0, fy + 62.0, fw - 28.0, 22.0, lfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, f_foot_s, crate::poe2_theme::APCA_MUTED_SAND, "Ctrl+D Filtros · F8 Equipar · Esc Fechar", fx + 14.0, fy + 88.0, fw - 28.0, 20.0, lfmt);

                    if !lfmt.is_null() { win32::GdipDeleteStringFormat(lfmt); }
                    win32::GdipDeleteFont(f_title);
                    win32::GdipDeleteFont(f_base);
                    win32::GdipDeleteFont(f_prop);
                    win32::GdipDeleteFont(f_mod);
                    win32::GdipDeleteFont(f_badge);
                    win32::GdipDeleteFont(f_foot_h);
                    win32::GdipDeleteFont(f_foot);
                    win32::GdipDeleteFont(f_foot_s);
                }
                if !fam_hdr.is_null() { win32::GdipDeleteFontFamily(fam_hdr); }
                if !fam_num.is_null() { win32::GdipDeleteFontFamily(fam_num); }
                win32::GdipDeleteGraphics(graphics);
            }
            if !bits.is_null() {
                let slice = std::slice::from_raw_parts(bits as *const u8, (pw * ph * 4) as usize);
                let out_path = out_dir.join("16_cursor_popover_interactive.bmp");
                write_bgra_bmp(&out_path, pw, ph, slice)?;
                written.push(out_path.to_string_lossy().to_string());
            }
            win32::SelectObject(mem_dc, old);
            win32::DeleteObject(hbmp);
            win32::DeleteDC(mem_dc);
        }

        // Render 19_micro_card_compact.bmp (Onda K Layer-1 Micro-Card: 356x80 <= 360x82, APCA >= 12:1)
        {
            let mw: i32 = 356;
            let mh: i32 = 80;
            let mem_dc = win32::CreateCompatibleDC(screen_dc);
            let mut bmi: win32::BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader.biSize = std::mem::size_of::<win32::BITMAPINFOHEADER>() as win32::DWORD;
            bmi.bmiHeader.biWidth = mw;
            bmi.bmiHeader.biHeight = -mh;
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = win32::BI_RGB;
            let mut bits: *mut c_void = null_mut();
            let hbmp = win32::CreateDIBSection(mem_dc, &bmi, win32::DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = win32::SelectObject(mem_dc, hbmp);
            let mut graphics: *mut c_void = null_mut();
            if win32::GdipCreateFromHDC(mem_dc, &mut graphics) == 0 && !graphics.is_null() {
                win32::GdipSetSmoothingMode(graphics, 4);
                win32::GdipSetTextRenderingHint(graphics, 4);
                win32::GdipGraphicsClear(graphics, 0xFF08_0706);
                crate::poe2_theme::draw_outer_frame_shadow_2px(graphics, 1.0, 1.0, (mw - 4) as f32, (mh - 4) as f32);
                crate::poe2_theme::draw_poe2_tooltip_chrome(
                    graphics, 1.0, 1.0, (mw - 3) as f32, (mh - 3) as f32, 26.0,
                    crate::poe2_theme::RARITY_RELIC, true, false,
                );
                crate::poe2_theme::draw_matte_text_scrim(graphics, 8.0, 28.0, (mw - 16) as f32, (mh - 34) as f32, 255);
                let fam_b = crate::poe2_theme::resolve_gdiplus_font_family(crate::poe2_theme::FONT_CHAIN_NUMBERS);
                if !fam_b.is_null() {
                    let mut ft: *mut c_void = null_mut();
                    let mut fb: *mut c_void = null_mut();
                    let mut fs: *mut c_void = null_mut();
                    win32::GdipCreateFont(fam_b, 13.2, 1, 2, &mut ft);
                    win32::GdipCreateFont(fam_b, 13.2, 1, 2, &mut fb);
                    win32::GdipCreateFont(fam_b, 11.8, 0, 2, &mut fs);
                    let mut sfmt: *mut c_void = null_mut();
                    win32::GdipCreateStringFormat(0, 0, &mut sfmt);
                    if !sfmt.is_null() {
                        win32::GdipSetStringFormatLineAlign(sfmt, win32::STRING_ALIGNMENT_CENTER);
                        win32::GdipSetStringFormatTrimming(sfmt, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
                    }
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, ft, crate::poe2_theme::APCA_UPGRADE_MINT, "[✓] UPGRADE · TORMENT PAW", 24.0, 3.0, (mw - 48) as f32, 24.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, fb, crate::poe2_theme::APCA_BODY_IVORY, "+14.8% EHP · Est. ~4.2 Div (2x T1)", 14.0, 31.0, (mw - 28) as f32, 22.0, sfmt);
                    crate::poe2_theme::draw_poe2_text_shadowed(graphics, fs, crate::poe2_theme::APCA_MUTED_SAND, "Ctrl+D Popover · F8 Equip · Esc Close", 14.0, 53.0, (mw - 28) as f32, 20.0, sfmt);
                    if !sfmt.is_null() { win32::GdipDeleteStringFormat(sfmt); }
                    win32::GdipDeleteFont(ft);
                    win32::GdipDeleteFont(fb);
                    win32::GdipDeleteFont(fs);
                    win32::GdipDeleteFontFamily(fam_b);
                }
                win32::GdipDeleteGraphics(graphics);
            }
            if !bits.is_null() {
                let slice = std::slice::from_raw_parts(bits as *const u8, (mw * mh * 4) as usize);
                let out_path = out_dir.join("19_micro_card_compact.bmp");
                write_bgra_bmp(&out_path, mw, mh, slice)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_engine::parse_poe2_item;

    #[test]
    fn test_popover_roll_tolerance_clamping_and_rebuild() {
        let item = parse_poe2_item("Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Jacket\n--------\nItem Level: 82\n--------\n+100 to maximum Life\n").unwrap();
        let mut pop = CursorPopoverState::from_item(&item, 500, 400);
        assert_eq!(pop.roll_tolerance_pct, 10.0);
        pop.adjust_roll_tolerance(10, &item);
        assert_eq!(pop.roll_tolerance_pct, 40.0);
        pop.adjust_roll_tolerance(-20, &item);
        assert_eq!(pop.roll_tolerance_pct, 0.0);
        assert!(pop.active_stat_labels.iter().any(|l| l.contains("Life>=100")));
    }

    #[test]
    fn test_popover_autodismiss_and_pin_ctrl_hold() {
        let item = parse_poe2_item("Item Class: Rings\nRarity: Rare\nLoop\nGold Ring\n--------\nItem Level: 80\n").unwrap();
        let mut pop = CursorPopoverState::from_item(&item, 400, 400);
        assert!(!pop.should_auto_dismiss(450, 420, false));
        assert!(pop.should_auto_dismiss(800, 400, false));
        assert!(!pop.should_auto_dismiss(800, 400, true));
        pop.pinned = true;
        assert!(!pop.should_auto_dismiss(900, 900, false));
    }

    #[test]
    fn test_popover_mod_section_partitioning() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Jacket\n--------\nItem Level: 82\n--------\n+15% to Fire Resistance (implicit)\n+15 to Spirit (soul core)\n+110 to maximum Life\n";
        let item = parse_poe2_item(raw).unwrap();
        let rows = partition_item_mods_for_popover(&item);
        assert_eq!(rows.iter().filter(|r| r.section == PopoverSection::Implicit).count(), 1);
        assert_eq!(rows.iter().filter(|r| r.section == PopoverSection::Augment).count(), 1);
        assert_eq!(rows.iter().filter(|r| r.section == PopoverSection::Explicit).count(), 1);
    }

    #[test]
    fn test_heldout_popover_checkbox_toggle_updates_query() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Jacket\n--------\nItem Level: 82\n--------\n+100 to maximum Life\n+40% to Fire Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let mut pop = CursorPopoverState::from_item(&item, 300, 300);
        assert_eq!(pop.active_stat_count, 2);
        pop.toggle_mod_checkbox(0, &item);
        assert_eq!(pop.active_stat_count, 1);
        pop.toggle_mod_checkbox(0, &item);
        assert_eq!(pop.active_stat_count, 2);
    }

    #[test]
    fn test_onda_j_non_colliding_cursor_placement() {
        // Right-side inventory (x=1620 on 1920x1080): must place to LEFT of cursor
        let (lx, ly) = compute_non_colliding_overlay_pos(1620, 520, 360, 82, 0, 0, 1920, 1080);
        assert!(lx + 360 < 1620, "right-side cursor must place card to the LEFT of native tooltip");
        assert!(ly >= 8 && ly + 82 <= 1072);
        // Left-side stash (x=280): must place to RIGHT of cursor
        let (rx, _) = compute_non_colliding_overlay_pos(280, 300, 360, 82, 0, 0, 1920, 1080);
        assert!(rx > 280, "left-side cursor must place card to the RIGHT");
        // Multi-monitor negative coordinates (-1920..0)
        let (mx, my) = compute_non_colliding_overlay_pos(-200, 400, 360, 82, -1920, 0, 1920, 1080);
        assert!(mx >= -1912 && mx + 360 < -200 && my >= 8);
    }

    #[test]
    fn test_onda_k_micro_card_dimensions_and_latency() {
        let t0 = std::time::Instant::now();
        let raw = "Item Class: Gloves\nRarity: Rare\nTorment Paw\nExpert Jewelled Gloves\n--------\nItem Level: 82\n--------\n+116 to maximum Life\n+39% to Lightning Resistance\n";
        let st = AppState::new(0);
        let dec = evaluate_item(raw, &st.equipped, None, &st.league, "en", Some(&st.build_profile)).unwrap();
        let micro = build_micro_card_layout(&dec, true);
        let elapsed_ms = t0.elapsed().as_millis();
        assert!(micro.width <= 360 && micro.height <= 82, "Micro-Card must be <= 360x82, got {}x{}", micro.width, micro.height);
        assert!(elapsed_ms < 300, "Micro-Card evaluation must be <300ms, got {}ms", elapsed_ms);
        assert!(micro.title.contains(micro.cvd_glyph));
    }

    #[test]
    fn test_onda_k_live_popover_tiers_and_buyout() {
        let raw = "Item Class: Gloves\nRarity: Rare\nTorment Paw\nExpert Jewelled Gloves\n--------\nItem Level: 82\n--------\n+12% to Lightning Resistance (implicit)\n+116 to maximum Life\n+39% to Lightning Resistance\nAdds 1 to 3 Cold Damage to Attacks\n";
        let item = parse_poe2_item(raw).unwrap();
        let mut pop = CursorPopoverState::from_item(&item, 1200, 420);
        assert!(pop.item_name.contains("Torment Paw"));
        assert!(pop.rows.iter().any(|r| r.tier_badge == "T1" && r.is_top_tier));
        assert!(pop.rows.iter().any(|r| r.tier_badge == "T6"));
        let before = pop.active_stat_count;
        pop.toggle_mod_checkbox(1, &item);
        assert_ne!(pop.active_stat_count, before, "toggling mod checkbox must rebuild live query");
        pop.update_buyout_median(&[480.0, 504.0, 528.0], 120.0);
        assert!((pop.buyout_median_ex - 504.0).abs() < 0.01);
        assert!((pop.buyout_median_div - 4.2).abs() < 0.01);
        assert_eq!(pop.buyout_listings, 3);
    }

    #[test]
    fn test_v1_prerelease_corridor_clamp_smart_mods_expert_mode_and_craft() {
        let raw = "Item Class: Gloves\nRarity: Rare\nTorment Paw\nExpert Jewelled Gloves\n--------\nItem Level: 82\n--------\nSanctified\n+116 to maximum Life\n+39% to Lightning Resistance\n+3 to Light Radius\n";
        let st = AppState::new(0);
        let dec = evaluate_item(raw, &st.equipped, None, &st.league, "en", Some(&st.build_profile)).unwrap();
        let beg = build_micro_card_layout_for_mode(&dec, true, false);
        let exp = build_micro_card_layout_for_mode(&dec, true, true);
        assert!(beg.width <= MICRO_CARD_MAX_W && MICRO_CARD_MAX_W <= 320, "corridor-safe <= 320px");
        assert!(exp.width <= MICRO_CARD_MAX_W);
        assert!(beg.subtitle.contains("LOCKED"), "beginner mode must decode Sanctified");
        assert!(exp.title.contains("[i82]") && exp.title.contains("SANCT"), "expert mode numeric triage");
        let item = parse_poe2_item(raw).unwrap();
        let rows = partition_item_mods_for_popover(&item);
        let life_checked = rows.iter().find(|r| r.text.contains("Life")).map(|r| r.checked).unwrap_or(false);
        let light_checked = rows.iter().find(|r| r.text.contains("Light Radius")).map(|r| r.checked).unwrap_or(true);
        assert!(life_checked, "high-value T1 Life must be pre-checked");
        assert!(!light_checked, "dead Light Radius mod must NOT be pre-checked");
        let mods_desecrated = vec![
            "+110 to maximum Life".to_string(),
            "+35% to Fire Resistance".to_string(),
            "+32% to Cold Resistance".to_string(),
            "+18% to Chaos Resistance (desecrated)".to_string(),
        ];
        let (elig, cnt, code) = crate::poe2::check_fracturing_orb_eligibility(&mods_desecrated);
        assert!(!elig && cnt == 3 && code == "BLOCKED_DESECRATED_EXCLUDED");
        let (smin, smax, schance) = crate::poe2::sanctify_breakpoint_preview(3);
        assert_eq!((smin, smax), (2, 4));
        assert!(schance > 9.0 && schance < 16.0);
    }

    #[test]
    fn test_onda_k_foreground_autohide_logic() {
        assert!(should_auto_hide_for_foreground(false, false, false, false));
        assert!(!should_auto_hide_for_foreground(true, false, false, false));
        assert!(!should_auto_hide_for_foreground(false, true, false, false));
        assert!(!should_auto_hide_for_foreground(false, false, true, false));
        assert!(!should_auto_hide_for_foreground(false, false, false, true));
    }

    #[test]
    fn test_onda_k_esc_instant_dismiss() {
        let raw = "Item Class: Gloves\nRarity: Rare\nTorment Paw\nExpert Jewelled Gloves\n--------\nItem Level: 82\n--------\n+116 to maximum Life\n";
        let item = parse_poe2_item(raw).unwrap();
        let mut st = AppState::new(0);
        st.hud_visible = true;
        st.set_hud_toast("Test", "Line2", "Line3", "info");
        let mut pop = Some(CursorPopoverState::from_item(&item, 500, 400));
        dismiss_hud_and_popover(&mut st, &mut pop);
        assert!(!st.hud_visible);
        assert!(pop.is_none());
    }

    #[cfg(target_os = "windows")]
    fn write_bgra_png(path: &std::path::Path, w: i32, h: i32, bgra: &[u8]) -> Result<(), String> {
        fn crc32(data: &[u8]) -> u32 {
            let mut c = 0xFFFF_FFFFu32;
            for &b in data {
                c ^= b as u32;
                for _ in 0..8 {
                    c = if (c & 1) != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                }
            }
            !c
        }
        fn push_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            let start = out.len();
            out.extend_from_slice(tag);
            out.extend_from_slice(data);
            let crc = crc32(&out[start..]);
            out.extend_from_slice(&crc.to_be_bytes());
        }
        let width = w as usize;
        let height = h as usize;
        let mut raw = Vec::with_capacity(height * (1 + width * 4));
        for y in 0..height {
            raw.push(0u8); // filter type 0
            for x in 0..width {
                let idx = (y * width + x) * 4;
                let b = bgra[idx];
                let g = bgra[idx + 1];
                let r = bgra[idx + 2];
                let a = if bgra[idx + 3] == 0 { 255 } else { bgra[idx + 3] };
                raw.push(r);
                raw.push(g);
                raw.push(b);
                raw.push(a);
            }
        }
        // Uncompressed zlib stream (stored DEFLATE blocks)
        let mut z = Vec::with_capacity(raw.len() + (raw.len() / 65535 + 1) * 5 + 6);
        z.push(0x78);
        z.push(0x01);
        let mut offset = 0usize;
        while offset < raw.len() {
            let chunk = (raw.len() - offset).min(65535);
            let is_final = if offset + chunk >= raw.len() { 1u8 } else { 0u8 };
            z.push(is_final);
            let len16 = chunk as u16;
            z.extend_from_slice(&len16.to_le_bytes());
            z.extend_from_slice(&(!len16).to_le_bytes());
            z.extend_from_slice(&raw[offset..offset + chunk]);
            offset += chunk;
        }
        let mut s1 = 1u32;
        let mut s2 = 0u32;
        for &b in &raw {
            s1 = (s1 + b as u32) % 65521;
            s2 = (s2 + s1) % 65521;
        }
        let adler = (s2 << 16) | s1;
        z.extend_from_slice(&adler.to_be_bytes());

        let mut png = Vec::with_capacity(z.len() + 64);
        png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);
        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&(w as u32).to_be_bytes());
        ihdr.extend_from_slice(&(h as u32).to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]); // 8-bit RGBA
        push_chunk(&mut png, b"IHDR", &ihdr);
        push_chunk(&mut png, b"IDAT", &z);
        push_chunk(&mut png, b"IEND", &[]);
        std::fs::write(path, png).map_err(|e| e.to_string())
    }

    #[cfg(target_os = "windows")]
    fn convert_bmp_file_to_png(bmp_path: &std::path::Path, png_path: &std::path::Path) -> Result<(i32, i32), String> {
        let bytes = std::fs::read(bmp_path).map_err(|e| e.to_string())?;
        if bytes.len() < 54 || &bytes[0..2] != b"BM" {
            return Err("invalid bmp".into());
        }
        let w = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let h_raw = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
        let h = h_raw.abs();
        let px_off = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
        let stride = (w as usize) * 4;
        let expected = stride * (h as usize);
        if bytes.len() < px_off + expected {
            return Err("truncated bmp".into());
        }
        let bgra = if h_raw < 0 {
            bytes[px_off..px_off + expected].to_vec()
        } else {
            let mut flipped = vec![0u8; expected];
            for y in 0..(h as usize) {
                let src_y = (h as usize) - 1 - y;
                flipped[y * stride..(y + 1) * stride]
                    .copy_from_slice(&bytes[px_off + src_y * stride..px_off + (src_y + 1) * stride]);
            }
            flipped
        };
        write_bgra_png(png_path, w, h, &bgra)?;
        Ok((w, h))
    }

    #[cfg(target_os = "windows")]
    fn analyze_bgra_quality(name: &str, w: i32, h: i32, bgra: &[u8], header_h: i32) {
        let lum = |r: u8, g: u8, b: u8| -> f32 {
            0.2126 * (r as f32 / 255.0) + 0.7152 * (g as f32 / 255.0) + 0.0722 * (b as f32 / 255.0)
        };
        let mut hdr_max_l = 0.0f32;
        let mut body_max_l = 0.0f32;
        let mut body_bg_sum = 0.0f32;
        let mut body_bg_cnt = 0u32;
        let mut right_edge_bright = 0u32;
        let mut bottom_edge_bright = 0u32;
        for y in 4..(h - 4) {
            for x in 10..(w - 6) {
                let idx = ((y * w + x) * 4) as usize;
                let (b, g, r) = (bgra[idx], bgra[idx + 1], bgra[idx + 2]);
                let l = lum(r, g, b);
                if y < header_h - 2 {
                    if l > hdr_max_l { hdr_max_l = l; }
                } else if y > header_h + 4 && y < h - 8 {
                    if l > body_max_l { body_max_l = l; }
                    if l < 0.12 {
                        body_bg_sum += l;
                        body_bg_cnt += 1;
                    }
                    if x >= w - 12 && l > 0.45 {
                        right_edge_bright += 1;
                    }
                }
                if y >= h - 6 && x > 14 && x < w - 14 && l > 0.50 {
                    bottom_edge_bright += 1;
                }
            }
        }
        let avg_bg = if body_bg_cnt > 0 { body_bg_sum / body_bg_cnt as f32 } else { 0.03 };
        let body_cr = (body_max_l + 0.05) / (avg_bg + 0.05);
        println!(
            "QA[{}] {}x{} | hdr_peak={:.2} body_peak={:.2} bg={:.3} CR={:.1}:1 | right_clip_px={} bottom_clip_px={}",
            name, w, h, hdr_max_l, body_max_l, avg_bg, body_cr, right_edge_bright, bottom_edge_bright
        );
        assert!(body_cr >= 4.5, "{} failed WCAG AA contrast: {:.1}:1", name, body_cr);
        assert!(hdr_max_l >= 0.40, "{} header text too dim: {:.2}", name, hdr_max_l);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn test_visual_qa_live_and_deck() {
        let out_dir = std::env::temp_dir().join("vaalsight_qa");
        let _ = std::fs::create_dir_all(&out_dir);

        // 1. Convert key BMPs from --visual-test if present so AI can visually inspect Deck & Popover
        let audit_dir = std::env::temp_dir().join("vaalsight_audit_before");
        for bmp_name in [
            "06_deck_home_pt.bmp",
            "07_deck_items_trade2.bmp",
            "09_deck_session.bmp",
            "10_deck_regex.bmp",
            "11_deck_acts.bmp",
            "12_deck_setup.bmp",
            "16_cursor_popover_interactive.bmp",
            "19_micro_card_compact.bmp",
        ] {
            let src = audit_dir.join(bmp_name);
            if src.exists() {
                let dst = out_dir.join(bmp_name.replace(".bmp", ".png"));
                let _ = convert_bmp_file_to_png(&src, &dst);
            }
        }

        // 2. Render ACTUAL LIVE Sprint 1-5 HUD & Zone Guide Bar code paths to PNG + run pixel QA!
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

            let live_cards = [
                (
                    "live_01_campaign_craft.png",
                    crate::state::HudMessage {
                        title: "[✓] UPGRADE · Tattered Robe (iLvl 8)".into(),
                        line2: "Score +22  ·  ES +18  ·  +14% Cold Res".into(),
                        line3: "⚒ BASE CRAFT (1P/1S livres) · Bom p/ Transmute/Augment · Salvage 1x".into(),
                        line4: "F2 Preço · F5 Fixar · F8 Equipar · Alt esconde".into(),
                        severity: "upgrade".into(),
                        pinned: false,
                    },
                ),
                (
                    "live_02_endgame_dual_ring.png",
                    crate::state::HudMessage {
                        title: "[✓] UPGRADE · Storm Band (Anel 2)".into(),
                        line2: "Score +34  ·  +78 Life  ·  +41% Ele Res  ·  +18% Cast Speed".into(),
                        line3: "⚒ CRAFT 2P/2S (1P/1S livres) · Trocar Anel 2 (+14.2% EHP)".into(),
                        line4: "F2 Preço · F5 Fixar · F8 Equipar Anel 2 · F9 Deck".into(),
                        severity: "upgrade".into(),
                        pinned: false,
                    },
                ),
                (
                    "live_03_off_build_weapon.png",
                    crate::state::HudMessage {
                        title: "[!] FORA DA BUILD · Bombard Crossbow".into(),
                        line2: "⚠ Fora da sua build (Quarterstaff · Monk) · DPS Q20: 468.2".into(),
                        line3: "⚒ CRAFT 2P/2S · Vale checar preço no Trade2 antes de vender".into(),
                        line4: "F2 Preço · F5 Fixar · F9 Deck".into(),
                        severity: "warn".into(),
                        pinned: false,
                    },
                ),
                (
                    "live_04_waystone_brick.png",
                    crate::state::HudMessage {
                        title: "[✕] BRICK · WAYSTONE TIER 15".into(),
                        line2: "⚠ No Regeneration · -15% Max Player Resistances".into(),
                        line3: "⚠ NÃO ENTRE NESTE MAPA — 2 mods letais para sua build!".into(),
                        line4: "F11 Regex 250-char · F9 Waystone Scanner".into(),
                        severity: "brick".into(),
                        pinned: false,
                    },
                ),
                (
                    "live_05_trade2_quicksell.png",
                    crate::state::HudMessage {
                        title: "[◆] TRADE2 · Woe Bite Crossbow".into(),
                        line2: "Mediana: 14.5 Ex (0.12 Div) · Venda Rápida: ~13 Ex · 42 anúncios".into(),
                        line3: "✓ HIGH · 2 fixers filtrados · Drivers: Q20 DPS + T1 Phys%".into(),
                        line4: "1 Div ≈ 120 Ex · F5 Fixar · F9 Ver Anúncios".into(),
                        severity: "trade".into(),
                        pinned: false,
                    },
                ),
            ];

            for (fname, banner) in &live_cards {
                if let Some((mem_dc, hbm, old_bm, bits, w, h)) = paint_hud_card_dib(
                    screen_dc,
                    banner,
                    false,
                    false,
                    crate::poe2_theme::ColorMode::Poe2Native,
                    100,
                    "compact",
                    false,
                    1920,
                    1080,
                ) {
                    let slice = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
                    analyze_bgra_quality(fname, w, h, slice, 34);
                    write_bgra_png(&out_dir.join(fname), w, h, slice).unwrap();
                    win32::SelectObject(mem_dc, old_bm);
                    win32::DeleteObject(hbm);
                    win32::DeleteDC(mem_dc);
                }
            }

            let zone_bars = [
                (
                    "live_06_zone_bar_campaign.png",
                    crate::state::ZoneGuideBanner {
                        title: "Ato 1 · Clearfell".into(),
                        objective: "Mate Beira of the Rotten Pack (Norte)".into(),
                        bonus_tip: "★ +10% Cold Resistance permanente".into(),
                        penalty: -10,
                    },
                    6u32,
                    4u32,
                ),
                (
                    "live_07_zone_bar_atlas.png",
                    crate::state::ZoneGuideBanner {
                        title: "Atlas · Savannah (T15)".into(),
                        objective: "Mapas: 14 · Mortes: 0 · 3m12s/mapa · Lucro: 2.8 Div/h".into(),
                        bonus_tip: "✓ Waystone seguro · F11 Regex · F9 Sessão".into(),
                        penalty: -60,
                    },
                    92u32,
                    81u32,
                ),
            ];

            for (fname, zb, clvl, alvl) in &zone_bars {
                for scale_pct in [100u32, 125u32, 135u32] {
                    if let Some((mem_dc, hbm, old_bm, bits, w, h)) =
                        paint_zone_guide_bar_dib(screen_dc, zb, scale_pct, false, *clvl, *alvl, 1920)
                    {
                        let slice = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
                        let tag = format!("{}@{}%", fname, scale_pct);
                        let hdr_h = ((24.0 * (scale_pct as f32 / 100.0)).round() as i32).max(20);
                        analyze_bgra_quality(&tag, w, h, slice, hdr_h);
                        if scale_pct == 100 {
                            write_bgra_png(&out_dir.join(fname), w, h, slice).unwrap();
                        }
                        win32::SelectObject(mem_dc, old_bm);
                        win32::DeleteObject(hbm);
                        win32::DeleteDC(mem_dc);
                    }
                }
            }

            win32::ReleaseDC(null_mut(), screen_dc);
            crate::poe2_theme::release_embedded_ofl_font_collection();
            if gdi_token != 0 {
                win32::GdiplusShutdown(gdi_token);
            }
        }
    }

    #[test]
    fn test_ultrawide_placement_and_mod_order_and_pb_delta() {
        // 1. Ultrawide & multi-aspect non-colliding placement (16:9, 21:9, 32:9)
        let monitors = [
            (1920, 1080),
            (2560, 1440),
            (2560, 1080),
            (3440, 1440),
            (5120, 1440),
        ];
        for (mw, mh) in monitors {
            let inv_cx = (mw as f32 * 0.80) as i32;
            let inv_cy = mh / 2;
            let (x_inv, y_inv) = compute_non_colliding_overlay_pos(inv_cx, inv_cy, 420, 160, 0, 0, mw, mh);
            assert!(x_inv >= 12 && x_inv + 420 <= mw - 12, "{}x{} inv x out of bounds: {}", mw, mh, x_inv);
            assert!(y_inv >= 12 && y_inv + 160 <= mh - 12, "{}x{} inv y out of bounds: {}", mw, mh, y_inv);
            assert!(x_inv + 420 <= inv_cx - 200, "{}x{} inv card collides with native tooltip: x_end={} cx={}", mw, mh, x_inv + 420, inv_cx);

            let st_cx = (mw as f32 * 0.20) as i32;
            let st_cy = mh / 2;
            let (x_st, y_st) = compute_non_colliding_overlay_pos(st_cx, st_cy, 420, 160, 0, 0, mw, mh);
            assert!(x_st >= 12 && x_st + 420 <= mw - 12, "{}x{} stash x out of bounds: {}", mw, mh, x_st);
            assert!(y_st >= 12 && y_st + 160 <= mh - 12, "{}x{} stash y out of bounds: {}", mw, mh, y_st);
            assert!(x_st >= st_cx + 200, "{}x{} stash card collides with native tooltip: x={} cx={}", mw, mh, x_st, st_cx);
        }

        // 2. Exact in-game mod order preservation (beats Sidekick #1410)
        let raw_item = "Item Class: Boots\nRarity: Rare\nStorm Stride\nRawhide Boots\n--------\nItem Level: 75\n--------\n+30% increased Movement Speed\n+88 to maximum Life\n+42% to Fire Resistance\n+38% to Cold Resistance";
        let item = crate::item_engine::parse_poe2_item(raw_item).expect("parse boots");
        let rows = partition_item_mods_for_popover(&item);
        let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(texts.len(), 4);
        assert!(texts[0].contains("Movement Speed"));
        assert!(texts[1].contains("maximum Life"));
        assert!(texts[2].contains("Fire Resistance"));
        assert!(texts[3].contains("Cold Resistance"));

        // 3. Live Personal Best (PB) delta tracking on Zone transitions
        let mut st = crate::state::AppState::new(0);
        st.current_zone = Some("Savannah (T15)".into());
        st.record_zone_transition("Hideout", Some(180));
        assert_eq!(st.zone_pb_secs.iter().find(|(z, _)| z == "Savannah (T15)").map(|(_, s)| *s), Some(180));
        assert_eq!(st.last_zone_delta, Some(("Savannah (T15)".into(), 0, 180)));
        st.current_zone = Some("Savannah (T15)".into());
        st.record_zone_transition("Hideout", Some(166));
        assert_eq!(st.zone_pb_secs.iter().find(|(z, _)| z == "Savannah (T15)").map(|(_, s)| *s), Some(166));
        assert_eq!(st.last_zone_delta, Some(("Savannah (T15)".into(), -14, 166)));
    }
}
