#![allow(dead_code)]
//! PoE 2 1.0+ Bilingual (EN + PT-BR) Item Parser, Q20 DPS Projector,
//! Slot & Pin-to-Replace Comparator, Affix Tier + Destructive Craft Analyzer,
//! PoB2 Build Upgrade % Scorer, and 1-Click Official Trade2 Deep Link Builder.

use crate::affix_db::{self, ItemCraftingBreakdown};
use crate::json_mini::JVal;
use crate::pob2::BuildProfile;
use crate::poe2;
use std::collections::HashMap;
use std::time::Instant;

/// Onda 3 (#6): Detects Salvage Bench (sockets/quality) or Reforging Bench 3-to-1 candidates
/// so players never vendor Artificer/Quality scraps or stackable Waystones/Runes by accident.
pub fn detect_salvage_or_reforge_tag(item: &ParsedItem) -> Option<&'static str> {
    let cls = item.item_class.to_ascii_lowercase();
    if cls.contains("waystone") || cls.contains("rune") || cls.contains("soul core") {
        return Some("[REFORGE 3:1]");
    }
    if item.rune_sockets > 0 || item.quality >= 5 {
        return Some("[SALVAGE]");
    }
    None
}

#[derive(Debug, Clone)]
pub struct ParsedItem {
    pub name: String,
    pub item_class: String,
    pub shield_subtype: String,
    pub shield_mechanic: String,
    pub rarity: String,
    pub item_level: u32,
    pub quality: u32,
    pub slot: String,
    pub dps: f64,
    pub projected_q20_dps: f64,
    pub life: u32,
    pub armour: u32,
    pub evasion: u32,
    pub energy_shield: u32,
    pub spirit: u32,
    pub total_ele_res: u32,
    pub chaos_res: u32,
    pub movement_speed: u32,
    pub plus_gem_levels: u32,
    pub rune_sockets: u32,
    pub is_corrupted: bool,
    pub is_double_corrupted: bool,
    pub is_desecrated: bool,
    pub is_fractured: bool,
    pub is_sanctified: bool,
    pub is_mirrored: bool,
    pub is_exceptional: bool,
    pub is_runeforged: bool,
    pub is_mutated: bool,
    pub implicit_mods: Vec<String>,
    pub augment_mods: Vec<String>,
    pub explicit_mods: Vec<String>,
    pub fractured_mods: Vec<String>,
    pub bonded_mods: Vec<String>,
    pub veiled_mods: Vec<String>,
    pub desecrated_mods: Vec<String>,
    pub forgemarked_mods: Vec<String>,
    pub mutated_mods: Vec<String>,
    pub socketed_runes_and_cores: Vec<String>,
    pub ground_drop_tier: Option<u8>,
    pub advanced_tiers: Vec<(String, u8)>,
}

/// Onda L3: Explicit separation between Affix Tier (T1 = best rolled mod) and
/// Ground-Drop Tier (T5 = best unidentified/dropped PoE 2 item tier).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierScale {
    AffixTierBestIsT1(u8),
    GroundDropTierBestIsT5(u8),
}

impl TierScale {
    pub fn is_top_tier(self) -> bool {
        match self {
            TierScale::AffixTierBestIsT1(t) => t == 1,
            TierScale::GroundDropTierBestIsT5(t) => t >= 5,
        }
    }

    pub fn badge(self) -> String {
        match self {
            TierScale::AffixTierBestIsT1(t) => format!("Affix T{}", t),
            TierScale::GroundDropTierBestIsT5(t) => format!("Drop Tier {}", t),
        }
    }
}

impl ParsedItem {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("name", JVal::str_v(&self.name)),
            ("item_class", JVal::str_v(&self.item_class)),
            ("rarity", JVal::str_v(&self.rarity)),
            ("item_level", JVal::uint(self.item_level as u64)),
            ("slot", JVal::str_v(&self.slot)),
            ("dps", JVal::num(self.dps)),
            ("projected_q20_dps", JVal::num(self.projected_q20_dps)),
            ("life", JVal::uint(self.life as u64)),
            ("armour", JVal::uint(self.armour as u64)),
            ("evasion", JVal::uint(self.evasion as u64)),
            ("energy_shield", JVal::uint(self.energy_shield as u64)),
            ("spirit", JVal::uint(self.spirit as u64)),
            ("total_ele_res", JVal::uint(self.total_ele_res as u64)),
            ("chaos_res", JVal::uint(self.chaos_res as u64)),
            ("movement_speed", JVal::uint(self.movement_speed as u64)),
            ("plus_gem_levels", JVal::uint(self.plus_gem_levels as u64)),
            ("rune_sockets", JVal::uint(self.rune_sockets as u64)),
            ("shield_subtype", JVal::str_v(&self.shield_subtype)),
            ("shield_mechanic", JVal::str_v(&self.shield_mechanic)),
            ("is_corrupted", JVal::bool_v(self.is_corrupted)),
            ("is_double_corrupted", JVal::bool_v(self.is_double_corrupted)),
            ("is_desecrated", JVal::bool_v(self.is_desecrated)),
            ("is_fractured", JVal::bool_v(self.is_fractured)),
            ("is_sanctified", JVal::bool_v(self.is_sanctified)),
            ("is_mirrored", JVal::bool_v(self.is_mirrored)),
            ("is_exceptional", JVal::bool_v(self.is_exceptional)),
            ("is_runeforged", JVal::bool_v(self.is_runeforged)),
            ("is_mutated", JVal::bool_v(self.is_mutated)),
            ("explicit_mods", JVal::arr(self.explicit_mods.iter().map(|m| JVal::str_v(m)).collect())),
            ("fractured_mods", JVal::arr(self.fractured_mods.iter().map(|m| JVal::str_v(m)).collect())),
            ("forgemarked_mods", JVal::arr(self.forgemarked_mods.iter().map(|m| JVal::str_v(m)).collect())),
            ("bonded_mods", JVal::arr(self.bonded_mods.iter().map(|m| JVal::str_v(m)).collect())),
        ])
    }

    /// Restores a persisted equipped-gear baseline from `equipped_gear.json`.
    pub fn from_jval(v: &JVal) -> Option<Self> {
        let name = v.get_str("name")?.trim().to_string();
        let slot = v.get_str("slot")?.trim().to_string();
        if name.is_empty() || slot.is_empty() {
            return None;
        }
        Some(Self {
            name,
            item_class: v.get_str("item_class").unwrap_or("").to_string(),
            shield_subtype: v.get_str("shield_subtype").unwrap_or("").to_string(),
            shield_mechanic: v.get_str("shield_mechanic").unwrap_or("").to_string(),
            rarity: v.get_str("rarity").unwrap_or("Rare").to_string(),
            item_level: v.get_u64("item_level").unwrap_or(0) as u32,
            quality: v.get_u64("quality").unwrap_or(0) as u32,
            slot,
            dps: v.get_f64("dps").unwrap_or(0.0),
            projected_q20_dps: v.get_f64("projected_q20_dps").unwrap_or(0.0),
            life: v.get_u64("life").unwrap_or(0) as u32,
            armour: v.get_u64("armour").unwrap_or(0) as u32,
            evasion: v.get_u64("evasion").unwrap_or(0) as u32,
            energy_shield: v.get_u64("energy_shield").unwrap_or(0) as u32,
            spirit: v.get_u64("spirit").unwrap_or(0) as u32,
            total_ele_res: v.get_u64("total_ele_res").unwrap_or(0) as u32,
            chaos_res: v.get_u64("chaos_res").unwrap_or(0) as u32,
            movement_speed: v.get_u64("movement_speed").unwrap_or(0) as u32,
            plus_gem_levels: v.get_u64("plus_gem_levels").unwrap_or(0) as u32,
            rune_sockets: v.get_u64("rune_sockets").unwrap_or(0) as u32,
            is_corrupted: v.get_bool("is_corrupted").unwrap_or(false),
            is_double_corrupted: v.get_bool("is_double_corrupted").unwrap_or(false),
            is_desecrated: v.get_bool("is_desecrated").unwrap_or(false),
            is_fractured: v.get_bool("is_fractured").unwrap_or(false),
            is_sanctified: v.get_bool("is_sanctified").unwrap_or(false),
            is_mirrored: v.get_bool("is_mirrored").unwrap_or(false),
            is_exceptional: v.get_bool("is_exceptional").unwrap_or(false),
            is_runeforged: v.get_bool("is_runeforged").unwrap_or(false),
            is_mutated: v.get_bool("is_mutated").unwrap_or(false),
            implicit_mods: Vec::new(),
            augment_mods: Vec::new(),
            explicit_mods: v.get_str_vec("explicit_mods"),
            fractured_mods: v.get_str_vec("fractured_mods"),
            bonded_mods: v.get_str_vec("bonded_mods"),
            veiled_mods: Vec::new(),
            desecrated_mods: Vec::new(),
            forgemarked_mods: v.get_str_vec("forgemarked_mods"),
            mutated_mods: Vec::new(),
            socketed_runes_and_cores: Vec::new(),
            ground_drop_tier: None,
            advanced_tiers: Vec::new(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ItemDecision {
    pub item: ParsedItem,
    pub verdict: String,
    pub symbol: String,
    pub severity: String,
    pub score: f64,
    pub build_upgrade_pct: Option<f64>,
    pub reason: String,
    pub craft_tip: String,
    pub highlights: Vec<String>,
    pub deltas: Vec<String>,
    pub compared_with: String,
    pub trade_url: String,
    pub elapsed_ms: f64,
    pub waystone_scan: Option<poe2::WaystoneScanResult>,
    pub whittling: Option<poe2::WhittlingResult>,
    pub affix_breakdown: Option<ItemCraftingBreakdown>,
}

impl ItemDecision {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("item", self.item.to_jval()),
            ("verdict", JVal::str_v(&self.verdict)),
            ("symbol", JVal::str_v(&self.symbol)),
            ("severity", JVal::str_v(&self.severity)),
            ("score", JVal::num(self.score)),
            (
                "build_upgrade_pct",
                match self.build_upgrade_pct {
                    Some(p) => JVal::num(p),
                    None => JVal::Null,
                },
            ),
            ("reason", JVal::str_v(&self.reason)),
            ("craft_tip", JVal::str_v(&self.craft_tip)),
            ("highlights", JVal::arr(self.highlights.iter().map(|s| JVal::str_v(s)).collect())),
            ("deltas", JVal::arr(self.deltas.iter().map(|s| JVal::str_v(s)).collect())),
            ("compared_with", JVal::str_v(&self.compared_with)),
            ("trade_url", JVal::str_v(&self.trade_url)),
            ("elapsed_ms", JVal::num(self.elapsed_ms)),
            (
                "waystone_scan",
                match &self.waystone_scan {
                    Some(w) => w.to_jval(),
                    None => JVal::Null,
                },
            ),
            (
                "whittling",
                match &self.whittling {
                    Some(w) => w.to_jval(),
                    None => JVal::Null,
                },
            ),
            (
                "affix_breakdown",
                match &self.affix_breakdown {
                    Some(ab) => ab.to_jval(),
                    None => JVal::Null,
                },
            ),
        ])
    }

    /// 4-line Frontier Tactical Strip for the 0% GPU/VRAM Win32 HUD.
    pub fn hud_lines(&self, lang: &str) -> (String, String, String, String) {
        self.hud_lines_with_mode(lang, false)
    }

    /// 4-line Frontier Tactical Strip with optional Okabe-Ito CVD rarity glyph tags
    /// plus unmissable PoE 2 1.0+ Sanctified & Exceptional shields.
    pub fn hud_lines_with_mode(&self, lang: &str, colorblind_mode: bool) -> (String, String, String, String) {
        let ps_badge = match &self.affix_breakdown {
            Some(ab) if !ab.affixes.is_empty() => {
                format!(" [P:{}/3 S:{}/3 · {}/100]", ab.prefixes, ab.suffixes, ab.gear_score_100)
            }
            _ => String::new(),
        };
        let cvd_tag = if colorblind_mode {
            format!("{} ", crate::poe2_theme::rarity_glyph_tag(&self.item.rarity))
        } else {
            String::new()
        };
        let exc_badge = if self.item.is_exceptional { " ★EXC" } else { "" };
        let l1 = format!(
            "{}{} {} · {}{}{}",
            cvd_tag, self.symbol, self.verdict, self.item.name, exc_badge, ps_badge
        );

        let pob_tag = match self.build_upgrade_pct {
            Some(p) if p.abs() >= 0.1 => format!("Score {:+.0}% · ", p),
            _ => String::new(),
        };
        let l2 = if !self.deltas.is_empty() {
            format!("{}vs {}: {}", pob_tag, self.compared_with, self.deltas.join(" · "))
        } else if !self.highlights.is_empty() {
            format!("{}{}", pob_tag, self.highlights.iter().take(4).cloned().collect::<Vec<_>>().join(" · "))
        } else {
            format!("{}{}", pob_tag, self.reason)
        };

        let destructive = self.affix_breakdown.as_ref().and_then(|ab| {
            if lang == "en" {
                ab.destructive_warning_en.clone()
            } else {
                ab.destructive_warning_pt.clone()
            }
        });
        let l3_raw = if self.item.is_sanctified {
            if lang == "en" {
                "⚠ SANCTIFIED: Silent corruption — rolls locked (80–120%), unmodifiable!".to_string()
            } else {
                "⚠ SANCTIFIED: Corrupção silenciosa — rolls travados (80–120%), imodificável!".to_string()
            }
        } else if let Some(warn) = destructive {
            warn
        } else if self.item.is_exceptional {
            if lang == "en" {
                "★ EXCEPTIONAL BASE: Auto-stripped prefix + 3-socket Trade2 guardrail active.".to_string()
            } else {
                "★ BASE EXCEPTIONAL: Prefixo removido + filtro 3-sockets ativo no Trade2.".to_string()
            }
        } else if !self.craft_tip.is_empty() {
            self.craft_tip.clone()
        } else if let Some(ref ab) = self.affix_breakdown {
            if let Some(ref wt) = ab.whittling_target {
                if lang == "en" {
                    format!("Whittling target: T{} {} (iLvl {})", wt.tier, wt.family, wt.min_ilvl)
                } else {
                    format!("Alvo Whittling: T{} {} (iLvl {})", wt.tier, wt.family, wt.min_ilvl)
                }
            } else {
                self.reason.clone()
            }
        } else {
            self.reason.clone()
        };
        let craft_seal = craftability_badge(&self.item, self.affix_breakdown.as_ref(), lang == "en");
        let l3 = if let Some(seal) = craft_seal {
            if l3_raw.starts_with('⚠') || l3_raw.starts_with('★') || l3_raw.contains('⚒') || l3_raw.contains('🔒') {
                l3_raw
            } else {
                format!("{} · {}", seal, l3_raw)
            }
        } else {
            l3_raw
        };

        let l4 = if lang == "en" {
            format!("F2 / Ctrl+D Price · Shift+F2 Pin · F8 Equip · F9 Deck ({:.1}ms)", self.elapsed_ms)
        } else {
            format!("F2 / Ctrl+D Preço · Shift+F2 Fixar · F8 Equipar · F9 Deck ({:.1}ms)", self.elapsed_ms)
        };
        (l1, l2, l3, l4)
    }

    /// Progressive-disclosure HUD formatter adapting automatically from Act 1-3 (Campaign)
    /// -> Act 4-6 (Transition) -> Endgame/Atlas without duplicating PoE 2's native tooltip.
    pub fn hud_lines_for_stage(
        &self,
        lang: &str,
        colorblind_mode: bool,
        current_act: u8,
        expert_mode: bool,
    ) -> (String, String, String, String) {
        if self.waystone_scan.is_some() {
            return self.hud_lines_with_mode(lang, colorblind_mode);
        }
        let stage = detect_progression_stage(current_act, self.item.item_level, expert_mode);
        if stage == ProgressionStage::Endgame {
            return self.hud_lines_with_mode(lang, colorblind_mode);
        }

        let cvd_tag = if colorblind_mode {
            format!("{} ", crate::poe2_theme::rarity_glyph_tag(&self.item.rarity))
        } else {
            String::new()
        };
        let exc_badge = if self.item.is_exceptional { " ★EXC" } else { "" };
        let act_tag = if stage == ProgressionStage::MidCampaign {
            if lang == "en" {
                format!(" [Act {}]", current_act.clamp(4, 6))
            } else {
                format!(" [Ato {}]", current_act.clamp(4, 6))
            }
        } else {
            String::new()
        };
        let l1 = format!(
            "{}{}{} · {}{}{}",
            cvd_tag, self.symbol, format!(" {}", self.verdict), self.item.name, exc_badge, act_tag
        );

        let pob_tag = match self.build_upgrade_pct {
            Some(p) if p.abs() >= 0.1 => format!("Score {:+.0}% · ", p),
            _ => String::new(),
        };
        let l2 = if !self.deltas.is_empty() {
            format!("{}vs {}: {}", pob_tag, self.compared_with, self.deltas.join(" · "))
        } else if !self.highlights.is_empty() {
            format!("{}{}", pob_tag, self.highlights.iter().take(3).cloned().collect::<Vec<_>>().join(" · "))
        } else {
            format!("{}{}", pob_tag, self.reason)
        };

        let bench_tag = detect_salvage_or_reforge_tag(&self.item);
        let craft_seal = craftability_badge(&self.item, self.affix_breakdown.as_ref(), lang == "en");
        let l3_raw = match stage {
            ProgressionStage::EarlyCampaign => {
                if let Some(tag) = bench_tag {
                    if lang == "en" {
                        format!("{} — Salvage at Renly's Bench instead of vendoring.", tag)
                    } else {
                        format!("{} — Salve na Bancada do Renly em vez de vender por Gold.", tag)
                    }
                } else if self.item.dps > 0.0 && self.item.projected_q20_dps > self.item.dps + 5.0 {
                    if lang == "en" {
                        format!("Quality 20% Whetstones raise DPS to {:.1}.", self.item.projected_q20_dps)
                    } else {
                        format!("Whetstone 20% Quality sobe o DPS para {:.1}.", self.item.projected_q20_dps)
                    }
                } else {
                    self.reason.clone()
                }
            }
            ProgressionStage::MidCampaign => {
                let pen = -(current_act.clamp(4, 6) as i32 - 1) * 10;
                if let Some(tag) = bench_tag {
                    if lang == "en" {
                        format!("{} · Act {} res penalty {}% (save Divine/Vaal for maps).", tag, current_act.clamp(4, 6), pen)
                    } else {
                        format!("{} · Penalidade Ato {}: {}% Res (guarde Divine/Vaal p/ mapas).", tag, current_act.clamp(4, 6), pen)
                    }
                } else if self.item.total_ele_res >= 25 || self.item.chaos_res >= 12 {
                    if lang == "en" {
                        format!("Helps offset Act {} {}% ele res penalty + Chaos spike.", current_act.clamp(4, 6), pen)
                    } else {
                        format!("Ajuda contra penalidade de {}% Ele Res do Ato {} + pico Chaos.", pen, current_act.clamp(4, 6))
                    }
                } else {
                    self.reason.clone()
                }
            }
            ProgressionStage::Endgame => self.reason.clone(),
        };
        let l3 = if let Some(seal) = craft_seal {
            if l3_raw.starts_with('⚠') || l3_raw.contains('⚒') || l3_raw.contains('🔒') {
                l3_raw
            } else {
                format!("{} · {}", seal, l3_raw)
            }
        } else {
            l3_raw
        };

        let l4 = if lang == "en" {
            format!("F2 Price · F8 Equip · F9 Deck ({:.1}ms)", self.elapsed_ms)
        } else {
            format!("F2 Preço · F8 Equipar · F9 Deck ({:.1}ms)", self.elapsed_ms)
        };
        (l1, l2, l3, l4)
    }
}

/// Automatic player progression stage inferred from Client.txt Act + Item Level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressionStage {
    EarlyCampaign,
    MidCampaign,
    Endgame,
}

pub fn detect_progression_stage(current_act: u8, item_level: u32, expert_mode: bool) -> ProgressionStage {
    if expert_mode || current_act >= 6 || item_level >= 65 {
        ProgressionStage::Endgame
    } else if current_act >= 4 || item_level >= 40 {
        ProgressionStage::MidCampaign
    } else {
        ProgressionStage::EarlyCampaign
    }
}

/// Extracts the top 1-2 price-driving modifiers on an item for Trade2 F2 attribution.
pub fn top_price_driver_summary(item: &ParsedItem, max_drivers: usize) -> Option<String> {
    let mut drivers: Vec<String> = Vec::new();
    if item.projected_q20_dps >= 220.0 {
        drivers.push(format!("Q20 DPS {:.0}", item.projected_q20_dps));
    }
    if item.movement_speed >= 20 {
        drivers.push(format!("+{}% MS", item.movement_speed));
    }
    if item.spirit >= 25 {
        drivers.push(format!("+{} Spirit", item.spirit));
    }
    if item.life >= 65 {
        drivers.push(format!("+{} Life", item.life));
    }
    if item.energy_shield >= 120 {
        drivers.push(format!("{} ES", item.energy_shield));
    }
    if item.total_ele_res >= 55 {
        drivers.push(format!("+{}% EleRes", item.total_ele_res));
    }
    if item.chaos_res >= 18 {
        drivers.push(format!("+{}% ChaosRes", item.chaos_res));
    }
    for m in &item.explicit_mods {
        if drivers.len() >= max_drivers {
            break;
        }
        let low = m.to_ascii_lowercase();
        if low.contains("level of all") || low.contains("critical hit") || low.contains("attack speed") || low.contains("cast speed") {
            let short = if m.chars().count() > 28 {
                format!("{}…", m.chars().take(27).collect::<String>())
            } else {
                m.clone()
            };
            drivers.push(short);
        }
    }
    drivers.truncate(max_drivers);
    if drivers.is_empty() {
        None
    } else {
        Some(drivers.join(" · "))
    }
}

/// Strips the PoE 2 1.0+ "Exceptional " / "Excepcional " prefix from an item base name
/// so Trade2 `type` queries match real listings instead of returning 0 results.
pub fn strip_exceptional_prefix(base: &str) -> String {
    let trimmed = base.trim();
    let low = trimmed.to_ascii_lowercase();
    if low.starts_with("exceptional ") {
        trimmed["exceptional ".len()..].trim().to_string()
    } else if low.starts_with("excepcional ") {
        trimmed["excepcional ".len()..].trim().to_string()
    } else {
        trimmed.to_string()
    }
}

fn first_number(line: &str) -> f64 {
    let mut buf = String::new();
    let mut started = false;
    let chars: Vec<char> = line.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if ch.is_ascii_digit() || (ch == '.' && started) {
            buf.push(ch);
            started = true;
        } else if ch == ',' && started && chars.get(i + 1).map(|c| c.is_ascii_digit()).unwrap_or(false) {
            continue;
        } else if started {
            break;
        }
    }
    buf.parse::<f64>().unwrap_or(0.0)
}

fn parse_range_avg(line: &str) -> f64 {
    let cleaned = line.replace(',', "");
    let nums: Vec<f64> = cleaned
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    if nums.len() >= 2 {
        (nums[0] + nums[1]) * 0.5
    } else if nums.len() == 1 {
        nums[0]
    } else {
        0.0
    }
}

pub fn infer_shield_subtype(item_class: &str) -> String {
    let low = item_class.to_lowercase();
    if low.contains("targe") {
        "Targe".to_string()
    } else if low.contains("tower shield") || low.contains("escudo torre") {
        "Tower Shield".to_string()
    } else if low.contains("crest shield") || low.contains("escudo brasão") || low.contains("escudo brasao") {
        "Crest Shield".to_string()
    } else if low.contains("buckler") || low.contains("broquel") {
        "Buckler".to_string()
    } else if low.contains("shield") || low.contains("escudo") {
        "Shield".to_string()
    } else {
        String::new()
    }
}

/// PoE 2 1.0.1 Shield mechanic split: Bucklers & Targes grant Parry (3–4 phys per 5 AR/EV),
/// whereas Tower Shields, Crest Shields, and generic Shields grant Raise Shield.
pub fn infer_shield_mechanic(shield_subtype: &str) -> String {
    match shield_subtype {
        "Buckler" | "Targe" => "Parry".to_string(),
        "Tower Shield" | "Crest Shield" | "Shield" => "Raise Shield".to_string(),
        _ => String::new(),
    }
}

fn parse_advanced_tier_line(line: &str) -> Option<(String, u8)> {
    if !line.starts_with('{') {
        return None;
    }
    let low = line.to_lowercase();
    let idx = low.find("tier:").or_else(|| low.find("tier "))?;
    let after = &low[idx + 5..];
    let tier_num = first_number(after) as u8;
    if tier_num == 0 {
        return None;
    }
    let mod_name = line
        .split('"')
        .nth(1)
        .map(|s| s.to_string())
        .unwrap_or_else(|| line.trim_matches(|c| c == '{' || c == '}' || c == ' ').to_string());
    Some((mod_name, tier_num))
}

fn infer_slot(item_class: &str) -> String {
    let low = item_class.to_lowercase();
    if low.contains("bow")
        || low.contains("crossbow")
        || low.contains("staff")
        || low.contains("wand")
        || low.contains("mace")
        || low.contains("axe")
        || low.contains("sword")
        || low.contains("dagger")
        || low.contains("spear")
        || low.contains("flail")
        || low.contains("quarterstaff")
        || low.contains("sceptre")
        || low.contains("arco")
        || low.contains("besta")
        || low.contains("cajado")
        || low.contains("varinha")
        || low.contains("maça")
        || low.contains("machado")
        || low.contains("espada")
        || low.contains("adaga")
        || low.contains("lança")
        || low.contains("mangual")
        || low.contains("cetro")
    {
        "weapon".to_string()
    } else if low.contains("shield")
        || low.contains("targe")
        || low.contains("buckler")
        || low.contains("focus")
        || low.contains("quiver")
        || low.contains("escudo")
        || low.contains("foco")
        || low.contains("aljava")
    {
        "offhand".to_string()
    } else if low.contains("helmet") || low.contains("elmo") {
        "helmet".to_string()
    } else if low.contains("body armour") || low.contains("peitoral") || low.contains("armadura") {
        "body".to_string()
    } else if low.contains("glove") || low.contains("luva") {
        "gloves".to_string()
    } else if low.contains("boot") || low.contains("bota") {
        "boots".to_string()
    } else if low.contains("amulet") || low.contains("amuleto") {
        "amulet".to_string()
    } else if low.contains("ring") || low.contains("anéis") || low.contains("anel") {
        "ring".to_string()
    } else if low.contains("belt") || low.contains("cinto") {
        "belt".to_string()
    } else if low.contains("waystone") || low.contains("tablet") || low.contains("pedra de caminho") || low.contains("tabuleta") {
        "waystone".to_string()
    } else if low.contains("jewel") || low.contains("joia") {
        "jewel".to_string()
    } else if low.contains("charm") || low.contains("flask") || low.contains("frasco") {
        "charm".to_string()
    } else {
        "other".to_string()
    }
}

fn normalize_rarity(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "raro" | "rare" => "Rare".to_string(),
        "único" | "unico" | "unique" => "Unique".to_string(),
        "mágico" | "magico" | "magic" => "Magic".to_string(),
        "moeda" | "currency" => "Currency".to_string(),
        "gema" | "gem" => "Gem".to_string(),
        "normal" => "Normal".to_string(),
        other => {
            if other.is_empty() {
                "Normal".to_string()
            } else {
                raw.trim().to_string()
            }
        }
    }
}

const MAX_ITEM_CLIPBOARD_BYTES: usize = 65_536;

pub fn parse_poe2_item(raw: &str) -> Option<ParsedItem> {
    if raw.len() > MAX_ITEM_CLIPBOARD_BYTES {
        return None;
    }
    let clean_raw = raw.replace("\r\n", "\n");
    if !clean_raw.contains("Rarity:")
        && !clean_raw.contains("Item Class:")
        && !clean_raw.contains("Raridade:")
        && !clean_raw.contains("Classe do Item:")
    {
        return None;
    }

    let mut item_class = String::from("Unknown");
    let mut rarity = String::from("Normal");
    let mut name_lines: Vec<String> = Vec::new();
    let mut item_level: u32 = 1;
    let mut quality: f64 = 0.0;
    let mut aps: f64 = 1.25;
    let mut phys_avg: f64 = 0.0;
    let mut ele_avg: f64 = 0.0;
    let mut life: u32 = 0;
    let mut armour: u32 = 0;
    let mut evasion: u32 = 0;
    let mut energy_shield: u32 = 0;
    let mut spirit: u32 = 0;
    let mut total_ele_res: u32 = 0;
    let mut chaos_res: u32 = 0;
    let mut movement_speed: u32 = 0;
    let mut plus_gem_levels: u32 = 0;
    let mut rune_sockets: u32 = 0;
    let mut is_corrupted = false;
    let mut is_double_corrupted = false;
    let mut is_desecrated = false;
    let mut is_fractured = false;
    let mut is_sanctified = false;
    let mut is_mirrored = false;
    let mut is_exceptional = false;
    let mut is_runeforged = false;
    let mut is_mutated = false;
    let mut implicit_mods = Vec::new();
    let mut augment_mods = Vec::new();
    let mut explicit_mods = Vec::new();
    let mut fractured_mods = Vec::new();
    let mut bonded_mods = Vec::new();
    let mut veiled_mods = Vec::new();
    let mut desecrated_mods = Vec::new();
    let mut forgemarked_mods = Vec::new();
    let mut mutated_mods = Vec::new();
    let mut socketed_runes_and_cores = Vec::new();
    let mut ground_drop_tier: Option<u8> = None;
    let mut advanced_tiers = Vec::new();

    let sections: Vec<&str> = clean_raw.split("--------").collect();
    if let Some(header) = sections.first() {
        for line in header.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
            if let Some(rest) = line.strip_prefix("Item Class:").or_else(|| line.strip_prefix("Classe do Item:")) {
                item_class = rest.trim().to_string();
            } else if let Some(rest) = line.strip_prefix("Rarity:").or_else(|| line.strip_prefix("Raridade:")) {
                rarity = normalize_rarity(rest);
            } else {
                let low_h = line.to_lowercase();
                if low_h.contains("runeforged") || low_h.contains("forjado em runa") {
                    is_runeforged = true;
                }
                // Onda L3: Detect Ground-Drop Tier (Tier 1..5, where T5 = best) on non-Waystone items
                if !low_h.contains("waystone") && !low_h.contains("pedra de caminho") {
                    for t in 1u8..=5u8 {
                        if low_h.contains(&format!("(tier {})", t)) || low_h.contains(&format!("(grau {})", t)) {
                            ground_drop_tier = Some(t);
                        }
                    }
                }
                if low_h.contains("exceptional") || low_h.contains("excepcional") {
                    is_exceptional = true;
                }
                name_lines.push(line.to_string());
            }
        }
    }

    for sec in sections.iter().skip(1) {
        for line in sec.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
            if let Some(adv) = parse_advanced_tier_line(line) {
                advanced_tiers.push(adv);
                continue;
            }
            let low = line.to_lowercase();
            if low == "double corrupted" || low == "duplamente corrompido" || low == "double-corrupted" {
                is_corrupted = true;
                is_double_corrupted = true;
                continue;
            }
            if low == "corrupted" || low == "corrompido" {
                is_corrupted = true;
                continue;
            }
            if low == "mutated" || low == "mutado" {
                is_mutated = true;
                continue;
            }
            if low == "sanctified" || low == "santificado" {
                is_sanctified = true;
                continue;
            }
            if low == "mirrored" || low == "espelhado" {
                is_mirrored = true;
                continue;
            }
            if low == "exceptional" || low == "excepcional" {
                is_exceptional = true;
                continue;
            }
            if low == "runeforged" || low == "forjado em runa" {
                is_runeforged = true;
                continue;
            }
            if low.contains("(mutated)") || low.contains("(mutado)") {
                is_mutated = true;
                mutated_mods.push(line.to_string());
            }
            if low.contains("(desecrated)") || low.contains("desecrated") || low.contains("profanado") {
                is_desecrated = true;
                desecrated_mods.push(line.to_string());
            }
            if low.contains("(bonded)") || low.contains("(vinculado)") {
                bonded_mods.push(line.to_string());
            }
            if low.contains("(veiled)") || low.contains("(velado)") {
                veiled_mods.push(line.to_string());
            }
            if low.contains("(forgemarked)") || low.contains("(marcado pela forja)") {
                forgemarked_mods.push(line.to_string());
            }
            if low.contains("(fractured)") || low.contains("(fraturado)") {
                is_fractured = true;
                fractured_mods.push(line.to_string());
            }
            let is_implicit = low.contains("(implicit)") || low.contains("(implícito)");
            let is_augment = low.contains("(rune)")
                || low.contains("(soul core)")
                || low.contains("(augment)")
                || low.contains("(runa)")
                || low.contains("(núcleo de alma)")
                || low.contains("soul core of ");
            if is_implicit {
                implicit_mods.push(line.to_string());
            } else if is_augment {
                augment_mods.push(line.to_string());
                socketed_runes_and_cores.push(line.to_string());
            }

            if let Some(rest) = line.strip_prefix("Item Level:").or_else(|| line.strip_prefix("Nível do Item:")) {
                item_level = rest.trim().parse::<u32>().unwrap_or(1);
            } else if low.starts_with("quality:") || low.starts_with("qualidade:") {
                quality = first_number(line);
                if quality > 20.0 {
                    is_exceptional = true;
                }
            } else if low.starts_with("sockets:") || low.starts_with("encaixes:") {
                let after = line.split_once(':').map(|(_, r)| r).unwrap_or("");
                let count = after
                    .split(|c: char| c.is_whitespace() || c == '-')
                    .filter(|tok| !tok.is_empty())
                    .count();
                if count > 0 {
                    rune_sockets = rune_sockets.max(count as u32);
                }
            } else if low.starts_with("attacks per second:") || low.starts_with("ataques por segundo:") {
                let v = first_number(line);
                if v > 0.1 {
                    aps = v;
                }
            } else if low.starts_with("physical damage:") || low.starts_with("dano físico:") {
                phys_avg = parse_range_avg(line);
            } else if low.starts_with("elemental damage:") || low.starts_with("dano elemental:") {
                ele_avg = parse_range_avg(line);
            } else if low.starts_with("armour:") || low.starts_with("armadura:") {
                armour += first_number(line) as u32;
            } else if low.starts_with("evasion rating:") || low.starts_with("evasão:") || low.starts_with("evasao:") {
                evasion += first_number(line) as u32;
            } else if low.starts_with("energy shield:") || low.starts_with("escudo de energia:") {
                energy_shield += first_number(line) as u32;
            } else if low.contains("to maximum life") || low.contains("de vida máxima") {
                life += first_number(line) as u32;
            } else if low.contains("to maximum energy shield") || low.contains("de escudo de energia máximo") {
                energy_shield += first_number(line) as u32;
            } else if low.contains("to spirit") || low.contains("de espírito") {
                spirit += first_number(line) as u32;
            } else if low.contains("to all elemental resistances") || low.contains("todas as resistências elementais") {
                total_ele_res += (first_number(line) as u32) * 3;
            } else if low.contains("fire resistance")
                || low.contains("cold resistance")
                || low.contains("lightning resistance")
                || low.contains("resistência a fogo")
                || low.contains("resistência a gelo")
                || low.contains("resistência a raio")
            {
                total_ele_res += first_number(line) as u32;
            } else if low.contains("chaos resistance") || low.contains("resistência a caos") {
                chaos_res += first_number(line) as u32;
            } else if low.contains("increased movement speed") || low.contains("velocidade de movimento") {
                movement_speed += first_number(line) as u32;
            } else if (low.contains("to level of all") && low.contains("skill"))
                || (low.contains("para o nível de todas") && low.contains("habilidade"))
            {
                plus_gem_levels += first_number(line) as u32;
            }

            if !is_implicit
                && !is_augment
                && !low.starts_with("item level:")
                && !low.starts_with("nível do item:")
                && !low.starts_with("requirements:")
                && !low.starts_with("requisitos:")
                && !low.starts_with("level:")
                && !low.starts_with("nível:")
                && !low.starts_with("str:")
                && !low.starts_with("dex:")
                && !low.starts_with("int:")
                && !low.starts_with("quality:")
                && !low.starts_with("qualidade:")
                && !low.starts_with("sockets:")
                && !low.starts_with("encaixes:")
                && !low.starts_with("armour:")
                && !low.starts_with("armadura:")
                && !low.starts_with("evasion rating:")
                && !low.starts_with("evasão:")
                && !low.starts_with("energy shield:")
                && !low.starts_with("escudo de energia:")
                && !low.starts_with("physical damage:")
                && !low.starts_with("dano físico:")
                && !low.starts_with("elemental damage:")
                && !low.starts_with("dano elemental:")
                && !low.starts_with("attacks per second:")
                && !low.starts_with("ataques por segundo:")
                && !low.starts_with("critical hit chance:")
                && !low.starts_with("chance de acerto crítico:")
                && !low.starts_with("waystone tier:")
                && !low.starts_with("tier da pedra de caminho:")
            {
                explicit_mods.push(line.to_string());
            }
        }
    }

    let dps = ((phys_avg + ele_avg) * aps * 10.0).round() / 10.0;
    let q_factor = if quality < 20.0 && phys_avg > 0.0 {
        (1.20 / (1.0 + quality / 100.0)).max(1.0)
    } else {
        1.0
    };
    let projected_q20_dps = (((phys_avg * q_factor) + ele_avg) * aps * 10.0).round() / 10.0;
    let name = if name_lines.is_empty() {
        item_class.clone()
    } else {
        name_lines.join(" · ")
    };
    let shield_subtype = infer_shield_subtype(&item_class);
    let shield_mechanic = infer_shield_mechanic(&shield_subtype);

    Some(ParsedItem {
        slot: infer_slot(&item_class),
        name,
        item_class,
        shield_subtype,
        shield_mechanic,
        rarity,
        item_level,
        quality: quality as u32,
        dps,
        projected_q20_dps,
        life,
        armour,
        evasion,
        energy_shield,
        spirit,
        total_ele_res,
        chaos_res,
        movement_speed,
        plus_gem_levels,
        rune_sockets,
        is_corrupted,
        is_double_corrupted,
        is_desecrated,
        is_fractured,
        is_sanctified,
        is_mirrored,
        is_exceptional,
        is_runeforged,
        is_mutated,
        implicit_mods,
        augment_mods,
        explicit_mods,
        fractured_mods,
        bonded_mods,
        veiled_mods,
        desecrated_mods,
        forgemarked_mods,
        mutated_mods,
        socketed_runes_and_cores,
        ground_drop_tier,
        advanced_tiers,
    })
}

pub fn is_same_item_snapshot(a: &ParsedItem, b: &ParsedItem) -> bool {
    a.name == b.name
        && a.life == b.life
        && a.energy_shield == b.energy_shield
        && a.armour == b.armour
        && a.evasion == b.evasion
        && a.total_ele_res == b.total_ele_res
        && (a.dps - b.dps).abs() < 0.1
}

/// Concise craftability seal for gear tooltips (Normal/Magic base, Rare open P/S, Full, or Locked).
pub fn craftability_badge(
    item: &ParsedItem,
    ab: Option<&affix_db::ItemCraftingBreakdown>,
    is_en: bool,
) -> Option<String> {
    if item.rarity == "Unique" {
        return None;
    }
    if item.is_corrupted {
        return Some("🔒 CORRUPTED".to_string());
    }
    if item.is_sanctified {
        return Some("🔒 SANCTIFIED".to_string());
    }
    if item.rarity == "Normal" || item.rarity == "Magic" {
        return Some(if is_en { "⚒ CRAFT BASE".to_string() } else { "⚒ BASE CRAFT".to_string() });
    }
    if let Some(a) = ab {
        if a.open_prefixes > 0 || a.open_suffixes > 0 {
            return Some(format!("⚒ CRAFT {}P/{}S", a.open_prefixes, a.open_suffixes));
        }
        return Some("⚒ FULL 6/6".to_string());
    }
    None
}

fn score_item(it: &ParsedItem, profile: Option<&BuildProfile>) -> f64 {
    if let Some(p) = profile {
        return p.score_for_build(it);
    }
    let raw = (it.projected_q20_dps * 0.45)
        + (it.life as f64 * 0.85)
        + (it.energy_shield as f64 * 0.35)
        + (it.spirit as f64 * 2.6)
        + (it.total_ele_res as f64 * 1.1)
        + (it.chaos_res as f64 * 1.8)
        + (it.movement_speed as f64 * 3.2)
        + (it.plus_gem_levels as f64 * 45.0);
    (raw * 10.0).round() / 10.0
}

pub fn evaluate_item(
    raw: &str,
    equipped: &HashMap<String, ParsedItem>,
    pinned: Option<&ParsedItem>,
    league: &str,
    lang: &str,
    profile: Option<&BuildProfile>,
) -> Option<ItemDecision> {
    let t0 = Instant::now();
    let item = parse_poe2_item(raw)?;
    let encoded_lg = league.replace(' ', "%20");
    let trade_url = format!("https://www.pathofexile.com/trade2/search/poe2/{}", encoded_lg);

    // Special fast-path for Waystones & Precursor Tablets!
    let ws = poe2::scan_waystone_or_tablet(raw);
    if ws.is_waystone_or_tablet || item.slot == "waystone" {
        let mut highlights = Vec::new();
        if ws.tier > 0 {
            highlights.push(format!("Tier {}", ws.tier));
        }
        for b in &ws.brick_mods {
            highlights.push(format!("{} {}", b.symbol, if lang == "en" { &b.label_en } else { &b.label_pt }));
        }
        for w in &ws.warn_mods {
            highlights.push(format!("{} {}", w.symbol, if lang == "en" { &w.label_en } else { &w.label_pt }));
        }
        let reason = if lang == "en" { ws.summary_en.clone() } else { ws.summary_pt.clone() };
        let sev = match ws.verdict.as_str() {
            "BRICK" => "brick",
            "WARN" => "warn",
            _ => "upgrade",
        };
        let elapsed_ms = (t0.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
        return Some(ItemDecision {
            item,
            verdict: ws.verdict.clone(),
            symbol: ws.symbol.clone(),
            severity: sev.to_string(),
            score: if ws.verdict == "SAFE" { 100.0 } else if ws.verdict == "WARN" { 55.0 } else { 0.0 },
            build_upgrade_pct: None,
            reason,
            craft_tip: if lang == "en" {
                "Press F11 to copy Safe Waystone Regex to Stash.".to_string()
            } else {
                "Aperte F11 para copiar o Regex de Waystone Seguro no Baú.".to_string()
            },
            highlights,
            deltas: Vec::new(),
            compared_with: String::new(),
            trade_url,
            elapsed_ms,
            waystone_scan: Some(ws),
            whittling: None,
            affix_breakdown: None,
        });
    }

    let score = score_item(&item, profile);
    let affix_breakdown = Some(affix_db::analyze_item_affixes(&item));

    let mut highlights = Vec::new();
    if item.dps > 0.0 {
        highlights.push(format!("DPS {:.1} (Qual. 20%: {:.1})", item.dps, item.projected_q20_dps));
    }
    if item.plus_gem_levels > 0 {
        highlights.push(format!("+{} Gem Lvl", item.plus_gem_levels));
    }
    if item.life > 0 {
        highlights.push(format!("+{} Life", item.life));
    }
    if item.energy_shield > 0 {
        highlights.push(format!("+{} ES", item.energy_shield));
    }
    if item.spirit > 0 {
        highlights.push(format!("+{} Spirit", item.spirit));
    }
    if item.total_ele_res > 0 {
        highlights.push(format!("+{}% Ele Res", item.total_ele_res));
    }
    if item.chaos_res > 0 {
        highlights.push(format!("+{}% Chaos", item.chaos_res));
    }
    if item.movement_speed > 0 {
        highlights.push(format!("+{}% MS", item.movement_speed));
    }
    if item.is_sanctified {
        highlights.push("⚠ SANCTIFIED".to_string());
    }
    if item.is_exceptional {
        highlights.push("★ EXCEPTIONAL".to_string());
    }
    if !item.augment_mods.is_empty() {
        highlights.push(format!("+{} Augments", item.augment_mods.len()));
    }
    if item.is_corrupted {
        highlights.push("Corrupted".to_string());
    }
    if item.is_fractured {
        highlights.push("Fractured".to_string());
    }
    if item.is_desecrated {
        highlights.push("Desecrated".to_string());
    }

    // Non-gear items (Uncut Gems, Flasks, Charms, Currency, Runes, Soul Cores, Omens)
    // must NEVER be scored as gear with "Low stats for current tier".
    let cls_low = item.item_class.to_ascii_lowercase();
    let name_low = item.name.to_ascii_lowercase();
    let is_gem = cls_low.contains("gem") || cls_low.contains("gema") || name_low.contains("uncut") || name_low.contains("gema");
    let is_flask_or_charm = cls_low.contains("flask") || cls_low.contains("frasco") || cls_low.contains("charm") || cls_low.contains("amuleto de");
    let is_currency_or_aug = cls_low.contains("currency") || cls_low.contains("moeda") || cls_low.contains("rune") || cls_low.contains("soul core") || cls_low.contains("omen") || cls_low.contains("essence") || cls_low.contains("socketable");
    let is_non_gear = is_gem || is_flask_or_charm || is_currency_or_aug;

    let is_en = lang == "en";
    if !is_non_gear {
        if let Some(badge) = craftability_badge(&item, affix_breakdown.as_ref(), is_en) {
            highlights.push(badge);
        }
    }

    // Build weapon/offhand compatibility check (fires when a real build profile is active)
    let build_compat_warn = if !is_non_gear {
        profile.and_then(|p| p.check_weapon_compatibility(&item, is_en))
    } else {
        None
    };
    if let Some(ref w) = build_compat_warn {
        highlights.insert(0, w.clone());
    }

    // Compare against Pinned item (F5) if same slot, otherwise against Equipped slot (with dual-ring support)
    let mut ring_slot_label = String::new();
    let ref_item = if is_non_gear {
        None
    } else if let Some(p) = pinned.filter(|p| p.slot == item.slot && p.name != item.name) {
        Some(p)
    } else if item.slot == "ring" {
        let r1 = equipped.get("ring_1");
        let r2 = equipped.get("ring_2");
        if r1.map(|r| is_same_item_snapshot(r, &item)).unwrap_or(false) {
            ring_slot_label = if is_en { " (Ring 1)".to_string() } else { " (Anel 1)".to_string() };
            r1
        } else if r2.map(|r| is_same_item_snapshot(r, &item)).unwrap_or(false) {
            ring_slot_label = if is_en { " (Ring 2)".to_string() } else { " (Anel 2)".to_string() };
            r2
        } else {
            match (r1, r2) {
                (Some(a), Some(b)) => {
                    if score_item(a, profile) <= score_item(b, profile) {
                        ring_slot_label = if is_en { " (Ring 1)".to_string() } else { " (Anel 1)".to_string() };
                        Some(a)
                    } else {
                        ring_slot_label = if is_en { " (Ring 2)".to_string() } else { " (Anel 2)".to_string() };
                        Some(b)
                    }
                }
                (Some(a), None) => {
                    ring_slot_label = if is_en { " (Ring 1)".to_string() } else { " (Anel 1)".to_string() };
                    Some(a)
                }
                (None, Some(b)) => {
                    ring_slot_label = if is_en { " (Ring 2)".to_string() } else { " (Anel 2)".to_string() };
                    Some(b)
                }
                (None, None) => equipped.get("ring"),
            }
        }
    } else {
        equipped.get(&item.slot)
    };

    let mut deltas = Vec::new();
    let mut compared_with = String::new();
    let mut build_upgrade_pct = None;
    let (mut verdict, mut symbol, mut severity, mut reason) = if is_gem {
        (
            if is_en { "SKILL / SUPPORT GEM".to_string() } else { "GEMA DE SKILL".to_string() },
            "◆".to_string(),
            "info".to_string(),
            if is_en {
                "Right-click to engrave or level a skill. Press F2 to check Trade2 price.".to_string()
            } else {
                "Clique direito para gravar ou evoluir uma skill. Aperte F2 para checar preço no Trade2.".to_string()
            },
        )
    } else if is_flask_or_charm {
        (
            if is_en { "UTILITY FLASK / CHARM".to_string() } else { "FRASCO / CHARM".to_string() },
            "◆".to_string(),
            "info".to_string(),
            if is_en {
                "Keep flasks matched to your current Act level. Press F2 for Trade2 price.".to_string()
            } else {
                "Mantenha frascos atualizados para o nível do seu Ato. Aperte F2 para preço no Trade2.".to_string()
            },
        )
    } else if is_currency_or_aug {
        (
            if is_en { "CURRENCY / AUGMENT".to_string() } else { "MOEDA / RUNE".to_string() },
            "◆".to_string(),
            "trade".to_string(),
            if is_en {
                "Crafting or socket resource — press F2 for live Trade2 market price.".to_string()
            } else {
                "Recurso de crafting ou socket — aperte F2 para ver preço ao vivo no Trade2.".to_string()
            },
        )
    } else if let Some(eq) = ref_item {
        let is_same_equipped = is_same_item_snapshot(&item, eq);
        if is_same_equipped {
            (
                if is_en {
                    format!("EQUIPPED{}", ring_slot_label)
                } else {
                    format!("EQUIPADO{}", ring_slot_label)
                },
                "✓".to_string(),
                "info".to_string(),
                if is_en {
                    "Currently equipped in this slot (used as baseline for comparisons).".to_string()
                } else {
                    "Item equipado atualmente neste slot (usado como referência nas comparações).".to_string()
                },
            )
        } else {
        compared_with = format!("{}{}", eq.name, ring_slot_label);
        let eq_score = score_item(eq, profile);
        if let Some(p) = profile {
            build_upgrade_pct = Some(p.upgrade_pct_vs(&item, eq));
            let bd = p.estimate_build_delta(&item, eq, -60);
            if bd.ehp_delta_pct.abs() >= 0.5 {
                deltas.push(format!("EHP {:+.1}%", bd.ehp_delta_pct));
            }
        } else if eq_score > 1.0 {
            build_upgrade_pct = Some((((score - eq_score) / eq_score) * 1000.0).round() / 10.0);
        }
        if item.dps > 0.0 || eq.dps > 0.0 {
            deltas.push(format!("DPS {:+.1}", item.projected_q20_dps - eq.projected_q20_dps));
        }
        if item.energy_shield != eq.energy_shield {
            deltas.push(format!("ES {:+}", item.energy_shield as i64 - eq.energy_shield as i64));
        }
        if item.armour != eq.armour {
            deltas.push(format!("AR {:+}", item.armour as i64 - eq.armour as i64));
        }
        if item.evasion != eq.evasion {
            deltas.push(format!("EV {:+}", item.evasion as i64 - eq.evasion as i64));
        }
        if item.life != eq.life {
            deltas.push(format!("Life {:+}", item.life as i64 - eq.life as i64));
        }
        if item.spirit != eq.spirit {
            deltas.push(format!("Spirit {:+}", item.spirit as i64 - eq.spirit as i64));
        }
        if item.total_ele_res != eq.total_ele_res {
            deltas.push(format!("EleRes {:+}%", item.total_ele_res as i64 - eq.total_ele_res as i64));
        }
        if item.movement_speed != eq.movement_speed {
            deltas.push(format!("MS {:+}%", item.movement_speed as i64 - eq.movement_speed as i64));
        }
        if score > eq_score + 8.0 {
            (
                "UPGRADE".to_string(),
                "★".to_string(),
                "upgrade".to_string(),
                if is_en {
                    format!("Beats {}{} by +{:.1} pts.", eq.name, ring_slot_label, score - eq_score)
                } else {
                    format!("Supera {}{} em +{:.1} pts.", eq.name, ring_slot_label, score - eq_score)
                },
            )
        } else if score >= 140.0 {
            (
                "TRADE".to_string(),
                "◆".to_string(),
                "trade".to_string(),
                if is_en {
                    "Strong market value even if not replacing equipped slot.".to_string()
                } else {
                    "Bom valor de mercado mesmo sem superar o slot equipado.".to_string()
                },
            )
        } else {
            (
                "SALVAGE / GOLD".to_string(),
                "▼".to_string(),
                "salvage".to_string(),
                if is_en {
                    format!("Below reference ({}{}).", eq.name, ring_slot_label)
                } else {
                    format!("Abaixo da referência ({}{}).", eq.name, ring_slot_label)
                },
            )
        }
        }
    } else if score >= 165.0 {
        (
            "UPGRADE / KEEPER".to_string(),
            "★".to_string(),
            "upgrade".to_string(),
            if is_en {
                "Strong PoE 2 1.0 stat combination.".to_string()
            } else {
                "Combinação forte de stats para PoE 2 1.0.".to_string()
            },
        )
    } else if score >= 95.0 {
        (
            "TRADE / USEFUL".to_string(),
            "◆".to_string(),
            "trade".to_string(),
            if is_en {
                "Useful stats — worth checking Trade2.".to_string()
            } else {
                "Stats úteis — vale checar preço no Trade2.".to_string()
            },
        )
    } else {
        (
            "DISENCHANT / GOLD".to_string(),
            "▼".to_string(),
            "gold".to_string(),
            if is_en {
                "Low stats for current tier.".to_string()
            } else {
                "Stats baixos para o tier atual.".to_string()
            },
        )
    };

    if let Some(ref w) = build_compat_warn {
        if severity == "upgrade" {
            verdict = if is_en { "TRADE / OFF-BUILD".to_string() } else { "TRADE / OUTRA BUILD".to_string() };
            symbol = "◆".to_string();
            severity = "trade".to_string();
        }
        reason = w.clone();
    }

    let whittling = if !item.is_corrupted && item.rarity == "Rare" && !item.explicit_mods.is_empty() {
        Some(poe2::analyze_omen_of_whittling(
            &item.explicit_mods,
            &item.fractured_mods,
            item.item_level,
        ))
    } else {
        None
    };

    let craft_tip = if item.is_corrupted {
        if lang == "en" {
            "Corrupted item — cannot be crafted further.".to_string()
        } else {
            "Item Corrupted — não aceita crafting adicional.".to_string()
        }
    } else if item.rarity == "Unique" {
        String::new()
    } else if item.dps > 0.0 && item.projected_q20_dps > item.dps + 5.0 {
        if lang == "en" {
            format!("20% Quality Whetstones raise DPS to {:.1}.", item.projected_q20_dps)
        } else {
            format!("Whetstone até 20% Quality sobe o DPS para {:.1}.", item.projected_q20_dps)
        }
    } else if let Some(ref ab) = affix_breakdown {
        if ab.open_prefixes > 0 || ab.open_suffixes > 0 {
            if lang == "en" {
                format!(
                    "Open slots: {}P / {}S — ready for Exalted Orb or Omen.",
                    ab.open_prefixes, ab.open_suffixes
                )
            } else {
                format!(
                    "Espaços abertos: {}P / {}S — pronto para Exalted Orb ou Omen.",
                    ab.open_prefixes, ab.open_suffixes
                )
            }
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let elapsed_ms = (t0.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;

    Some(ItemDecision {
        item,
        verdict,
        symbol,
        severity,
        score,
        build_upgrade_pct,
        reason,
        craft_tip,
        highlights,
        deltas,
        compared_with,
        trade_url,
        elapsed_ms,
        waystone_scan: None,
        whittling,
        affix_breakdown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_poe2_weapon_and_computes_q20_dps_and_affixes() {
        let sample = "Item Class: Crossbows\nRarity: Rare\nStorm Bolter\nDyad Crossbow\n--------\nPhysical Damage: 80-140\nElemental Damage: 40-80\nAttacks per Second: 1.60\n--------\nItem Level: 81\n--------\n+92 to maximum Life\n+36% to Lightning Resistance\n";
        let dec = evaluate_item(sample, &HashMap::new(), None, "Conquerors of Wraeclast", "pt", None).unwrap();
        assert_eq!(dec.item.slot, "weapon");
        assert!(dec.item.dps > 250.0);
        assert!(dec.item.projected_q20_dps > dec.item.dps);
        assert!(dec.elapsed_ms < 50.0);
        assert!(dec.whittling.is_some());
        assert!(dec.affix_breakdown.is_some());
    }

    #[test]
    fn parses_ptbr_poe2_client_item_text() {
        let pt_item = "Classe do Item: Botas\nRaridade: Raro\nPassos do Vento\nGrevas\n--------\nNível do Item: 82\n--------\n+118 de Vida máxima\n+35% de Velocidade de Movimento\n+42% de Resistência a Fogo (fraturado)\nCorrompido\n";
        let parsed = parse_poe2_item(pt_item).unwrap();
        assert_eq!(parsed.slot, "boots");
        assert_eq!(parsed.rarity, "Rare");
        assert_eq!(parsed.life, 118);
        assert_eq!(parsed.movement_speed, 35);
        assert_eq!(parsed.total_ele_res, 42);
        assert!(parsed.is_fractured);
        assert!(parsed.is_corrupted);
    }

    #[test]
    fn evaluates_waystone_as_brick_with_symbol() {
        let ws = "Item Class: Waystones\nRarity: Rare\nDread Passage\nWaystone (Tier 15)\n--------\nWaystone Tier: 15\n--------\nPlayers cannot Regenerate Life, Mana or Energy Shield\n";
        let dec = evaluate_item(ws, &HashMap::new(), None, "Standard", "en", None).unwrap();
        assert_eq!(dec.verdict, "BRICK");
        assert_eq!(dec.symbol, "▲");
        assert!(dec.waystone_scan.is_some());
    }

    #[test]
    fn pin_to_replace_computes_deltas_and_pob2_upgrade_pct() {
        let old_item = parse_poe2_item("Item Class: Boots\nRarity: Rare\nOld Steps\nGreaves\n--------\nItem Level: 60\n--------\n+50 to maximum Life\n+15% increased Movement Speed\n").unwrap();
        let new_raw = "Item Class: Boots\nRarity: Rare\nWind Runners\nGreaves\n--------\nItem Level: 82\n--------\n+95 to maximum Life\n+35% increased Movement Speed\n+35% to Fire Resistance\n";
        let prof = BuildProfile::default_deadeye();
        let dec = evaluate_item(new_raw, &HashMap::new(), Some(&old_item), "Standard", "pt", Some(&prof)).unwrap();
        assert_eq!(dec.verdict, "UPGRADE");
        assert_eq!(dec.compared_with, old_item.name);
        assert!(dec.deltas.iter().any(|d| d.contains("MS +20%")));
        assert!(dec.build_upgrade_pct.unwrap_or(0.0) > 20.0);
    }

    #[test]
    fn test_poe2_101_split_shield_classes_parsed() {
        let t = parse_poe2_item("Item Class: Targes\nRarity: Rare\nIron Wall\nPelted Targe\n--------\nItem Level: 80\n").unwrap();
        let tw = parse_poe2_item("Item Class: Tower Shields\nRarity: Rare\nBastion\nStone Tower Shield\n--------\nItem Level: 80\n").unwrap();
        let cr = parse_poe2_item("Item Class: Crest Shields\nRarity: Rare\nAegis\nOmen Crest Shield\n--------\nItem Level: 80\n").unwrap();
        assert_eq!(t.shield_subtype, "Targe");
        assert_eq!(tw.shield_subtype, "Tower Shield");
        assert_eq!(cr.shield_subtype, "Crest Shield");
    }

    #[test]
    fn test_poe2_101_sanctified_exceptional_runeforged_flags() {
        let raw = "Item Class: Crossbows\nRarity: Unique\nRuneforged Gale\nExceptional Bombard Crossbow\n--------\nQuality: +26%\nItem Level: 82\n--------\nSanctified\n";
        let item = parse_poe2_item(raw).unwrap();
        assert!(item.is_sanctified);
        assert!(item.is_exceptional);
        assert!(item.is_runeforged);
        assert_eq!(item.quality, 26);
    }

    #[test]
    fn test_poe2_101_bonded_veiled_desecrated_mod_tags() {
        let raw = "Item Class: Rings\nRarity: Rare\nChaos Band\nAmethyst Ring\n--------\nItem Level: 82\n--------\n+40 to Spirit (bonded)\n+30% to Chaos Resistance (veiled)\n+90 to maximum Life (desecrated)\n+15% to Fire Resistance (forgemarked)\n";
        let item = parse_poe2_item(raw).unwrap();
        assert_eq!(item.bonded_mods.len(), 1);
        assert_eq!(item.veiled_mods.len(), 1);
        assert_eq!(item.desecrated_mods.len(), 1);
        assert_eq!(item.forgemarked_mods.len(), 1);
    }

    #[test]
    fn test_poe2_101_thousands_separator_stats() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nTitan Plate\nExpert Plate\n--------\nArmour: 2,450\nEvasion Rating: 1,120\nItem Level: 82\n";
        let item = parse_poe2_item(raw).unwrap();
        assert_eq!(item.armour, 2450);
        assert_eq!(item.evasion, 1120);
    }

    #[test]
    fn test_poe2_101_rune_and_soul_core_augment_separation() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Jacket\n--------\nItem Level: 82\n--------\n+12% to Lightning Resistance (rune)\n+15 to Spirit (soul core)\n+105 to maximum Life\n";
        let item = parse_poe2_item(raw).unwrap();
        assert_eq!(item.augment_mods.len(), 2);
        assert_eq!(item.explicit_mods.len(), 1);
        assert!(item.explicit_mods[0].contains("maximum Life"));
    }

    #[test]
    fn test_poe2_101_advanced_mod_tiers_and_ilvl82() {
        let raw = "Item Class: Crossbows\nRarity: Rare\nApex Bolter\nExpert Bombard Crossbow\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Tyrannical\" (Tier: 1) — Damage, Physical }\n170% increased Physical Damage\n{ Suffix Modifier \"of Celebration\" (Tier: 1) — Attack, Speed }\n25% increased Attack Speed\n";
        let item = parse_poe2_item(raw).unwrap();
        assert_eq!(item.item_level, 82);
        assert_eq!(item.advanced_tiers.len(), 2);
        assert_eq!(item.advanced_tiers[0], ("Tyrannical".to_string(), 1));
    }

    #[test]
    fn test_heldout_crest_shield_and_targe_categories() {
        let c = parse_poe2_item("Item Class: Crest Shields\nRarity: Rare\nHoly Crest\nCrest Shield\n--------\nItem Level: 81\n").unwrap();
        let t = parse_poe2_item("Item Class: Targes\nRarity: Rare\nSwift Targe\nBarbed Targe\n--------\nItem Level: 81\n").unwrap();
        assert_eq!(c.shield_subtype, "Crest Shield");
        assert_eq!(t.shield_subtype, "Targe");
    }

    #[test]
    fn test_heldout_exceptional_quality_item_flag() {
        let item = parse_poe2_item("Item Class: Helmets\nRarity: Rare\nCrown\nExpert Mask\n--------\nQuality: +28%\nItem Level: 82\n").unwrap();
        assert!(item.is_exceptional);
        assert_eq!(item.quality, 28);
    }

    #[test]
    fn test_heldout_desecrated_and_bonded_mixed_mods() {
        let item = parse_poe2_item("Item Class: Amulets\nRarity: Rare\nMixed Torc\nSolar Amulet\n--------\nItem Level: 82\n--------\n+35 to Spirit (bonded)\n+80 to maximum Life (desecrated)\n").unwrap();
        assert_eq!(item.bonded_mods.len(), 1);
        assert_eq!(item.desecrated_mods.len(), 1);
        assert!(item.is_desecrated);
    }

    #[test]
    fn test_heldout_thousands_separator_energy_shield() {
        let item = parse_poe2_item("Item Class: Body Armours\nRarity: Rare\nAether Robe\nExpert Hexer's Robe\n--------\nEnergy Shield: 1,245\nItem Level: 82\n").unwrap();
        assert_eq!(item.energy_shield, 1245);
    }

    #[test]
    fn test_heldout_advanced_mod_t1_extraction() {
        let item = parse_poe2_item("Item Class: Boots\nRarity: Rare\nSwift Greaves\nExpert Greaves\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Hellion's\" (Tier: 1) — Speed }\n35% increased Movement Speed\n").unwrap();
        assert_eq!(item.advanced_tiers[0].1, 1);
        assert_eq!(item.advanced_tiers[0].0, "Hellion's");
    }

    #[test]
    fn test_sanctified_and_exceptional_shields_in_hud_lines() {
        assert_eq!(strip_exceptional_prefix("Exceptional Dualstring Bow"), "Dualstring Bow");
        assert_eq!(strip_exceptional_prefix("Excepcional Arco Longo"), "Arco Longo");
        let raw_sanc = "Item Class: Amulets\nRarity: Unique\nAstramentis\nStellar Amulet\n--------\nItem Level: 82\n--------\nSanctified\n";
        let dec = evaluate_item(raw_sanc, &HashMap::new(), None, "Standard", "pt", None).unwrap();
        let (l1, _, l3, _) = dec.hud_lines_with_mode("pt", true);
        assert!(l1.starts_with("[U] "), "colorblind mode must prefix rarity glyph: {}", l1);
        assert!(l3.contains("SANCTIFIED"), "must surface unmissable Sanctified shield: {}", l3);
    }

    #[test]
    fn test_poe2_101_double_corrupted_mutated_forgemarked_and_shield_mechanics() {
        let buckler = parse_poe2_item(
            "Item Class: Bucklers\nRarity: Rare\nVaal Buckler\nIron Buckler\n--------\nItem Level: 82\n--------\n+18% to Chaos Resistance (forgemarked)\n+40 to maximum Life (mutated)\n--------\nDouble Corrupted\n",
        )
        .unwrap();
        assert_eq!(buckler.shield_subtype, "Buckler");
        assert_eq!(buckler.shield_mechanic, "Parry");
        assert!(buckler.is_corrupted);
        assert!(buckler.is_double_corrupted);
        assert!(buckler.is_mutated);
        assert_eq!(buckler.forgemarked_mods.len(), 1);

        let tower = parse_poe2_item(
            "Item Class: Tower Shields\nRarity: Rare\nIron Wall\nExpert Tower Shield\n--------\nItem Level: 82\n",
        )
        .unwrap();
        assert_eq!(tower.shield_subtype, "Tower Shield");
        assert_eq!(tower.shield_mechanic, "Raise Shield");
        let jv = buckler.to_jval().to_json();
        assert!(jv.contains("\"is_double_corrupted\":true"));
        assert!(jv.contains("\"is_mutated\":true"));
        assert!(jv.contains("\"shield_mechanic\":\"Parry\""));
    }

    #[test]
    fn test_onda_l_patch05_advanced_parser() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nAbyssal Carapace\nExpert Plate\n--------\nSockets: S S\nItem Level: 82\n--------\n+12% to Fire Resistance (rune)\n+15 to Spirit (soul core)\n+120 to maximum Life (fractured)\n+28% to Chaos Resistance (desecrated)\n+18% increased Armour (mutated)\n";
        let item = parse_poe2_item(raw).unwrap();
        assert!(item.is_fractured && item.fractured_mods.len() == 1);
        assert!(item.is_desecrated && item.desecrated_mods.len() == 1);
        assert!(item.is_mutated && item.mutated_mods.len() == 1);
        assert_eq!(item.socketed_runes_and_cores.len(), 2);
    }

    #[test]
    fn test_onda_l_affix_tier_vs_ground_drop_tier() {
        // Ground-Drop Tier: T5 is BEST; Affix Tier: T1 is BEST (never conflated!)
        let drop_raw = "Item Class: Gloves\nRarity: Rare\nExpert Jewelled Gloves (Tier 5)\n--------\nItem Level: 82\n--------\nUnidentified\n";
        let dropped = parse_poe2_item(drop_raw).unwrap();
        assert_eq!(dropped.ground_drop_tier, Some(5));
        let drop_scale = TierScale::GroundDropTierBestIsT5(dropped.ground_drop_tier.unwrap());
        assert!(drop_scale.is_top_tier());
        assert!(!TierScale::GroundDropTierBestIsT5(1).is_top_tier());

        let affix_t1 = TierScale::AffixTierBestIsT1(1);
        let affix_t5 = TierScale::AffixTierBestIsT1(5);
        assert!(affix_t1.is_top_tier());
        assert!(!affix_t5.is_top_tier());
        assert_ne!(affix_t1.badge(), drop_scale.badge());
    }

    #[test]
    fn test_unique_item_never_suggests_open_slots_or_exalt() {
        let raw = "Item Class: Helmets\nRarity: Unique\nCrown of Thorns\nTwig Circlet\n--------\nEnergy Shield: 25\nItem Level: 4\n--------\n+100 to maximum Energy Shield\n";
        let dec = evaluate_item(raw, &HashMap::new(), None, "Standard", "en", None).unwrap();
        assert_eq!(dec.item.rarity, "Unique");
        assert!(
            dec.craft_tip.is_empty(),
            "Unique items must never suggest open prefix/suffix Exalted Orb crafting: {}",
            dec.craft_tip
        );
    }

    #[test]
    fn test_progressive_disclosure_and_price_drivers_and_es_delta() {
        assert_eq!(detect_progression_stage(1, 4, false), ProgressionStage::EarlyCampaign);
        assert_eq!(detect_progression_stage(4, 48, false), ProgressionStage::MidCampaign);
        assert_eq!(detect_progression_stage(6, 70, false), ProgressionStage::Endgame);
        assert_eq!(detect_progression_stage(1, 4, true), ProgressionStage::Endgame);

        let eq_raw = "Item Class: Helmets\nRarity: Magic\nTwig Circlet\n--------\nEnergy Shield: 20\nItem Level: 4\n--------\n+15 to maximum Life\n";
        let eq_item = parse_poe2_item(eq_raw).unwrap();
        let mut equipped = HashMap::new();
        equipped.insert(eq_item.slot.clone(), eq_item);

        let cand_raw = "Item Class: Helmets\nRarity: Rare\nViper Crown\nTwig Circlet\n--------\nEnergy Shield: 55\nItem Level: 6\n--------\n+30 to maximum Life\n+18% to Fire Resistance\n";
        let dec = evaluate_item(cand_raw, &equipped, None, "Standard", "pt", None).unwrap();
        let (_, l2, l3, _) = dec.hud_lines_for_stage("pt", false, 1, false);
        assert!(!l2.contains("[P:"), "EarlyCampaign should hide P/S affix brackets: {l2}");
        assert!(!l3.contains("Whittling") && !l3.contains("Fracturing"), "EarlyCampaign should hide endgame crafting jargon: {l3}");
        assert!(l2.contains("ES +35") || l3.contains("ES +35"), "Concrete ES delta should be visible: l2={l2} | l3={l3}");

        let boots_raw = "Item Class: Boots\nRarity: Rare\nDread Stride\nExpert Feathered Sandals\n--------\nEnergy Shield: 140\nItem Level: 82\n--------\n35% increased Movement Speed\n+112 to maximum Life\n+42% to Fire Resistance\n+38% to Cold Resistance\n";
        let boots = parse_poe2_item(boots_raw).unwrap();
        let drivers = top_price_driver_summary(&boots, 2).unwrap_or_default();
        assert!(drivers.contains("MS"), "Expected MS in price drivers: {drivers}");
        assert!(drivers.contains("Life"), "Expected Life in price drivers: {drivers}");
        assert_eq!(drivers.matches(" · ").count(), 1, "Should cap to 2 drivers: {drivers}");

        // Uncut Skill Gem must NEVER be rated "Low stats for current tier"
        let gem_raw = "Item Class: Skill Gems\nRarity: Gem\nUncut Skill Gem (Level 2)\n--------\nLevel: 2\n";
        let gem_dec = evaluate_item(gem_raw, &HashMap::new(), None, "Standard", "pt", None).unwrap();
        assert_eq!(gem_dec.verdict, "GEMA DE SKILL");
        assert!(!gem_dec.reason.contains("Stats baixos"));

        // Hovering an already-equipped item must say EQUIPADO instead of SALVAGE / GOLD
        let eq_self = evaluate_item(eq_raw, &equipped, None, "Standard", "pt", None).unwrap();
        assert_eq!(eq_self.verdict, "EQUIPADO");

        // Campaign zone guide must return rich guidance for The Grelwood
        let grel = crate::poe2::lookup_campaign_zone_guide("The Grelwood", 1, 0, false);
        assert!(grel.objective.contains("Tree of Souls"), "Expected Tree of Souls in Grelwood guide: {}", grel.objective);
    }

    #[test]
    fn test_sprint1_and_sprint2_dual_rings_craft_compat_and_log_parser() {
        // 1. Dual rings: ring_1 (weak) and ring_2 (strong) -> candidate compares against weaker ring_1
        let r1_raw = "Item Class: Rings\nRarity: Rare\nIron Loop\nIron Ring\n--------\nItem Level: 12\n--------\n+15 to maximum Life\n";
        let r2_raw = "Item Class: Rings\nRarity: Rare\nSolar Band\nRuby Ring\n--------\nItem Level: 60\n--------\n+85 to maximum Life\n+40% to Fire Resistance\n+35% to Cold Resistance\n";
        let cand_raw = "Item Class: Rings\nRarity: Rare\nViper Knot\nSapphire Ring\n--------\nItem Level: 45\n--------\n+55 to maximum Life\n+30% to Cold Resistance\n";
        let r1 = parse_poe2_item(r1_raw).unwrap();
        let r2 = parse_poe2_item(r2_raw).unwrap();
        let mut equipped = HashMap::new();
        equipped.insert("ring_1".to_string(), r1);
        equipped.insert("ring_2".to_string(), r2);

        let self_r2 = evaluate_item(r2_raw, &equipped, None, "Standard", "pt", None).unwrap();
        assert_eq!(self_r2.verdict, "EQUIPADO (Anel 2)");
        let cand_dec = evaluate_item(cand_raw, &equipped, None, "Standard", "pt", None).unwrap();
        assert!(cand_dec.compared_with.contains("Anel 1"), "Should compare against weaker Ring 1: {}", cand_dec.compared_with);
        assert_eq!(cand_dec.verdict, "UPGRADE");
        assert!(cand_dec.highlights.iter().any(|h| h.contains("⚒ CRAFT")), "Expected craftability badge: {:?}", cand_dec.highlights);

        // 2. Build weapon compatibility (active Mercenary/Crossbow build vs Bow)
        let mut merc = BuildProfile::from_preset_or_text("Tactician Mercenary Crossbow");
        merc.source = "poe2-buildplanner-auto".to_string();
        let bow_raw = "Item Class: Bows\nRarity: Rare\nTempest Wing\nExpert Dualstring Bow\n--------\nPhysical Damage: 120-240\nAttacks per Second: 1.50\n--------\nItem Level: 80\n--------\n+90 to maximum Life\n";
        let bow_dec = evaluate_item(bow_raw, &HashMap::new(), None, "Standard", "pt", Some(&merc)).unwrap();
        assert!(bow_dec.reason.contains("Fora da sua build"), "Expected off-build warning: {}", bow_dec.reason);
        assert_ne!(bow_dec.severity, "upgrade", "Off-build weapon must not be rated upgrade");

        // 3. Client.txt level-up (EN & PT) and AreaLevel parser
        let en_lvl = "2026/12/30 18:10:00 12345 [INFO Client 1] : Kaelen (Mercenary) is now level 42";
        match crate::poe2::parse_client_log_line(en_lvl) {
            Some(crate::poe2::LogEvent::PlayerLevelUp { name, class_name, level }) => {
                assert_eq!(name, "Kaelen");
                assert_eq!(class_name, "Mercenary");
                assert_eq!(level, 42);
            }
            other => panic!("Expected PlayerLevelUp, got {:?}", other),
        }
        let pt_lvl = "2026/12/30 18:10:00 12345 [INFO Client 1] : Lyra (Sorceress) agora está no nível 18";
        match crate::poe2::parse_client_log_line(pt_lvl) {
            Some(crate::poe2::LogEvent::PlayerLevelUp { name, class_name, level }) => {
                assert_eq!(name, "Lyra");
                assert_eq!(class_name, "Sorceress");
                assert_eq!(level, 18);
            }
            other => panic!("Expected PT PlayerLevelUp, got {:?}", other),
        }
        let area_line = "2026/12/30 18:11:00 12345 [DEBUG Client 1] Generating level 78 area \"MapOasis\"";
        match crate::poe2::parse_client_log_line(area_line) {
            Some(crate::poe2::LogEvent::AreaLevel(78)) => {}
            other => panic!("Expected AreaLevel(78), got {:?}", other),
        }

        // 4. Sprint 3: ParsedItem::to_jval -> from_jval persistence round-trip
        let r2_orig = parse_poe2_item(r2_raw).unwrap();
        let jv = r2_orig.to_jval();
        let restored = ParsedItem::from_jval(&jv).expect("from_jval should restore ring");
        assert_eq!(restored.name, r2_orig.name);
        assert_eq!(restored.slot, "ring");
        assert_eq!(restored.life, 85);
        assert_eq!(restored.total_ele_res, 75);
    }
}
