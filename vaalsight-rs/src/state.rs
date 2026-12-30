#![allow(dead_code)]
//! Shared thread-safe application state for VaalSight Native Rust Frontier Engine.

use crate::economy::{LiveEconomyCache, PriceCheckResult, RateLimitGovernor};
use crate::installer;
use crate::item_engine::{ItemDecision, ParsedItem};
use crate::json_mini::{parse_json, JVal};
use crate::pob2::BuildProfile;
use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TooltipAlign {
    LeftScannable,
    CenteredClassic,
}

impl TooltipAlign {
    pub fn as_str(self) -> &'static str {
        match self {
            TooltipAlign::LeftScannable => "left_scannable",
            TooltipAlign::CenteredClassic => "centered_classic",
        }
    }

    pub fn from_str_opt(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("centered_classic") {
            TooltipAlign::CenteredClassic
        } else {
            TooltipAlign::LeftScannable
        }
    }
}

#[derive(Debug, Clone)]
pub struct PriceCheckHistoryEntry {
    pub item_name: String,
    pub median_ex: f64,
    pub currency: String,
    pub listings: usize,
    pub verdict: String,
}

#[derive(Debug, Clone)]
pub struct MapRunStat {
    pub zone: String,
    pub duration_secs: u64,
    pub deaths: u32,
    pub net_div: f64,
}

#[derive(Debug, Clone)]
pub struct HudMessage {
    pub title: String,
    pub line2: String,
    pub line3: String,
    pub line4: String,
    pub severity: String, // "upgrade" | "trade" | "warn" | "brick" | "info"
    pub pinned: bool,
}

#[derive(Debug, Clone)]
pub struct ZoneGuideBanner {
    pub title: String,
    pub objective: String,
    pub bonus_tip: String,
    pub penalty: i32,
}

pub struct AppState {
    pub port: u16,
    pub lang: String,
    pub league: String,
    pub active_build: String,
    pub build_profile: BuildProfile,
    pub active_weapon_set: u8,
    pub spirit_reserved: u32,
    pub char_level: u32,
    pub area_level: u32,
    pub poesessid: String,
    pub economy: LiveEconomyCache,
    pub rate_limiter: RateLimitGovernor,
    pub last_price_check: Option<PriceCheckResult>,
    pub hud_density: String,
    pub hud_visible: bool,
    pub hud_edit_mode: bool,
    pub hud_x: i32,
    pub hud_y: i32,
    pub hud_cursor_anchor: Option<(i32, i32)>,
    pub high_contrast: bool,
    pub colorblind_mode: bool,
    pub font_scale: u32,
    pub tooltip_align: TooltipAlign,
    pub tooltip_scale_pct: u32,
    pub hud_scale_pct: u32,
    pub capture_safe_mode: bool,
    pub expert_mode: bool,
    pub twink_mode: bool,
    pub current_act: u8,
    pub current_penalty: i32,
    pub current_zone: Option<String>,
    pub zones_visited: u32,
    pub death_count: u32,
    pub recent_deaths: Vec<String>,
    pub last_death_context: Option<crate::poe2::DeathContextSnapshot>,
    pub act_splits: Vec<(String, u64)>,
    pub completed_rewards: HashSet<String>,
    pub equipped: HashMap<String, ParsedItem>,
    pub pinned_item: Option<ParsedItem>,
    pub last_decision: Option<ItemDecision>,
    pub active_regex: String,
    pub active_regex_preset: String,
    pub omni_key_enabled: bool,
    pub history: Vec<JVal>,
    pub price_check_history: Vec<PriceCheckHistoryEntry>,
    pub map_runs: Vec<MapRunStat>,
    pub hud_banner: Option<HudMessage>,
    pub zone_guide_bar: Option<ZoneGuideBanner>,
    pub zone_bar_visible: bool,
    pub zone_entered_at: Instant,
    pub zone_pb_secs: Vec<(String, u64)>,
    pub last_zone_delta: Option<(String, i64, u64)>,
    pub hud_owner_hwnd: isize,
    pub merchant_path: PathBuf,
    pub config_path: PathBuf,
    pub session_start: Instant,
}

impl AppState {
    pub fn new(port: u16) -> Self {
        let base_dir = installer::install_dir();
        let _ = fs::create_dir_all(&base_dir);
        let config_path = base_dir.join("config.json");
        let merchant_path = base_dir.join("merchant_history.jsonl");

        let mut st = Self {
            port,
            lang: "pt".to_string(),
            league: "Conquerors of Wraeclast".to_string(),
            active_build: "Lightning Arrow Deadeye".to_string(),
            build_profile: BuildProfile::default_deadeye(),
            active_weapon_set: 1,
            spirit_reserved: 0,
            char_level: 70,
            area_level: 72,
            poesessid: String::new(),
            economy: LiveEconomyCache::new(),
            rate_limiter: RateLimitGovernor::new(),
            last_price_check: None,
            hud_density: "compact".to_string(),
            hud_visible: true,
            hud_edit_mode: false,
            hud_x: 24,
            hud_y: 24,
            hud_cursor_anchor: None,
            high_contrast: false,
            colorblind_mode: false,
            font_scale: 100,
            tooltip_align: TooltipAlign::LeftScannable,
            tooltip_scale_pct: 100,
            hud_scale_pct: 100,
            capture_safe_mode: true,
            expert_mode: false,
            twink_mode: false,
            current_act: 1,
            current_penalty: 0,
            current_zone: None,
            zones_visited: 0,
            death_count: 0,
            recent_deaths: Vec::new(),
            last_death_context: None,
            act_splits: Vec::new(),
            completed_rewards: HashSet::new(),
            equipped: HashMap::new(),
            pinned_item: None,
            last_decision: None,
            active_regex: "!\"cannot regen|less recovery|penetrates\"".to_string(),
            active_regex_preset: "safe_mapping".to_string(),
            omni_key_enabled: false,
            history: Vec::new(),
            price_check_history: Vec::new(),
            map_runs: Vec::new(),
            hud_banner: None,
            zone_guide_bar: None,
            zone_bar_visible: true,
            zone_entered_at: Instant::now(),
            zone_pb_secs: Vec::new(),
            last_zone_delta: None,
            hud_owner_hwnd: 0,
            merchant_path,
            config_path,
            session_start: Instant::now(),
        };
        st.load_config();
        st.load_equipped_gear();
        if st.build_profile.source == "preset" {
            if let Some(detected) = BuildProfile::auto_detect_poe2_build_planner_profile() {
                st.active_build = detected.name.clone();
                st.build_profile = detected;
            }
        }
        st
    }

    fn equipped_gear_path(&self) -> PathBuf {
        self.config_path
            .parent()
            .map(|p| p.join("equipped_gear.json"))
            .unwrap_or_else(|| PathBuf::from("equipped_gear.json"))
    }

    pub fn load_equipped_gear(&mut self) {
        if let Ok(raw) = fs::read_to_string(self.equipped_gear_path()) {
            let v = parse_json(&raw);
            if let JVal::Obj(entries) = v {
                for (slot_key, item_val) in entries {
                    if let Some(it) = ParsedItem::from_jval(&item_val) {
                        self.equipped.insert(slot_key, it);
                    }
                }
            }
        }
    }

    pub fn save_equipped_gear(&self) {
        let mut entries: Vec<(String, JVal)> = self
            .equipped
            .iter()
            .map(|(k, it)| (k.clone(), it.to_jval()))
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        let obj = JVal::obj_owned(entries);
        let _ = fs::write(self.equipped_gear_path(), obj.to_json());
    }

    /// Equips an item into the tracked slot map, supporting dual rings (`ring_1` & `ring_2`),
    /// and persists the baseline to `equipped_gear.json`.
    pub fn equip_item(&mut self, item: ParsedItem) -> String {
        let assigned = if item.slot == "ring" {
            let same_1 = self.equipped.get("ring_1").map(|r| crate::item_engine::is_same_item_snapshot(r, &item)).unwrap_or(false);
            if same_1 {
                self.equipped.insert("ring_1".to_string(), item);
                "ring_1".to_string()
            } else if self.equipped.get("ring_2").map(|r| crate::item_engine::is_same_item_snapshot(r, &item)).unwrap_or(false) {
                self.equipped.insert("ring_2".to_string(), item);
                "ring_2".to_string()
            } else if !self.equipped.contains_key("ring_1") {
                self.equipped.insert("ring_1".to_string(), item);
                "ring_1".to_string()
            } else if !self.equipped.contains_key("ring_2") {
                self.equipped.insert("ring_2".to_string(), item);
                "ring_2".to_string()
            } else {
                let s1 = self.equipped.get("ring_1").map(|r| self.build_profile.score_for_build(r)).unwrap_or(0.0);
                let s2 = self.equipped.get("ring_2").map(|r| self.build_profile.score_for_build(r)).unwrap_or(0.0);
                let target = if s1 <= s2 { "ring_1" } else { "ring_2" };
                self.equipped.insert(target.to_string(), item);
                target.to_string()
            }
        } else {
            let slot = item.slot.clone();
            self.equipped.insert(slot.clone(), item);
            slot
        };
        self.save_equipped_gear();
        assigned
    }

    /// Records elapsed time for the previous zone and updates Personal Best (PB) delta.
    pub fn record_zone_transition(&mut self, next_zone: &str, elapsed_override_secs: Option<u64>) {
        if let Some(prev) = self.current_zone.clone() {
            let elapsed = elapsed_override_secs.unwrap_or_else(|| self.zone_entered_at.elapsed().as_secs());
            let prev_low = prev.to_ascii_lowercase();
            let is_hub = prev_low.contains("hideout") || prev_low.contains("encampment") || prev_low.contains("caravan") || prev_low.contains("ziggurat");
            if elapsed >= 15 && !is_hub && !prev.eq_ignore_ascii_case(next_zone) {
                let delta = if let Some((_, best)) = self.zone_pb_secs.iter_mut().find(|(z, _)| z == &prev) {
                    let d = elapsed as i64 - *best as i64;
                    if elapsed < *best {
                        *best = elapsed;
                    }
                    d
                } else {
                    self.zone_pb_secs.push((prev.clone(), elapsed));
                    0
                };
                self.last_zone_delta = Some((prev, delta, elapsed));
            }
        }
        self.zone_entered_at = Instant::now();
    }

    pub fn color_mode(&self) -> crate::poe2_theme::ColorMode {
        if self.colorblind_mode {
            crate::poe2_theme::ColorMode::ColorblindOkabeIto
        } else {
            crate::poe2_theme::ColorMode::Poe2Native
        }
    }

    pub fn load_config(&mut self) {
        if let Ok(raw) = fs::read_to_string(&self.config_path) {
            let v = parse_json(&raw);
            if let Some(l) = v.get_str("lang") {
                self.lang = l.to_string();
            }
            if let Some(lg) = v.get_str("league") {
                self.league = lg.to_string();
            }
            if let Some(b) = v.get_str("active_build") {
                self.active_build = b.to_string();
                self.build_profile = BuildProfile::from_preset_or_text(b);
            }
            if let Some(d) = v.get_str("hud_density") {
                self.hud_density = d.to_string();
            }
            if let Some(x) = v.get_f64("hud_x") {
                self.hud_x = (x as i32).max(0);
            }
            if let Some(y) = v.get_f64("hud_y") {
                self.hud_y = (y as i32).max(0);
            }
            if let Some(hc) = v.get_bool("high_contrast") {
                self.high_contrast = hc;
            }
            if let Some(cb) = v.get_bool("colorblind_mode") {
                self.colorblind_mode = cb;
            }
            if let Some(fs_val) = v.get_u64("font_scale") {
                self.font_scale = (fs_val as u32).clamp(100, 140);
            }
            if let Some(ta) = v.get_str("tooltip_align") {
                self.tooltip_align = TooltipAlign::from_str_opt(ta);
            }
            if let Some(ts) = v.get_u64("tooltip_scale_pct") {
                self.tooltip_scale_pct = (ts as u32).clamp(80, 150);
            }
            if let Some(hs) = v.get_u64("hud_scale_pct") {
                self.hud_scale_pct = (hs as u32).clamp(80, 150);
            }
            if let Some(cs) = v.get_bool("capture_safe_mode") {
                self.capture_safe_mode = cs;
            }
            if let Some(em) = v.get_bool("expert_mode") {
                self.expert_mode = em;
            }
            if let Some(tw) = v.get_bool("twink_mode") {
                self.twink_mode = tw;
            }
            if let Some(cl) = v.get_u64("char_level") {
                self.char_level = (cl as u32).clamp(1, 100);
            }
            if let Some(al) = v.get_u64("area_level") {
                self.area_level = (al as u32).clamp(1, 85);
            }
            if let Some(sess) = v.get_str("poesessid") {
                #[cfg(target_os = "windows")]
                {
                    self.poesessid = crate::win32::dpapi_unprotect_string(sess).unwrap_or_default();
                }
                #[cfg(target_os = "linux")]
                {
                    self.poesessid = if sess == "keyring:libsecret" {
                        crate::backend_linux::load_linux_secret("poesessid").unwrap_or_default()
                    } else {
                        String::new()
                    };
                }
                #[cfg(target_os = "macos")]
                {
                    self.poesessid = if sess == "keyring:keychain" {
                        crate::backend_macos::load_macos_keychain_secret("poesessid").unwrap_or_default()
                    } else {
                        String::new()
                    };
                }
                #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
                {
                    let _ = sess;
                    self.poesessid = String::new();
                }
            }
        }
    }

    pub fn save_config(&self) {
        let cfg = JVal::obj(vec![
            ("schema_version", JVal::uint(1)),
            ("lang", JVal::str_v(&self.lang)),
            ("league", JVal::str_v(&self.league)),
            ("active_build", JVal::str_v(&self.active_build)),
            ("hud_density", JVal::str_v(&self.hud_density)),
            ("hud_x", JVal::int(self.hud_x as i64)),
            ("hud_y", JVal::int(self.hud_y as i64)),
            ("high_contrast", JVal::bool_v(self.high_contrast)),
            ("colorblind_mode", JVal::bool_v(self.colorblind_mode)),
            ("font_scale", JVal::uint(self.font_scale as u64)),
            ("tooltip_align", JVal::str_v(self.tooltip_align.as_str())),
            ("tooltip_scale_pct", JVal::uint(self.tooltip_scale_pct as u64)),
            ("hud_scale_pct", JVal::uint(self.hud_scale_pct as u64)),
            ("capture_safe_mode", JVal::bool_v(self.capture_safe_mode)),
            ("expert_mode", JVal::bool_v(self.expert_mode)),
            ("twink_mode", JVal::bool_v(self.twink_mode)),
            ("char_level", JVal::uint(self.char_level as u64)),
            ("area_level", JVal::uint(self.area_level as u64)),
            (
                "poesessid",
                {
                    #[cfg(target_os = "windows")]
                    let protected = crate::win32::dpapi_protect_string(&self.poesessid).unwrap_or_default();
                    #[cfg(target_os = "linux")]
                    let protected = if !self.poesessid.is_empty() && crate::backend_linux::store_linux_secret("poesessid", &self.poesessid).is_ok() {
                        "keyring:libsecret".to_string()
                    } else {
                        String::new()
                    };
                    #[cfg(target_os = "macos")]
                    let protected = if !self.poesessid.is_empty() && crate::backend_macos::store_macos_keychain_secret("poesessid", &self.poesessid).is_ok() {
                        "keyring:keychain".to_string()
                    } else {
                        String::new()
                    };
                    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
                    let protected = String::new();
                    JVal::str_v(&protected)
                },
            ),
        ]);
        let _ = fs::write(&self.config_path, cfg.to_json());
    }

    pub fn set_hud_toast(
        &mut self,
        title: impl Into<String>,
        line2: impl Into<String>,
        line3: impl Into<String>,
        severity: &str,
    ) {
        self.set_hud_card(title, line2, line3, "", severity, false, None);
    }

    pub fn set_hud_card(
        &mut self,
        title: impl Into<String>,
        line2: impl Into<String>,
        line3: impl Into<String>,
        line4: impl Into<String>,
        severity: &str,
        pinned: bool,
        cursor_anchor: Option<(i32, i32)>,
    ) {
        self.hud_cursor_anchor = cursor_anchor;
        self.hud_banner = Some(HudMessage {
            title: title.into(),
            line2: line2.into(),
            line3: line3.into(),
            line4: line4.into(),
            severity: severity.to_string(),
            pinned,
        });
    }

    pub fn merchant_summary(&self) -> JVal {
        let mut rows: Vec<JVal> = Vec::new();
        if let Ok(text) = fs::read_to_string(&self.merchant_path) {
            for line in text.lines() {
                let t = line.trim();
                if !t.is_empty() {
                    rows.push(parse_json(t));
                }
            }
        }
        let total_sales = rows.len();
        let mut total_div = 0.0_f64;
        let mut total_ex = 0.0_f64;
        let div_rate = self.economy.div_in_ex.max(1.0);
        for r in &rows {
            let cur = r.get_str("currency").unwrap_or("exalted").to_lowercase();
            let p = r.get_f64("price").unwrap_or(0.0);
            if cur.contains("div") {
                total_div += p;
            } else {
                total_ex += p;
            }
        }
        let combined = total_div + (total_ex / div_rate);
        let hours = (self.session_start.elapsed().as_secs_f64() / 3600.0).max(0.05);
        rows.reverse();
        let recent: Vec<JVal> = rows.into_iter().take(25).collect();
        JVal::obj(vec![
            ("total_sales", JVal::uint(total_sales as u64)),
            ("total_divine", JVal::num((total_div * 100.0).round() / 100.0)),
            ("total_exalted", JVal::num((total_ex * 100.0).round() / 100.0)),
            ("combined_divine", JVal::num((combined * 100.0).round() / 100.0)),
            ("div_per_hour", JVal::num(((combined / hours) * 100.0).round() / 100.0)),
            ("div_in_ex", JVal::num((div_rate * 10.0).round() / 10.0)),
            ("recent", JVal::arr(recent)),
        ])
    }

    pub fn record_sale(&self, item_name: &str, price: f64, currency: &str) -> JVal {
        let entry = JVal::obj(vec![
            ("item_name", JVal::str_v(item_name.trim())),
            ("price", JVal::num((price * 100.0).round() / 100.0)),
            ("currency", JVal::str_v(currency.trim().to_lowercase())),
            ("league", JVal::str_v(&self.league)),
        ]);
        if let Ok(mut fh) = OpenOptions::new().create(true).append(true).open(&self.merchant_path) {
            let _ = writeln!(fh, "{}", entry.to_json());
        }
        entry
    }

    /// PoE 2 1.0.1 3-way Weapon Set cycling (I -> II -> III -> I).
    pub fn cycle_weapon_set(&mut self) -> u8 {
        self.active_weapon_set = match self.active_weapon_set {
            1 => 2,
            2 => 3,
            _ => 1,
        };
        self.active_weapon_set
    }

    /// Onda M: Optional Omni-Key contextual dispatcher (1 keypress = 1 overlay action, 100% GGG ToS).
    pub fn resolve_omnikey_action(&self, has_copied_item: bool, popover_open: bool) -> &'static str {
        if !self.omni_key_enabled {
            return "disabled";
        }
        if popover_open {
            "dismiss_popover"
        } else if has_copied_item {
            "open_live_popover"
        } else {
            "toggle_command_deck"
        }
    }

    /// Onda S1: Pushes a price-check entry into the local 50-item ring buffer (newest-first).
    pub fn push_price_check_history(&mut self, entry: PriceCheckHistoryEntry) {
        self.price_check_history.insert(0, entry);
        if self.price_check_history.len() > 50 {
            self.price_check_history.truncate(50);
        }
    }

    /// Onda T4: Records a completed map run from Client.txt (zero OCR, zero calibration).
    pub fn record_map_run(&mut self, zone: impl Into<String>, duration_secs: u64, deaths: u32, net_div: f64) {
        self.map_runs.push(MapRunStat {
            zone: zone.into(),
            duration_secs: duration_secs.max(1),
            deaths,
            net_div,
        });
    }

    /// Onda T4: Computes Statlas zero-OCR session metrics: (total_runs, avg_secs, rip_pct, div_per_hour).
    pub fn statlas_summary(&self) -> (usize, f64, f64, f64) {
        let n = self.map_runs.len();
        if n == 0 {
            return (0, 0.0, 0.0, 0.0);
        }
        let total_secs: u64 = self.map_runs.iter().map(|r| r.duration_secs).sum();
        let rip_runs = self.map_runs.iter().filter(|r| r.deaths > 0).count();
        let total_div: f64 = self.map_runs.iter().map(|r| r.net_div).sum();
        let avg_secs = total_secs as f64 / n as f64;
        let rip_pct = (rip_runs as f64 / n as f64) * 100.0;
        let hours = (total_secs as f64 / 3600.0).max(0.001);
        let div_per_hour = total_div / hours;
        (n, avg_secs, rip_pct, div_per_hour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weapon_set_three_way_cycle() {
        let mut st = AppState::new(0);
        st.active_weapon_set = 1;
        assert_eq!(st.cycle_weapon_set(), 2);
        assert_eq!(st.cycle_weapon_set(), 3);
        assert_eq!(st.cycle_weapon_set(), 1);
    }

    #[test]
    fn test_heldout_weapon_set_wraparound() {
        let mut st = AppState::new(0);
        st.active_weapon_set = 3;
        assert_eq!(st.cycle_weapon_set(), 1);
        assert_eq!(st.active_weapon_set, 1);
    }

    #[test]
    fn test_colorblind_mode_maps_to_okabe_ito() {
        let mut st = AppState::new(0);
        st.colorblind_mode = false;
        assert_eq!(st.color_mode(), crate::poe2_theme::ColorMode::Poe2Native);
        st.colorblind_mode = true;
        assert_eq!(st.color_mode(), crate::poe2_theme::ColorMode::ColorblindOkabeIto);
    }

    #[test]
    fn test_onda_m_omnikey_and_radial_polish() {
        let mut st = AppState::new(0);
        assert_eq!(st.resolve_omnikey_action(true, false), "disabled");
        st.omni_key_enabled = true;
        assert_eq!(st.resolve_omnikey_action(false, false), "toggle_command_deck");
        assert_eq!(st.resolve_omnikey_action(true, false), "open_live_popover");
        assert_eq!(st.resolve_omnikey_action(true, true), "dismiss_popover");
        assert_eq!(st.active_regex_preset, "safe_mapping");
    }

    #[test]
    fn test_onda_q_tooltip_align_scales_and_capture_safe() {
        let st = AppState::new(0);
        assert_eq!(st.tooltip_align, TooltipAlign::LeftScannable);
        assert_eq!(st.tooltip_scale_pct, 100);
        assert_eq!(st.hud_scale_pct, 100);
        assert!(st.capture_safe_mode);
        assert_eq!(TooltipAlign::from_str_opt("centered_classic"), TooltipAlign::CenteredClassic);
    }

    #[test]
    fn test_onda_s1_price_check_history_ring_and_t4_statlas() {
        let mut st = AppState::new(0);
        for i in 0..55 {
            st.push_price_check_history(PriceCheckHistoryEntry {
                item_name: format!("Item {}", i),
                median_ex: 10.0 + i as f64,
                currency: "exalted".into(),
                listings: 20,
                verdict: "UPGRADE".into(),
            });
        }
        assert_eq!(st.price_check_history.len(), 50);
        assert_eq!(st.price_check_history[0].item_name, "Item 54");

        st.record_map_run("Savannah T15", 180, 0, 1.5);
        st.record_map_run("Crypt T15", 240, 1, 0.5);
        let (runs, avg_s, rip_pct, div_hr) = st.statlas_summary();
        assert_eq!(runs, 2);
        assert!((avg_s - 210.0).abs() < 0.01);
        assert!((rip_pct - 50.0).abs() < 0.01);
        assert!(div_hr > 15.0);
    }
}
