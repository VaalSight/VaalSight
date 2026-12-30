#![allow(dead_code)]
//! PoE 2 1.0+ Engines: Waystone/Tablet Danger Scanner, Omen of Whittling Helper,
//! 50/250-char Negated Regex Builder, Loot Filter 1.0 Auditor, and Passive Client.txt Tailer.

use crate::json_mini::JVal;
#[cfg(target_os = "windows")]
use crate::win32;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DangerModHit {
    pub id: String,
    pub severity: String,
    pub symbol: String,
    pub label_pt: String,
    pub label_en: String,
}

impl DangerModHit {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("id", JVal::str_v(&self.id)),
            ("severity", JVal::str_v(&self.severity)),
            ("symbol", JVal::str_v(&self.symbol)),
            ("label_pt", JVal::str_v(&self.label_pt)),
            ("label_en", JVal::str_v(&self.label_en)),
        ])
    }
}

#[derive(Debug, Clone)]
pub struct WaystoneScanResult {
    pub is_waystone_or_tablet: bool,
    pub tier: u32,
    pub verdict: String,
    pub symbol: String,
    pub brick_mods: Vec<DangerModHit>,
    pub warn_mods: Vec<DangerModHit>,
    pub summary_pt: String,
    pub summary_en: String,
}

impl WaystoneScanResult {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("is_waystone_or_tablet", JVal::bool_v(self.is_waystone_or_tablet)),
            ("tier", JVal::uint(self.tier as u64)),
            ("verdict", JVal::str_v(&self.verdict)),
            ("symbol", JVal::str_v(&self.symbol)),
            ("brick_mods", JVal::arr(self.brick_mods.iter().map(|m| m.to_jval()).collect())),
            ("warn_mods", JVal::arr(self.warn_mods.iter().map(|m| m.to_jval()).collect())),
            ("summary_pt", JVal::str_v(&self.summary_pt)),
            ("summary_en", JVal::str_v(&self.summary_en)),
        ])
    }
}

#[derive(Debug, Clone)]
pub struct WhittlingResult {
    pub has_target: bool,
    pub target_mod: Option<String>,
    pub estimated_ilvl: u32,
    pub note_pt: String,
    pub note_en: String,
}

impl WhittlingResult {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("has_target", JVal::bool_v(self.has_target)),
            (
                "target_mod",
                match &self.target_mod {
                    Some(s) => JVal::str_v(s),
                    None => JVal::Null,
                },
            ),
            ("estimated_ilvl", JVal::uint(self.estimated_ilvl as u64)),
            ("note_pt", JVal::str_v(&self.note_pt)),
            ("note_en", JVal::str_v(&self.note_en)),
        ])
    }
}

struct DangerRule {
    id: &'static str,
    severity: &'static str,
    symbol: &'static str,
    label_pt: &'static str,
    label_en: &'static str,
    needles: &'static [&'static str],
    regex_token: &'static str,
}

const DANGER_RULES: &[DangerRule] = &[
    DangerRule {
        id: "no_regen",
        severity: "BRICK",
        symbol: "▲",
        label_pt: "Sem Regeneração (Life/Mana/ES)",
        label_en: "Cannot Regenerate Life/Mana/ES",
        needles: &["cannot regenerate", "players cannot regen"],
        regex_token: "cannot regen",
    },
    DangerRule {
        id: "less_recovery",
        severity: "BRICK",
        symbol: "▲",
        label_pt: "Menos Recuperação de Vida/ES",
        label_en: "Less Recovery Rate of Life/ES",
        needles: &["less recovery rate"],
        regex_token: "less recovery",
    },
    DangerRule {
        id: "minus_max_res",
        severity: "BRICK",
        symbol: "▲",
        label_pt: "-% Resistência Elemental Máxima",
        label_en: "-% Maximum Player Resistances",
        needles: &["maximum player resistances"],
        regex_token: "maximum player",
    },
    DangerRule {
        id: "ele_pen",
        severity: "BRICK",
        symbol: "▲",
        label_pt: "Monstros Penetram Resistências",
        label_en: "Monsters Penetrate Elemental Resistances",
        needles: &["penetrate", "elemental resistances"],
        regex_token: "penetrates",
    },
    DangerRule {
        id: "no_leech",
        severity: "BRICK",
        symbol: "▲",
        label_pt: "Sem Leech de Vida/Mana",
        label_en: "Monsters Cannot Be Leeched From",
        needles: &["cannot be leeched", "cannot leech"],
        regex_token: "leeched",
    },
    DangerRule {
        id: "crit_multi",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Crítico / Dano Crítico de Monstros",
        label_en: "Monster Critical Hit Chance / Bonus",
        needles: &["increased critical hit chance", "extra damage from critical"],
        regex_token: "critical",
    },
    DangerRule {
        id: "temporal_chains",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Temporal Chains (Lentidão)",
        label_en: "Cursed with Temporal Chains",
        needles: &["temporal chains"],
        regex_token: "temporal chains",
    },
    DangerRule {
        id: "burning_ground",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Chão Flamejante (Burning Ground)",
        label_en: "Patches of Burning Ground",
        needles: &["burning ground"],
        regex_token: "burning ground",
    },
    DangerRule {
        id: "chilled_ground",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Chão Congelado (Chilled Ground)",
        label_en: "Patches of Chilled Ground",
        needles: &["chilled ground"],
        regex_token: "chilled ground",
    },
    DangerRule {
        id: "shocked_ground",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Chão Eletrificado (Shocked Ground)",
        label_en: "Patches of Shocked Ground",
        needles: &["shocked ground"],
        regex_token: "shocked ground",
    },
    DangerRule {
        id: "extra_chaos",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Dano Extra de Chaos",
        label_en: "Monsters Gain % as Extra Chaos",
        needles: &["extra chaos damage"],
        regex_token: "extra chaos",
    },
    DangerRule {
        id: "monster_speed",
        severity: "WARN",
        symbol: "◆",
        label_pt: "Monstros Muito Rápidos (Attack/Cast/MS)",
        label_en: "Increased Monster Attack/Cast/Move Speed",
        needles: &["increased monster movement speed", "increased monster attack and cast speed"],
        regex_token: "monster movement",
    },
];

pub fn danger_rules_json() -> JVal {
    let items: Vec<JVal> = DANGER_RULES
        .iter()
        .map(|r| {
            JVal::obj(vec![
                ("id", JVal::str_v(r.id)),
                ("severity", JVal::str_v(r.severity)),
                ("symbol", JVal::str_v(r.symbol)),
                ("label_pt", JVal::str_v(r.label_pt)),
                ("label_en", JVal::str_v(r.label_en)),
                ("regex_token", JVal::str_v(r.regex_token)),
            ])
        })
        .collect();
    JVal::obj(vec![("rules", JVal::arr(items))])
}

pub fn scan_waystone_or_tablet(raw: &str) -> WaystoneScanResult {
    let low = raw.to_lowercase();
    let is_ws = low.contains("waystone")
        || low.contains("precursor tablet")
        || (low.contains("tablet") && low.contains("area contains"));

    let mut tier: u32 = 0;
    for line in low.lines() {
        if let Some(rest) = line.trim().strip_prefix("waystone tier:") {
            if let Ok(t) = rest.trim().parse::<u32>() {
                tier = t;
            }
        }
    }

    let mut bricks = Vec::new();
    let mut warns = Vec::new();

    for rule in DANGER_RULES {
        let matched = if rule.id == "ele_pen" {
            low.contains("penetrate") && low.contains("elemental")
        } else {
            rule.needles.iter().any(|n| low.contains(n))
        };
        if matched {
            let hit = DangerModHit {
                id: rule.id.to_string(),
                severity: rule.severity.to_string(),
                symbol: rule.symbol.to_string(),
                label_pt: rule.label_pt.to_string(),
                label_en: rule.label_en.to_string(),
            };
            if rule.severity == "BRICK" {
                bricks.push(hit);
            } else {
                warns.push(hit);
            }
        }
    }

    let (verdict, symbol, summary_pt, summary_en) = if !bricks.is_empty() {
        (
            "BRICK".to_string(),
            "▲".to_string(),
            format!("{} mod(s) LETAL(IS) detectado(s) — evite ou rerrole!", bricks.len()),
            format!("{} BRICK mod(s) detected — avoid or reroll!", bricks.len()),
        )
    } else if !warns.is_empty() {
        (
            "WARN".to_string(),
            "◆".to_string(),
            format!("{} mod(s) de ATENÇÃO — jogável com cuidado.", warns.len()),
            format!("{} WARNING mod(s) — playable with caution.", warns.len()),
        )
    } else {
        (
            "SAFE".to_string(),
            "✓".to_string(),
            "Seguro para rodar — nenhum mod letal detectado.".to_string(),
            "Safe to run — no lethal mods detected.".to_string(),
        )
    };

    WaystoneScanResult {
        is_waystone_or_tablet: is_ws,
        tier,
        verdict,
        symbol,
        brick_mods: bricks,
        warn_mods: warns,
        summary_pt,
        summary_en,
    }
}

/// Estimates the PoE 2 1.0.1 minimum level requirement (`min_req_ilvl`) of an explicit mod tier.
/// Omen of Whittling targets the eligible explicit mod with the lowest minimum level requirement
/// (highlighted orange in-game), NOT necessarily the highest visual tier number.
fn estimate_mod_min_req_ilvl(low: &str, first_num: u32, item_level: u32) -> u32 {
    let est: i32 = if low.contains("light radius") || low.contains("reflects") || low.contains("thorns") {
        1
    } else if low.contains("to level of all") || low.contains("nível de todas") {
        match first_num {
            1 => 18,
            2 => 36,
            3 => 55,
            4 => 72,
            _ => 81,
        }
    } else if low.contains("increased movement speed") || low.contains("velocidade de movimento") {
        match first_num {
            0..=10 => 1,
            11..=15 => 15,
            16..=20 => 30,
            21..=25 => 50,
            26..=30 => 65,
            _ => 82,
        }
    } else if low.contains("to spirit") || low.contains("de espírito") {
        match first_num {
            0..=20 => 10,
            21..=35 => 33,
            36..=45 => 56,
            _ => 75,
        }
    } else if low.contains("to maximum life") || low.contains("de vida máxima") {
        match first_num {
            0..=29 => 1,
            30..=59 => 18,
            60..=89 => 44,
            90..=119 => 64,
            _ => 81,
        }
    } else if low.contains("chaos resistance") || low.contains("resistência a caos") {
        match first_num {
            0..=12 => 16,
            13..=19 => 38,
            20..=25 => 58,
            _ => 76,
        }
    } else if low.contains("resistance") || low.contains("resistência") {
        match first_num {
            0..=11 => 1,
            12..=23 => 14,
            24..=35 => 36,
            36..=41 => 60,
            _ => 78,
        }
    } else {
        let bonus = ((first_num as f32) * 0.65).min(60.0) as i32;
        8 + bonus
    };
    est.clamp(1, item_level.max(1) as i32) as u32
}

pub fn analyze_omen_of_whittling(
    explicit_mods: &[String],
    fractured_mods: &[String],
    item_level: u32,
) -> WhittlingResult {
    let frac: Vec<String> = fractured_mods.iter().map(|s| s.trim().to_lowercase()).collect();
    let mut best: Option<(u32, String)> = None;

    for raw in explicit_mods {
        let clean = raw.trim();
        if clean.is_empty() {
            continue;
        }
        let low = clean.to_lowercase();
        if low.contains("(fractured)")
            || low.contains("(fraturado)")
            || low.contains("(desecrated)")
            || low.contains("(profanado)")
            || low.contains("(forgemarked)")
            || low.contains("(marcado pela forja)")
            || low.contains("(bonded)")
            || low.contains("(vinculado)")
            || low.contains("(veiled)")
            || low.contains("(velado)")
            || low.contains("(implicit)")
            || low.contains("(implícito)")
            || low.contains("(rune)")
            || low.contains("(soul core)")
            || low.contains("(augment)")
            || frac.iter().any(|f| f == &low)
        {
            continue;
        }
        let first_num: u32 = clean
            .split(|c: char| !c.is_ascii_digit())
            .find(|s| !s.is_empty())
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        let est = estimate_mod_min_req_ilvl(&low, first_num, item_level);
        if best.as_ref().map(|b| est < b.0).unwrap_or(true) {
            best = Some((est, clean.to_string()));
        }
    }

    match best {
        Some((ilvl, m)) => WhittlingResult {
            has_target: true,
            note_pt: format!("Omen of Whittling removerá menor min-iLvl (est. req. iLvl {}): {}", ilvl, m),
            note_en: format!("Omen of Whittling targets lowest min-iLvl (est. req. iLvl {}): {}", ilvl, m),
            target_mod: Some(m),
            estimated_ilvl: ilvl,
        },
        None => WhittlingResult {
            has_target: false,
            target_mod: None,
            estimated_ilvl: 0,
            note_pt: "Sem afixos explícitos elegíveis (mods Fractured/Desecrated/Forgemarked são protegidos).".to_string(),
            note_en: "No eligible explicit mods (Fractured/Desecrated/Forgemarked mods are protected).".to_string(),
        },
    }
}

/// PoE 2 1.0+ Fracturing Orb Eligibility Engine:
/// Requires at least 4 *fracturable* explicit modifiers. Desecrated, already-Fractured,
/// Rune, and Forgemarked modifiers CANNOT be fractured and do NOT count toward the 4-mod minimum.
pub fn check_fracturing_orb_eligibility(explicit_mods: &[String]) -> (bool, usize, &'static str) {
    let mut fracturable = 0usize;
    let mut desecrated = 0usize;
    for m in explicit_mods {
        let low = m.trim().to_ascii_lowercase();
        if low.is_empty() {
            continue;
        }
        if low.contains("(desecrated)") {
            desecrated += 1;
            continue;
        }
        if low.contains("(fractured)") || low.contains("(rune)") || low.contains("(forgemarked)") {
            continue;
        }
        fracturable += 1;
    }
    if fracturable >= 4 {
        (true, fracturable, "ELIGIBLE")
    } else if desecrated > 0 {
        (false, fracturable, "BLOCKED_DESECRATED_EXCLUDED")
    } else {
        (false, fracturable, "NEED_4_FRACTURABLE_MODS")
    }
}

/// PoE 2 0.5+ / 1.0+ Omen of Sanctification Breakpoint Preview:
/// Sanctification no longer divine-rerolls first — it applies a locked 0.80x..=1.20x
/// multiplier (41 discrete 1% steps) directly to current values and rounds to integer.
/// Returns `(min_val, max_val, upgrade_chance_pct)` where `upgrade_chance_pct` is the
/// probability of strictly exceeding `current_val` (e.g., `+3 -> +4` skills at >= 1.17x).
pub fn sanctify_breakpoint_preview(current_val: i32) -> (i32, i32, f64) {
    if current_val <= 0 {
        return (current_val, current_val, 0.0);
    }
    let mut min_v = i32::MAX;
    let mut max_v = i32::MIN;
    let mut upgrades = 0usize;
    let total_steps = 41usize; // 80..=120 inclusive
    for pct in 80..=120 {
        let scaled = ((current_val as f64) * (pct as f64) / 100.0).round() as i32;
        if scaled < min_v {
            min_v = scaled;
        }
        if scaled > max_v {
            max_v = scaled;
        }
        if scaled > current_val {
            upgrades += 1;
        }
    }
    let chance = (upgrades as f64) * 100.0 / (total_steps as f64);
    (min_v, max_v, (chance * 10.0).round() / 10.0)
}

/// Patch 0.5+ raised PoE 2 stash & waystone search regex cap from 50 to 250 characters.
pub const MAX_STASH_REGEX_LEN: usize = 250;

/// PoE 2 1.0.1 campaign totals (6 Acts, 87 Quests).
pub const CAMPAIGN_ACTS_COUNT: u8 = 6;
pub const CAMPAIGN_QUESTS_TOTAL: u16 = 87;

pub fn campaign_act_quest_counts() -> [(u8, u16); 6] {
    [(1, 15), (2, 15), (3, 15), (4, 14), (5, 14), (6, 14)]
}

#[derive(Debug, Clone)]
pub struct RegexPreset {
    pub id: &'static str,
    pub label_pt: &'static str,
    pub label_en: &'static str,
    pub regex: &'static str,
}

pub fn default_regex_presets() -> Vec<RegexPreset> {
    vec![
        RegexPreset {
            id: "safe_mapping",
            label_pt: "Mapeamento Seguro (Sem Brick)",
            label_en: "Safe Mapping (No Brick)",
            regex: "!\"cannot regen|less recovery|maximum player|penetrates|leeched|temporal chains\"",
        },
        RegexPreset {
            id: "high_quant_rarity",
            label_pt: "Alto Quant/Rarity + Pack Size",
            label_en: "High Quant/Rarity + Pack Size",
            regex: "\"pack size|rarity of items|quantity of items|waystone drop\"",
        },
        RegexPreset {
            id: "vendor_speedrun",
            label_pt: "Vendor Speedrun (MS/Spirit/+Gem)",
            label_en: "Vendor Speedrun (MS/Spirit/+Gem)",
            regex: "\"movement|spirit|level of all|sockets|maximum life\"",
        },
        RegexPreset {
            id: "boss_rush",
            label_pt: "Boss Rush (Sem Crit/Pen)",
            label_en: "Boss Rush (No Crit/Pen)",
            regex: "!\"critical|penetrates|maximum player|cannot regen\"",
        },
    ]
}

/// Auto-detects candidate PoE 2 `Client.txt` paths across Steam, Standalone (GGG), and Epic installs.
pub fn candidate_client_txt_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for drive in ["C", "D", "E", "F"] {
        out.push(PathBuf::from(format!(
            "{}:\\Program Files (x86)\\Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt",
            drive
        )));
        out.push(PathBuf::from(format!(
            "{}:\\SteamLibrary\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt",
            drive
        )));
        out.push(PathBuf::from(format!(
            "{}:\\Program Files (x86)\\Grinding Gear Games\\Path of Exile 2\\logs\\Client.txt",
            drive
        )));
        out.push(PathBuf::from(format!(
            "{}:\\Program Files\\Grinding Gear Games\\Path of Exile 2\\logs\\Client.txt",
            drive
        )));
        out.push(PathBuf::from(format!(
            "{}:\\Program Files\\Epic Games\\PathOfExile2\\logs\\Client.txt",
            drive
        )));
    }
    out
}

pub fn build_custom_waystone_regex(avoid_ids: &[String], max_len: usize) -> String {
    let cap = max_len.min(MAX_STASH_REGEX_LEN);
    let mut kept: Vec<&str> = Vec::new();
    for rule in DANGER_RULES {
        if avoid_ids.iter().any(|id| id == rule.id) {
            let mut trial = kept.clone();
            trial.push(rule.regex_token);
            let expr = format!("!\"{}\"", trial.join("|"));
            if expr.len() <= cap {
                kept.push(rule.regex_token);
            }
        }
    }
    if kept.is_empty() {
        String::new()
    } else {
        format!("!\"{}\"", kept.join("|"))
    }
}

pub fn build_custom_waystone_regex_250(avoid_ids: &[String]) -> String {
    build_custom_waystone_regex(avoid_ids, MAX_STASH_REGEX_LEN)
}

/// Builds a positive PoE 2 1.0 Vendor/NPC search regex obeying the strict 50-char (or custom) limit.
/// Supported want IDs: `ms`, `spirit`, `gem_lvl`, `life`, `es`, `ele_res`, `chaos_res`, `sockets`, `quality`, `phys_dps`.
pub fn build_vendor_regex(want_ids: &[String], max_len: usize) -> String {
    let cap = max_len.clamp(12, 250);
    let mut kept: Vec<&str> = Vec::new();
    let mut current_len = 2usize; // surrounding quotes "..."
    for id in want_ids {
        let token = match id.as_str() {
            "ms" => "movement",
            "spirit" => "spirit",
            "gem_lvl" => "level of all",
            "life" => "maximum life",
            "es" => "energy shield",
            "ele_res" => "elemental res",
            "chaos_res" => "chaos res",
            "sockets" => "sockets: s",
            "quality" => "quality: \\+",
            "phys_dps" => "increased physical",
            _ => continue,
        };
        let add_len = if kept.is_empty() { token.len() } else { 1 + token.len() };
        if current_len + add_len <= cap {
            kept.push(token);
            current_len += add_len;
        }
    }
    if kept.is_empty() {
        String::new()
    } else {
        format!("\"{}\"", kept.join("|"))
    }
}

pub fn detect_poe2_documents_dir() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from)?;
    let candidates = [
        home.join("OneDrive").join("Documentos").join("My Games").join("Path of Exile 2"),
        home.join("OneDrive").join("Documents").join("My Games").join("Path of Exile 2"),
        home.join("Documentos").join("My Games").join("Path of Exile 2"),
        home.join("Documents").join("My Games").join("Path of Exile 2"),
    ];
    candidates.into_iter().find(|p| p.exists())
}

pub fn audit_poe2_filters() -> (usize, Vec<String>) {
    let Some(dir) = detect_poe2_documents_dir() else {
        return (0, Vec::new());
    };
    let mut count = 0usize;
    let mut issues = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("filter") {
                count += 1;
                if let Ok(content) = fs::read_to_string(&p) {
                    let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("filter");
                    if content.contains("Class \"Maps\"") && !content.contains("Waystones") {
                        issues.push(format!("{}: usa token legado \"Maps\" em vez de \"Waystones\" (PoE 2 1.0)", fname));
                    }
                    if content.contains("GemLevel") {
                        issues.push(format!("{}: token \"GemLevel\" obsoleto no PoE 2 1.0 (use AreaLevel/ItemLevel)", fname));
                    }
                }
            }
        }
    }
    (count, issues)
}

pub fn detect_client_txt_path() -> Option<PathBuf> {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_default();
    let mut candidates = crate::platform::candidate_client_txt_paths(
        crate::platform::HostOs::current(),
        &home,
    );
    for extra in [
        r"D:\SteamLibrary\steamapps\common\Path of Exile 2\logs\Client.txt",
        r"E:\SteamLibrary\steamapps\common\Path of Exile 2\logs\Client.txt",
        r"D:\Games\Path of Exile 2\logs\Client.txt",
    ] {
        let p = PathBuf::from(extra);
        if !candidates.contains(&p) {
            candidates.push(p);
        }
    }
    for p in candidates {
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn is_poe2_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::is_poe2_running()
    }
    #[cfg(target_os = "linux")]
    {
        crate::backend_linux::is_poe2_running_linux()
    }
    #[cfg(target_os = "macos")]
    {
        crate::backend_macos::is_poe2_running_macos()
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

pub fn check_admin_mismatch() -> bool {
    #[cfg(target_os = "windows")]
    {
        win32::check_poe2_admin_mismatch()
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[derive(Debug, Default)]
pub struct ClientLogTailer {
    pub path: Option<PathBuf>,
    pub offset: u64,
}

#[derive(Debug, Clone)]
pub enum LogEvent {
    ZoneEntered(String),
    PlayerDied(String),
    PlayerLevelUp {
        name: String,
        class_name: String,
        level: u32,
    },
    AreaLevel(u32),
    TradeWhisper {
        direction: String,
        item: String,
        price: f64,
        currency: String,
    },
}

impl ClientLogTailer {
    pub fn new() -> Self {
        let path = detect_client_txt_path();
        let offset = path
            .as_ref()
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| m.len())
            .unwrap_or(0);
        Self { path, offset }
    }

    /// Reads the trailing ~64 KB of Client.txt once at startup so zone, character level/class,
    /// and area level are immediately available even if VaalSight was launched mid-session.
    pub fn read_initial_context(&self) -> (Option<String>, Option<(String, String, u32)>, Option<u32>) {
        let Some(p) = self.path.as_ref() else {
            return (None, None, None);
        };
        let Ok(meta) = fs::metadata(p) else {
            return (None, None, None);
        };
        let start = meta.len().saturating_sub(65_536);
        let Ok(mut fh) = File::open(p) else {
            return (None, None, None);
        };
        if fh.seek(SeekFrom::Start(start)).is_err() {
            return (None, None, None);
        }
        let mut reader = BufReader::new(fh);
        let mut line = String::new();
        let mut last_zone: Option<String> = None;
        let mut last_lvl: Option<(String, String, u32)> = None;
        let mut last_area: Option<u32> = None;
        while let Ok(n) = reader.read_line(&mut line) {
            if n == 0 {
                break;
            }
            match parse_client_log_line(&line) {
                Some(LogEvent::ZoneEntered(z)) => last_zone = Some(z),
                Some(LogEvent::PlayerLevelUp { name, class_name, level }) => {
                    last_lvl = Some((name, class_name, level));
                }
                Some(LogEvent::AreaLevel(al)) => last_area = Some(al),
                _ => {}
            }
            line.clear();
        }
        (last_zone, last_lvl, last_area)
    }

    pub fn read_initial_zone(&self) -> Option<String> {
        self.read_initial_context().0
    }

    pub fn poll(&mut self) -> Vec<LogEvent> {
        let mut events = Vec::new();
        let Some(ref p) = self.path else {
            return events;
        };
        let Ok(meta) = fs::metadata(p) else {
            return events;
        };
        if meta.len() < self.offset {
            self.offset = 0;
        }
        if meta.len() == self.offset {
            return events;
        }
        if let Ok(mut fh) = File::open(p) {
            if fh.seek(SeekFrom::Start(self.offset)).is_ok() {
                let mut reader = BufReader::new(fh);
                let mut line = String::new();
                while let Ok(n) = reader.read_line(&mut line) {
                    if n == 0 {
                        break;
                    }
                    self.offset += n as u64;
                    if let Some(ev) = parse_client_log_line(&line) {
                        events.push(ev);
                    }
                    line.clear();
                }
            }
        }
        events
    }
}

fn parse_trade_whisper(line: &str) -> Option<LogEvent> {
    let dir = if line.contains("@From ") || line.contains("@De ") {
        "in"
    } else if line.contains("@To ") || line.contains("@Para ") {
        "out"
    } else {
        return None;
    };

    let (item_marker, price_marker) = if line.contains("would like to buy your ") && line.contains(" listed for ") {
        ("would like to buy your ", " listed for ")
    } else if line.contains("gostaria de comprar seu ") && line.contains(" listado por ") {
        ("gostaria de comprar seu ", " listado por ")
    } else {
        return None;
    };

    let after_item = &line[line.find(item_marker)? + item_marker.len()..];
    let p_idx = after_item.find(price_marker)?;
    let item = after_item[..p_idx].trim().to_string();
    let after_price = after_item[p_idx + price_marker.len()..].trim();
    let mut parts = after_price.split_whitespace();
    let price = parts.next()?.parse::<f64>().ok()?;
    let cur_word = parts.next().unwrap_or("exalted").to_lowercase();
    let currency = if cur_word.contains("div") {
        "divine".to_string()
    } else if cur_word.contains("chaos") || cur_word.contains("caos") {
        "chaos".to_string()
    } else {
        "exalted".to_string()
    };

    if item.is_empty() || price <= 0.0 {
        return None;
    }
    Some(LogEvent::TradeWhisper {
        direction: dir.to_string(),
        item,
        price,
        currency,
    })
}

fn is_ignorable_scene_name(name: &str) -> bool {
    let low = name.trim().to_ascii_lowercase();
    low.is_empty()
        || low == "(null)"
        || low == "null"
        || low == "login"
        || low == "title"
        || low == "character select"
        || low == "loading"
}

pub fn parse_client_log_line(line: &str) -> Option<LogEvent> {
    if let Some(tw) = parse_trade_whisper(line) {
        return Some(tw);
    }
    if let Some(idx) = line.find("You have entered ") {
        let zone = line[idx + 17..].trim().trim_end_matches('.').to_string();
        if !is_ignorable_scene_name(&zone) {
            return Some(LogEvent::ZoneEntered(zone));
        }
    }
    if let Some(idx) = line.find("Você entrou em ") {
        let zone = line[idx + "Você entrou em ".len()..].trim().trim_end_matches('.').to_string();
        if !is_ignorable_scene_name(&zone) {
            return Some(LogEvent::ZoneEntered(zone));
        }
    }
    // Path of Exile 2 1.0 live Client.txt zone format: [SCENE] Set Source [The Grelwood]
    if let Some(idx) = line.find("[SCENE] Set Source [") {
        let rest = &line[idx + "[SCENE] Set Source [".len()..];
        if let Some(end) = rest.find(']') {
            let zone = rest[..end].trim().to_string();
            if !is_ignorable_scene_name(&zone) {
                return Some(LogEvent::ZoneEntered(zone));
            }
        }
    }
    // Path of Exile 2 1.0 loading completion format: [LOADING SCREEN] (The Grelwood) Duration = 1.11s
    if let Some(idx) = line.find("[LOADING SCREEN] (") {
        let rest = &line[idx + "[LOADING SCREEN] (".len()..];
        if let Some(end) = rest.find(") Duration") {
            let zone = rest[..end].trim().to_string();
            if !is_ignorable_scene_name(&zone) {
                return Some(LogEvent::ZoneEntered(zone));
            }
        }
    }
    if let Some(idx) = line.find("Generating level ") {
        let rest = &line[idx + "Generating level ".len()..];
        if let Some(num_str) = rest.split_whitespace().next() {
            if let Ok(al) = num_str.parse::<u32>() {
                if (1..=100).contains(&al) {
                    return Some(LogEvent::AreaLevel(al));
                }
            }
        }
    }
    for marker in [" is now level ", " agora está no nível "] {
        if let Some(idx) = line.find(marker) {
            let before = line[..idx].trim();
            let after = line[idx + marker.len()..].trim();
            if let Some(lvl) = after
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|l| (1..=100).contains(l))
            {
                let tail = before.rsplit(": ").next().unwrap_or(before).trim();
                let (name, class_name) = if let Some(lp) = tail.rfind('(') {
                    if let Some(rp) = tail[lp..].find(')') {
                        (tail[..lp].trim().to_string(), tail[lp + 1..lp + rp].trim().to_string())
                    } else {
                        (tail.to_string(), String::new())
                    }
                } else {
                    (tail.to_string(), String::new())
                };
                if !name.is_empty() {
                    return Some(LogEvent::PlayerLevelUp { name, class_name, level: lvl });
                }
            }
        }
    }
    if line.contains(" has been slain.") || line.contains(" foi morto.") || line.contains(" foi morta.") {
        return Some(LogEvent::PlayerDied(line.trim().to_string()));
    }
    None
}

pub fn infer_act_and_penalty(zone: &str) -> (u8, i32) {
    let z = zone.to_lowercase();
    if z.contains("clearfell") || z.contains("ogham") || z.contains("freythorn") || z.contains("grelwood") {
        (1, 0)
    } else if z.contains("vastiri") || z.contains("keth") || z.contains("deshar") || z.contains("titan") {
        (2, -10)
    } else if z.contains("utzaal") || z.contains("azak") || z.contains("jiquani") || z.contains("venom") || z.contains("jungle") {
        (3, -20)
    } else if z.contains("kingsmarch") || z.contains("karui") || z.contains("ngamakanui") || z.contains("whakapanu") {
        (4, -30)
    } else if z.contains("blighted") || z.contains("cripta corrompida") || z.contains("oriath") {
        (5, -40)
    } else if z.contains("convergence") || z.contains("convergência") {
        (6, -50)
    } else if z.contains("ziggurat") || z.contains("zigurate") || z.contains("atlas") || z.contains("waystone") || z.contains("hideout") {
        (6, -60)
    } else {
        (1, 0)
    }
}

/// Maps key campaign zones across all 6 Acts to their permanent reward ID for automatic speedrun hints.
pub fn zone_hint_reward_id(zone: &str) -> Option<&'static str> {
    let z = zone.to_lowercase();
    if z.contains("clearfell") {
        Some("a1_beira")
    } else if z.contains("freythorn") {
        Some("a1_freythorn_king_in_the_mists")
    } else if z.contains("farmlands") || z.contains("fazendas") {
        Some("a1_una_lute")
    } else if z.contains("manor") || z.contains("mansão") {
        Some("a1_candlemass")
    } else if z.contains("keth") {
        Some("a2_kabala")
    } else if z.contains("deshar") {
        Some("a2_garukhan")
    } else if z.contains("azak") {
        Some("a3_azaks_bog_ignagduk")
    } else if z.contains("jiquani") {
        Some("a3_blackjaw")
    } else if z.contains("kingsmarch") || z.contains("ngamakanui") {
        Some("a4_passives")
    } else if z.contains("whakapanu") {
        Some("a4_res_shrine")
    } else if z.contains("blighted") || z.contains("cripta corrompida") {
        Some("a5_blighted_crypt_spirit")
    } else if z.contains("oriath") {
        Some("a5_oriath_passives")
    } else if z.contains("ziggurat") || z.contains("zigurate") || z.contains("convergence") {
        Some("a6_convergence_trial")
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct ZoneGuideInfo {
    pub objective: String,
    pub bonus_tip: String,
}

/// Returns actionable layout, objective, and permanent-bonus guidance for ANY PoE 2 campaign
/// or endgame zone so players always receive orientation when entering a new map.
pub fn lookup_campaign_zone_guide(zone: &str, act: u8, pen: i32, is_en: bool) -> ZoneGuideInfo {
    let z = zone.to_lowercase();
    let (obj_pt, obj_en, bonus_pt, bonus_en) = if z.contains("clearfell encampment") {
        (
            "Cidade do Ato 1: venda/salve itens na Bancada do Renly, fale com Una/Finn e use o Waypoint.",
            "Act 1 Town: salvage socketed/quality gear at Renly's Bench, talk to Una/Finn, and use the Waypoint.",
            "Próximos bônus do Ato 1: Clearfell (+10% Cold Res), Freythorn (+30 Spirit), Ogham Farmlands (+2 Passivas).",
            "Next Act 1 permanent bonuses: Clearfell (+10% Cold Res), Freythorn (+30 Spirit), Ogham Farmlands (+2 Passives).",
        )
    } else if z.contains("clearfell") {
        (
            "Siga para o Norte para achar Beira; saídas para Mud Burrow (opcional) e The Grelwood.",
            "Head North to find Beira; exits lead to Mud Burrow (optional) and The Grelwood.",
            "★ BÔNUS PERMANENTE AQUI: derrote Beira of the Rotten Pack para +10% Cold Resistance permanente!",
            "★ PERMANENT BONUS HERE: defeat Beira of the Rotten Pack for permanent +10% Cold Resistance!",
        )
    } else if z.contains("mud burrow") {
        (
            "Caverna opcional do Ato 1: siga até o fundo para derrotar The Devourer (Un-cut Support Gem).",
            "Optional Act 1 cave: push to the end to defeat The Devourer for an Uncut Support Gem.",
            "Sem bônus permanente aqui — volte a Clearfell e siga para The Grelwood após pegar a gema.",
            "No permanent stat bonus here — return to Clearfell and head to The Grelwood after looting.",
        )
    } else if z.contains("grelwood") {
        (
            "Tree of Souls + Waypoint ficam perto do centro. Contorne as bordas para achar The Red Vale e The Grim Tangle.",
            "Tree of Souls + Waypoint sit near the center. Hug the outer edges to find The Red Vale and The Grim Tangle.",
            "Objetivo: pegue os 3 Runic Spikes em The Red Vale e volte à Tree of Souls. Próximo bônus: Freythorn (+30 Spirit).",
            "Goal: collect 3 Runic Spikes in The Red Vale and return to the Tree of Souls. Next bonus: Freythorn (+30 Spirit).",
        )
    } else if z.contains("red vale") {
        (
            "Encontre os 3 Obeliscos Rúnicos espalhados pelo mapa; o último invoca The Rust King.",
            "Locate all 3 Runed Altars across the zone; the final altar spawns The Rust King.",
            "Ao pegar os 3 Runic Spikes, volte para The Grelwood e fale com Una na Tree of Souls.",
            "Once you have all 3 Runic Spikes, return to The Grelwood and talk to Una at the Tree of Souls.",
        )
    } else if z.contains("grim tangle") {
        (
            "Corredor de transição até o Cemetery of the Eternals; cuidado com druidas de caos e raízes.",
            "Transition zone leading to Cemetery of the Eternals; watch out for chaos druids and roots.",
            "Avance direto para a saída do Cemetery of the Eternals (sem bônus permanente nesta zona).",
            "Push straight through to Cemetery of the Eternals (no permanent bonus in this zone).",
        )
    } else if z.contains("cemetery of the eternals") {
        (
            "Encontre as duas tumbas (Mausoleum of the Praetor e Tomb of the Consort) para pegar as chaves do portão.",
            "Find both tombs (Mausoleum of the Praetor & Tomb of the Consort) to obtain both gate keys.",
            "Depois abra o memorial central para enfrentar Lachlann e avançar para Hunting Grounds.",
            "Then open the central memorial to fight Lachlann and unlock Hunting Grounds.",
        )
    } else if z.contains("mausoleum") || z.contains("tomb of the consort") {
        (
            "Masmorra lateral do Cemitério: avance até o chefe no fundo para pegar a peça da chave.",
            "Cemetery side dungeon: push to the end boss to collect the key piece.",
            "Volte ao Cemetery of the Eternals assim que derrotar o chefe.",
            "Return to Cemetery of the Eternals right after defeating the boss.",
        )
    } else if z.contains("hunting grounds") {
        (
            "Explore as bordas para encontrar Freythorn (bônus obrigatório de +30 Spirit!) e Ogham Farmlands.",
            "Follow the outer edges to find Freythorn (mandatory +30 Spirit bonus!) and Ogham Farmlands.",
            "★ DICA: não pule Freythorn! Também há Crowbell aqui (+2 Weapon Set Passive Points).",
            "★ TIP: do not skip Freythorn! Crowbell here also grants +2 Weapon Set Passive Points.",
        )
    } else if z.contains("freythorn") {
        (
            "Complete os 3 altares de Ritual espalhados e derrote The King in the Mists no altar final.",
            "Complete all 3 Ritual Altars and defeat The King in the Mists at the final altar.",
            "★ BÔNUS PERMANENTE AQUI: +30 Spirit permanente (essencial para auras e summons!).",
            "★ PERMANENT BONUS HERE: permanent +30 Spirit (essential for auras and minions!).",
        )
    } else if z.contains("farmlands") || z.contains("fazendas") {
        (
            "Procure a cabana destruída com Una's Lute e siga para a saída de Ogham Village.",
            "Search for the ruined hut holding Una's Lute, then head to the Ogham Village exit.",
            "★ BÔNUS PERMANENTE AQUI: entregue Una's Lute na cidade para +2 Weapon Set Passive Points!",
            "★ PERMANENT BONUS HERE: turn in Una's Lute in town for +2 Weapon Set Passive Points!",
        )
    } else if z.contains("ogham village") {
        (
            "Encontre as ferramentas do Renly (libera a Salvage Bench!) e derrote The Executioner para avançar.",
            "Find Renly's Smithing Tools (unlocks Salvage Bench!) and defeat The Executioner to proceed.",
            "A Salvage Bench permite transformar itens com sockets/qualidade em Artificer's Orbs.",
            "The Salvage Bench converts socketed/quality items into Artificer's Orbs & Whetstones.",
        )
    } else if z.contains("ramparts") {
        (
            "Siga pelas muralhas até a entrada de Ogham Manor; ative o Waypoint próximo à entrada.",
            "Push along the ramparts to the Ogham Manor entrance; grab the Waypoint near the gate.",
            "Prepare resistência a Cold/Fire para o chefe final do Ato 1 (Count Geonor).",
            "Stack Cold/Fire resistance ahead of the Act 1 final boss (Count Geonor).",
        )
    } else if z.contains("ogham manor") || z.contains("mansão") {
        (
            "Desça os andares até Count Geonor; procure a sala lateral no 1º andar para Candlemass.",
            "Descend toward Count Geonor; check the side room on Floor 1 for Candlemass.",
            "★ BÔNUS PERMANENTE AQUI: Candlemass concede +20 Maximum Life permanente!",
            "★ PERMANENT BONUS HERE: Candlemass grants permanent +20 Maximum Life!",
        )
    } else if z.contains("keth") {
        (
            "Ato 2 — Keth: procure o poço central para Kabala e siga para Lost City.",
            "Act 2 — Keth: find the central pit for Kabala and continue to Lost City.",
            "★ BÔNUS PERMANENTE AQUI: Kabala concede +2 Weapon Set Passive Points!",
            "★ PERMANENT BONUS HERE: Kabala grants +2 Weapon Set Passive Points!",
        )
    } else if z.contains("deshar") {
        (
            "Ato 2 — Deshar: pegue a Final Letter no cadáver caído e encontre o santuário nas Torres.",
            "Act 2 — Deshar: pick up the Final Letter from the fallen body and visit the Spire shrine.",
            "★ BÔNUS PERMANENTES: Final Letter (+2 Passivas) e Sisters of Garukhan (+10% Lightning Res).",
            "★ PERMANENT BONUSES: Final Letter (+2 Passives) and Sisters of Garukhan (+10% Lightning Res).",
        )
    } else if z.contains("azak") {
        (
            "Ato 3 — The Azak Bog: siga pelas chamas rituais até encontrar Ignagduk, the Bog Witch.",
            "Act 3 — The Azak Bog: follow the ritual bonfires to find Ignagduk, the Bog Witch.",
            "★ BÔNUS PERMANENTE AQUI: +30 Spirit permanente!",
            "★ PERMANENT BONUS HERE: permanent +30 Spirit!",
        )
    } else if z.contains("jiquani") {
        (
            "Ato 3 — Jiquani's Machinarium: use Soul Cores nos geradores e procure a sala lateral de fogo.",
            "Act 3 — Jiquani's Machinarium: slot Soul Cores into generators and check the side fire room.",
            "★ BÔNUS PERMANENTE AQUI: Blackjaw concede +10% Fire Resistance permanente!",
            "★ PERMANENT BONUS HERE: Blackjaw grants permanent +10% Fire Resistance!",
        )
    } else if z.contains("hideout") {
        (
            "Hideout: gerencie Stash, Crafting, Trade2 (F2) e Regex de Waystones no Command Deck (F9).",
            "Hideout: manage Stash, Crafting, Trade2 (F2), and Waystone Regex presets in Command Deck (F9).",
            "Atalhos rápidos: Ctrl+C Avaliar · F2 Preço · Shift+F2 Fixar · F9 Deck.",
            "Quick keys: Ctrl+C Evaluate · F2 Price · Shift+F2 Pin · F9 Deck.",
        )
    } else {
        let obj_pt_dyn = format!("Ato {} · {} — siga os objetivos do mapa e verifique saídas/chefes opcionais.", act, zone);
        let obj_en_dyn = format!("Act {} · {} — follow main quest markers and check side bosses/exits.", act, zone);
        let bon_pt_dyn = if pen < 0 {
            format!("Penalidade Elemental atual: {}% · Abra o Command Deck (F9 -> Atos 1-6) para ver bônus pendentes.", pen)
        } else {
            "Abra o Command Deck (F9 -> Atos 1-6) para acompanhar todos os bônus permanentes da campanha.".to_string()
        };
        let bon_en_dyn = if pen < 0 {
            format!("Current Elemental Penalty: {}% · Open Command Deck (F9 -> Acts 1-6) for pending bonuses.", pen)
        } else {
            "Open Command Deck (F9 -> Acts 1-6) to track all permanent campaign bonuses.".to_string()
        };
        return ZoneGuideInfo {
            objective: if is_en { obj_en_dyn } else { obj_pt_dyn },
            bonus_tip: if is_en { bon_en_dyn } else { bon_pt_dyn },
        };
    };

    ZoneGuideInfo {
        objective: if is_en { obj_en.to_string() } else { obj_pt.to_string() },
        bonus_tip: if is_en { bonus_en.to_string() } else { bonus_pt.to_string() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waystone_scanner_detects_brick_warn_and_safe() {
        let brick = "Item Class: Waystones\nWaystone Tier: 15\nPlayers cannot Regenerate Life, Mana or Energy Shield\n";
        let res = scan_waystone_or_tablet(brick);
        assert!(res.is_waystone_or_tablet);
        assert_eq!(res.tier, 15);
        assert_eq!(res.verdict, "BRICK");
        assert_eq!(res.symbol, "▲");

        let warn = "Item Class: Waystones\nWaystone Tier: 12\nPatches of Burning Ground\n";
        assert_eq!(scan_waystone_or_tablet(warn).verdict, "WARN");

        let safe = "Item Class: Waystones\nWaystone Tier: 14\n20% increased Pack Size\n";
        assert_eq!(scan_waystone_or_tablet(safe).verdict, "SAFE");
    }

    #[test]
    fn whittling_protects_fractured_and_desecrated_mods() {
        let mods = vec![
            "+110 to maximum Life".to_string(),
            "+10% increased Light Radius".to_string(),
            "+45% to Cold Resistance (fractured)".to_string(),
            "+18% Chaos Resistance (desecrated)".to_string(),
        ];
        let res = analyze_omen_of_whittling(&mods, &[], 82);
        assert!(res.has_target);
        assert!(res.target_mod.unwrap().contains("Light Radius"));
    }

    #[test]
    fn custom_regex_obeys_50_and_250_char_caps() {
        let ids: Vec<String> = DANGER_RULES.iter().map(|r| r.id.to_string()).collect();
        let rx50 = build_custom_waystone_regex(&ids, 50);
        assert!(rx50.len() <= 50);
        assert!(rx50.starts_with("!\""), "PoE 2 stash negation requires ! outside quotes: {}", rx50);
        assert!(rx50.ends_with('"'));

        let rx250 = build_custom_waystone_regex(&ids, 250);
        assert!(rx250.len() <= 250);
        assert!(rx250.starts_with("!\""));
        assert!(rx250.len() >= rx50.len());
    }

    #[test]
    fn whittling_protects_forgemarked_and_picks_lowest_min_req_ilvl() {
        let mods = vec![
            "+8% increased Light Radius (forgemarked)".to_string(),
            "+120 to maximum Life".to_string(),
            "+10% to Fire Resistance".to_string(),
            "+4 to Level of all Projectile Skills".to_string(),
        ];
        let res = analyze_omen_of_whittling(&mods, &[], 82);
        assert!(res.has_target);
        assert!(res.target_mod.as_deref().unwrap_or("").contains("Fire Resistance"));
        assert_eq!(res.estimated_ilvl, 1);
    }

    #[test]
    fn test_poe2_10_scene_and_loading_screen_client_txt() {
        let s1 = "2026/12/30 16:21:46 168856750 775ae813 [INFO Client 30956] [SCENE] Set Source [(null)]";
        assert!(parse_client_log_line(s1).is_none());

        let s2 = "2026/12/30 16:21:46 168856765 775ae813 [INFO Client 30956] [SCENE] Set Source [The Grelwood]";
        match parse_client_log_line(s2) {
            Some(LogEvent::ZoneEntered(z)) => assert_eq!(z, "The Grelwood"),
            other => panic!("Expected ZoneEntered(The Grelwood), got {:?}", other),
        }

        let s3 = "2026/12/30 16:21:47 168857531 4cba6a99 [INFO Client 30956] [LOADING SCREEN] (The Grelwood) Duration = 1.11466 seconds";
        match parse_client_log_line(s3) {
            Some(LogEvent::ZoneEntered(z)) => assert_eq!(z, "The Grelwood"),
            other => panic!("Expected ZoneEntered(The Grelwood), got {:?}", other),
        }
    }

    #[test]
    fn client_log_parser_handles_en_and_ptbr() {
        match parse_client_log_line("2026/12/30 00:01:02 [INFO] : You have entered The Azak Bog.") {
            Some(LogEvent::ZoneEntered(z)) => assert_eq!(z, "The Azak Bog"),
            _ => panic!("expected ZoneEntered"),
        }
        match parse_client_log_line("2026/12/30 00:01:05 [INFO] : Você entrou em Clearfell.") {
            Some(LogEvent::ZoneEntered(z)) => assert_eq!(z, "Clearfell"),
            _ => panic!("expected ZoneEntered PT"),
        }
        assert!(matches!(
            parse_client_log_line("Exile has been slain."),
            Some(LogEvent::PlayerDied(_))
        ));
    }

    #[test]
    fn client_log_parser_extracts_en_and_ptbr_trade_whispers() {
        let en = "2026/12/30 01:02:03 [INFO] @From BuyerExile: Hi, I would like to buy your Storm Bolter Dyad Crossbow listed for 3.5 divine in Conquerors of Wraeclast";
        match parse_client_log_line(en) {
            Some(LogEvent::TradeWhisper { direction, item, price, currency }) => {
                assert_eq!(direction, "in");
                assert_eq!(item, "Storm Bolter Dyad Crossbow");
                assert!((price - 3.5).abs() < 0.01);
                assert_eq!(currency, "divine");
            }
            other => panic!("expected EN TradeWhisper, got {:?}", other),
        }

        let pt = "2026/12/30 01:05:00 [INFO] @De CompradorBR: Olá, gostaria de comprar seu Solar Torque listado por 45 exalted em Conquerors of Wraeclast";
        match parse_client_log_line(pt) {
            Some(LogEvent::TradeWhisper { direction, item, price, currency }) => {
                assert_eq!(direction, "in");
                assert_eq!(item, "Solar Torque");
                assert!((price - 45.0).abs() < 0.01);
                assert_eq!(currency, "exalted");
            }
            other => panic!("expected PT TradeWhisper, got {:?}", other),
        }
    }

    #[test]
    fn test_merchant_tab_repricer_cadence() {
        let step1 = reprice_merchant_listing(1.0, "divine", 24, 120.0, 2.5);
        assert_eq!(step1.new_currency, "chaos");
        assert!(step1.new_amount > 0.0);
        let step2 = reprice_merchant_listing(4.0, "chaos", 24, 120.0, 2.5);
        assert_eq!(step2.new_currency, "exalted");
        assert!(step2.new_amount >= 1.0);
    }

    #[test]
    fn test_heldout_merchant_repricer_multi_step() {
        let s1 = reprice_merchant_listing(2.0, "divine", 12, 120.0, 2.5);
        assert_eq!(s1.new_currency, "divine");
        assert!(s1.new_amount < 2.0);
        let s2 = reprice_merchant_listing(0.8, "divine", 24, 120.0, 2.5);
        assert_eq!(s2.new_currency, "chaos");
        let s3 = reprice_merchant_listing(3.0, "chaos", 24, 120.0, 2.5);
        assert_eq!(s3.new_currency, "exalted");
        let s4 = reprice_merchant_listing(10.0, "exalted", 24, 120.0, 2.5);
        assert_eq!(s4.new_currency, "exalted");
        assert!(s4.new_amount < 10.0);
    }

    #[test]
    fn test_vendor_regex_builder_50_char_cap() {
        let wants: Vec<String> = vec![
            "ms", "spirit", "gem_lvl", "life", "es", "ele_res", "chaos_res", "sockets", "quality",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let rx50 = build_vendor_regex(&wants, 50);
        assert!(rx50.len() <= 50, "vendor regex exceeded 50 chars: {}", rx50);
        assert!(rx50.starts_with('"') && rx50.ends_with('"'));
        assert!(rx50.contains("movement"));
        assert!(rx50.contains("spirit"));
    }

    #[test]
    fn test_six_act_zone_inference_and_rewards() {
        assert_eq!(infer_act_and_penalty("Kingsmarch"), (4, -30));
        assert_eq!(infer_act_and_penalty("Blighted Crypt"), (5, -40));
        assert_eq!(infer_act_and_penalty("Convergence Spire"), (6, -50));
        assert_eq!(infer_act_and_penalty("The Ziggurat Refuge"), (6, -60));
        assert_eq!(zone_hint_reward_id("Whakapanu Island"), Some("a4_res_shrine"));
        assert_eq!(zone_hint_reward_id("Oriath Square"), Some("a5_oriath_passives"));
        assert_eq!(zone_hint_reward_id("The Ziggurat Refuge"), Some("a6_convergence_trial"));
    }

    #[test]
    fn test_onda_l_regex_250_char_and_presets() {
        assert_eq!(MAX_STASH_REGEX_LEN, 250);
        let ids: Vec<String> = DANGER_RULES.iter().map(|r| r.id.to_string()).collect();
        let rx250 = build_custom_waystone_regex_250(&ids);
        assert!(rx250.len() > 50 && rx250.len() <= 250, "250-char waystone regex must exceed legacy 50-char cap: {}", rx250);
        let presets = default_regex_presets();
        assert!(presets.len() >= 4);
        assert!(presets.iter().all(|p| !p.regex.is_empty() && p.regex.len() <= MAX_STASH_REGEX_LEN));
    }

    #[test]
    fn test_onda_m_client_txt_autodetect_and_6acts_87quests() {
        let paths = candidate_client_txt_paths();
        assert!(paths.iter().any(|p| p.to_string_lossy().contains("Steam\\steamapps\\common\\Path of Exile 2\\logs\\Client.txt")));
        assert!(paths.iter().any(|p| p.to_string_lossy().contains("Grinding Gear Games\\Path of Exile 2\\logs\\Client.txt")));
        assert_eq!(CAMPAIGN_ACTS_COUNT, 6);
        assert_eq!(CAMPAIGN_QUESTS_TOTAL, 87);
        let total: u16 = campaign_act_quest_counts().iter().map(|(_, q)| *q).sum();
        assert_eq!(total, 87);
    }
}

#[derive(Debug, Clone)]
pub struct MerchantRepriceStep {
    pub old_amount: f64,
    pub old_currency: String,
    pub new_amount: f64,
    pub new_currency: String,
    pub discount_pct: f64,
    pub reason: String,
}

/// Async Trade / Merchant's Tab repricer (Divine -> Chaos -> Exalt decay cadence).
pub fn reprice_merchant_listing(
    amount: f64,
    currency: &str,
    stale_hours: u32,
    div_in_ex: f64,
    chaos_in_ex: f64,
) -> MerchantRepriceStep {
    let cur = currency.trim().to_lowercase();
    let decay: f64 = if stale_hours >= 24 { 0.85 } else if stale_hours >= 12 { 0.90 } else { 0.95 };
    let discount_pct = ((1.0_f64 - decay) * 100.0_f64).round();
    let div_rate = div_in_ex.max(10.0);
    let chaos_rate = chaos_in_ex.max(0.5);

    if cur.contains("div") {
        let next_div = (amount * decay * 10.0).floor() / 10.0;
        if next_div < 1.0 {
            let ex_val = amount * decay * div_rate;
            let chaos_val = (ex_val / chaos_rate).floor().max(5.0);
            MerchantRepriceStep {
                old_amount: amount,
                old_currency: "divine".into(),
                new_amount: chaos_val,
                new_currency: "chaos".into(),
                discount_pct,
                reason: "Divine < 1.0 -> convertido para Chaos (liquidez Async Trade)".into(),
            }
        } else {
            MerchantRepriceStep {
                old_amount: amount,
                old_currency: "divine".into(),
                new_amount: next_div,
                new_currency: "divine".into(),
                discount_pct,
                reason: "Reprice progressivo em Divine".into(),
            }
        }
    } else if cur.contains("chaos") {
        let next_chaos = (amount * decay).floor();
        if next_chaos < 5.0 {
            let ex_val = (amount * decay * chaos_rate).floor().max(1.0);
            MerchantRepriceStep {
                old_amount: amount,
                old_currency: "chaos".into(),
                new_amount: ex_val,
                new_currency: "exalted".into(),
                discount_pct,
                reason: "Chaos < 5 -> convertido para Exalted".into(),
            }
        } else {
            MerchantRepriceStep {
                old_amount: amount,
                old_currency: "chaos".into(),
                new_amount: next_chaos,
                new_currency: "chaos".into(),
                discount_pct,
                reason: "Reprice progressivo em Chaos".into(),
            }
        }
    } else {
        let next_ex = (amount * decay).floor().max(1.0);
        MerchantRepriceStep {
            old_amount: amount,
            old_currency: "exalted".into(),
            new_amount: next_ex,
            new_currency: "exalted".into(),
            discount_pct,
            reason: "Reprice progressivo em Exalted".into(),
        }
    }
}

// ============================================================================
// Onda P1 & P2 — PoE 2 Affix Origin Provenance, Low-Mod Triage & Waystone Danger
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModOrigin {
    Prefix,
    Suffix,
    Implicit,
    Corrupted,
    Desecrated,
    Fractured,
    Rune,
    Vaal,
}

impl ModOrigin {
    pub fn pill(self) -> &'static str {
        match self {
            ModOrigin::Prefix => "P",
            ModOrigin::Suffix => "S",
            ModOrigin::Implicit => "I",
            ModOrigin::Corrupted => "C",
            ModOrigin::Desecrated => "D",
            ModOrigin::Fractured => "F",
            ModOrigin::Rune => "R",
            ModOrigin::Vaal => "V",
        }
    }
}

/// Infers single-letter PoE 2 affix provenance (`[P]/[S]/[I]/[C]/[D]/[F]/[R]/[V]`) from a mod line.
pub fn infer_mod_origin(mod_line: &str) -> ModOrigin {
    let low = mod_line.trim().to_ascii_lowercase();
    if low.contains("(implicit)") || low.starts_with("[i]") {
        return ModOrigin::Implicit;
    }
    if low.contains("(desecrated)") || low.contains("desecrated") {
        return ModOrigin::Desecrated;
    }
    if low.contains("(fractured)") || low.contains("fractured") {
        return ModOrigin::Fractured;
    }
    if low.contains("(rune)") || low.contains("(augment)") || low.contains("soul core") {
        return ModOrigin::Rune;
    }
    if low.contains("(vaal)") || low.contains("vaal ") {
        return ModOrigin::Vaal;
    }
    if low.contains("(corrupted)") || low.contains("corrupted") {
        return ModOrigin::Corrupted;
    }
    // Canonical PoE 2 Prefix patterns
    let is_prefix = low.contains("to maximum life")
        || low.contains("to maximum energy shield")
        || low.contains("to maximum mana")
        || low.contains("increased movement speed")
        || low.contains("adds ")
        || low.contains("to spirit")
        || low.contains("increased armour")
        || low.contains("increased evasion")
        || low.contains("increased energy shield")
        || low.contains("increased physical damage")
        || low.contains("increased spell damage")
        || low.contains("to level of all");
    if is_prefix {
        ModOrigin::Prefix
    } else {
        ModOrigin::Suffix
    }
}

/// Auto-triages low-impact / filler PoE 2 mods (`lowMods`) so tooltips can visually dim them
/// and leave their Trade2 filter checkboxes unchecked by default.
pub fn is_low_value_mod(mod_line: &str) -> bool {
    let low = mod_line.trim().to_ascii_lowercase();
    low.contains("light radius")
        || low.contains("thorns")
        || low.contains("reflects ")
        || low.contains("reduced attribute requirements")
        || low.contains("stun threshold")
        || low.contains("adds 1 to 3 ")
        || low.contains("adds 1 to 4 ")
        || low.contains("adds 1 to 2 ")
        || (low.contains("life regeneration") && !low.contains("100"))
}

/// Six build-aware lethal Waystone modifier categories (Onda P2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaystoneDangerCategory {
    ExposurePen,
    NoRegenSmother,
    BurstCrit,
    DamageCounter,
    CrowdControlSlow,
    ChaosBleed,
}

impl WaystoneDangerCategory {
    pub fn label(self, is_en: bool) -> &'static str {
        match (self, is_en) {
            (WaystoneDangerCategory::ExposurePen, true) => "Exposure / Pen",
            (WaystoneDangerCategory::ExposurePen, false) => "Exposição / Penetração",
            (WaystoneDangerCategory::NoRegenSmother, true) => "No Regen / Smother",
            (WaystoneDangerCategory::NoRegenSmother, false) => "Sem Regen / Recuperação",
            (WaystoneDangerCategory::BurstCrit, true) => "Burst / Crit",
            (WaystoneDangerCategory::BurstCrit, false) => "Burst / Crítico",
            (WaystoneDangerCategory::DamageCounter, true) => "Counter / Reflect",
            (WaystoneDangerCategory::DamageCounter, false) => "Contra-ataque / Reflect",
            (WaystoneDangerCategory::CrowdControlSlow, true) => "CC / Slow",
            (WaystoneDangerCategory::CrowdControlSlow, false) => "CC / Lentidão",
            (WaystoneDangerCategory::ChaosBleed, true) => "Chaos / Bleed",
            (WaystoneDangerCategory::ChaosBleed, false) => "Caos / Sangramento",
        }
    }
}

/// Classifies a PoE 2 Waystone modifier into its build-aware danger category.
pub fn classify_waystone_danger(mod_line: &str) -> Option<WaystoneDangerCategory> {
    let low = mod_line.trim().to_ascii_lowercase();
    if low.contains("penetrates") || low.contains("exposure") || low.contains("-max") || low.contains("maximum player resistances") {
        Some(WaystoneDangerCategory::ExposurePen)
    } else if low.contains("cannot regenerate") || low.contains("less recovery") || low.contains("smother") || low.contains("no regen") {
        Some(WaystoneDangerCategory::NoRegenSmother)
    } else if low.contains("critical strike") || low.contains("extra damage as") || low.contains("crit") {
        Some(WaystoneDangerCategory::BurstCrit)
    } else if low.contains("reflect") || low.contains("volatile") || low.contains("detonate") || low.contains("corpse") {
        Some(WaystoneDangerCategory::DamageCounter)
    } else if low.contains("temporal chains") || low.contains("chilled ground") || low.contains("action speed") || low.contains("hinder") || low.contains("maim") || low.contains("freeze") {
        Some(WaystoneDangerCategory::CrowdControlSlow)
    } else if low.contains("poison") || low.contains("bleed") || low.contains("chaos damage") || low.contains("wither") {
        Some(WaystoneDangerCategory::ChaosBleed)
    } else {
        None
    }
}

#[cfg(test)]
mod onda_p_tests {
    use super::*;

    #[test]
    fn test_onda_p1_mod_origin_and_low_mod_triage() {
        assert_eq!(infer_mod_origin("+116 to maximum Life"), ModOrigin::Prefix);
        assert_eq!(infer_mod_origin("+39% to Lightning Resistance"), ModOrigin::Suffix);
        assert_eq!(infer_mod_origin("+12% to Lightning Resistance (implicit)"), ModOrigin::Implicit);
        assert_eq!(infer_mod_origin("+18% Chaos Resistance (desecrated)"), ModOrigin::Desecrated);
        assert_eq!(infer_mod_origin("+20% Fire Resistance (rune)"), ModOrigin::Rune);
        assert!(is_low_value_mod("Adds 1 to 3 Cold Damage to Attacks"));
        assert!(is_low_value_mod("+15% increased Light Radius"));
        assert!(!is_low_value_mod("+116 to maximum Life"));
    }

    #[test]
    fn test_onda_p2_waystone_danger_categories() {
        assert_eq!(classify_waystone_danger("Monster Damage Penetrates 25% Elemental Resistances"), Some(WaystoneDangerCategory::ExposurePen));
        assert_eq!(classify_waystone_danger("Players have 60% less Recovery Rate of Life and Energy Shield"), Some(WaystoneDangerCategory::NoRegenSmother));
        assert_eq!(classify_waystone_danger("Monsters have 300% increased Critical Strike Chance"), Some(WaystoneDangerCategory::BurstCrit));
        assert_eq!(classify_waystone_danger("Monsters Poison on Hit"), Some(WaystoneDangerCategory::ChaosBleed));
        assert_eq!(classify_waystone_danger("+25% Pack Size"), None);
    }

    #[test]
    fn test_onda_r2_fracturing_1_0_and_whittling_oracle() {
        let bad = evaluate_fracturing_orb_1_0(3, 1, false);
        assert!(!bad.eligible);
        assert_eq!(bad.target_odds_pct, 0.0);

        let ok4 = evaluate_fracturing_orb_1_0(4, 0, false);
        assert!(ok4.eligible);
        assert!((ok4.target_odds_pct - 25.0).abs() < 0.01);

        let mods = [
            ("+116 to maximum Life (T1)", 82),
            ("Adds 1 to 3 Cold Damage (T6)", 18),
            ("+39% Lightning Res (T2)", 72),
        ];
        let tgt = predict_omen_of_whittling_target(&mods).unwrap();
        assert_eq!(tgt.1, 18);
        assert!(tgt.0.contains("Cold Damage"));
    }

    #[test]
    fn test_onda_r3_sanctify_vs_vaal_odds() {
        let odds = evaluate_sanctify_vs_vaal_odds(3);
        assert_eq!(odds.sanctify_steps, 41);
        assert_eq!(odds.vaal_steps, 45);
        assert!(!odds.architect_orb_can_add_socket);
        assert!((odds.sanctify_upgrade_pct - (4.0 / 41.0 * 100.0)).abs() < 0.2);
    }
}

// ============================================================================
// Onda R2 & R3 — PoE 2 1.0 Crafting Oracle (Fracturing 1.0, Whittling, Sanctify)
// ============================================================================

#[derive(Debug, Clone)]
pub struct CraftOracleVerdict {
    pub eligible: bool,
    pub target_odds_pct: f64,
    pub note: String,
}

/// Patch 1.0 Fracturing Orb evaluator: requires >= 4 genuinely fracturable explicit mods
/// (Desecrated mods do NOT count toward the 4-mod minimum; warns Divine-first & Forgemark lock).
pub fn evaluate_fracturing_orb_1_0(
    explicit_fracturable_mods: usize,
    desecrated_mods: usize,
    already_fractured: bool,
) -> CraftOracleVerdict {
    if already_fractured {
        return CraftOracleVerdict {
            eligible: false,
            target_odds_pct: 0.0,
            note: "Item já fraturado (bloqueia novo Fracture e Forgemark).".into(),
        };
    }
    if explicit_fracturable_mods < 4 {
        let extra = if desecrated_mods > 0 {
            " (Patch 1.0: mods Desecrated NÃO contam para o mínimo de 4)."
        } else {
            "."
        };
        return CraftOracleVerdict {
            eligible: false,
            target_odds_pct: 0.0,
            note: format!(
                "Inelegível: precisa de 4 mods fraturáveis, item tem {}{}",
                explicit_fracturable_mods, extra
            ),
        };
    }
    let odds = (100.0 / explicit_fracturable_mods as f64 * 100.0).round() / 100.0;
    CraftOracleVerdict {
        eligible: true,
        target_odds_pct: odds,
        note: format!(
            "Fracture 1.0 elegível ({:.2}% no alvo · {} mods). Dê Divine antes; trava Forgemark.",
            odds, explicit_fracturable_mods
        ),
    }
}

/// Omen of Whittling removes the modifier with the LOWEST modifier level (ilvl), NOT lowest tier number.
pub fn predict_omen_of_whittling_target(mods_with_level: &[(&str, u32)]) -> Option<(String, u32)> {
    mods_with_level
        .iter()
        .min_by_key(|(_, lvl)| *lvl)
        .map(|(txt, lvl)| (txt.to_string(), *lvl))
}

#[derive(Debug, Clone)]
pub struct CorruptionOdds {
    pub sanctify_steps: u32,
    pub vaal_steps: u32,
    pub sanctify_upgrade_pct: f64,
    pub architect_orb_can_add_socket: bool,
    pub summary: String,
}

/// Computes Sanctification (0.80–1.20x, 41 steps) vs Vaal Orb (0.78–1.22x, 45 steps)
/// and Architect's Orb (Double Corruption never adds a socket).
pub fn evaluate_sanctify_vs_vaal_odds(skill_level_mod: i32) -> CorruptionOdds {
    let sanctify_steps = 41u32;
    let vaal_steps = 45u32;
    let mut up_hits = 0u32;
    for step in 80..=120 {
        let mult = step as f64 / 100.0;
        let rolled = (skill_level_mod as f64 * mult).round() as i32;
        if rolled > skill_level_mod {
            up_hits += 1;
        }
    }
    let sanctify_upgrade_pct = ((up_hits as f64 / sanctify_steps as f64) * 1000.0).round() / 10.0;
    let summary = format!(
        "Sanctify (41 passos, 0.80–1.20x): {:.1}% p/ +{} | Vaal (45 passos + socket) | Architect's Orb não dá socket",
        sanctify_upgrade_pct,
        skill_level_mod + 1
    );
    CorruptionOdds {
        sanctify_steps,
        vaal_steps,
        sanctify_upgrade_pct,
        architect_orb_can_add_socket: false,
        summary,
    }
}

// ============================================================================
// Onda 3 — 6 PoE 2 1.0 Community Pain-Point Differentiators (100% GGG ToS-Safe)
// ============================================================================

/// #1: Zero-memory Death Context Snapshot synthesized from `Client.txt` death events
/// crossed with the last scanned Waystone danger mods, area level, and Chaos Resistance.
#[derive(Debug, Clone)]
pub struct DeathContextSnapshot {
    pub zone: String,
    pub area_level: u32,
    pub active_danger_mods: Vec<String>,
    pub effective_res_warning: String,
    pub summary_pt: String,
    pub summary_en: String,
}

pub fn build_death_context_snapshot(
    zone: &str,
    area_level: u32,
    last_waystone_raw: &str,
    chaos_res_pct: i32,
) -> DeathContextSnapshot {
    let scan = scan_waystone_or_tablet(last_waystone_raw);
    let mut dangers: Vec<String> = scan
        .brick_mods
        .iter()
        .chain(scan.warn_mods.iter())
        .map(|h| h.label_en.clone())
        .collect();
    if dangers.is_empty() && area_level >= 65 {
        dangers.push("Unscanned Waystone / Boss Burst".into());
    }
    let has_max_res_drop = last_waystone_raw.to_ascii_lowercase().contains("maximum player resistances");
    let res_warn = if has_max_res_drop {
        "Waystone -Max Res ativo (sua resistência efetiva caiu abaixo de 75%)".to_string()
    } else if area_level >= 55 && chaos_res_pct < 30 {
        format!("Chaos Res baixa ({}%): picos de Caos em Ato 6 / Endgame", chaos_res_pct)
    } else {
        "Sem queda de Max Res detectada — revisar mitigação física/crit/ailments".to_string()
    };
    let joined = if dangers.is_empty() { "nenhum mod crítico".to_string() } else { dangers.join(", ") };
    let summary_pt = format!("Morte em {} (Lv {}) · Mods: {} · {}", zone, area_level, joined, res_warn);
    let summary_en = format!("Death in {} (Lv {}) · Mods: {} · {}", zone, area_level, joined, res_warn);
    DeathContextSnapshot {
        zone: zone.to_string(),
        area_level,
        active_danger_mods: dangers,
        effective_res_warning: res_warn,
        summary_pt,
        summary_en,
    }
}

/// #3: Craft EV & Omen Trap Guard (catches Dextral/Sinistral Necromancy overwrite traps on full P/S).
#[derive(Debug, Clone)]
pub struct CraftEvAndTrapReport {
    pub expected_attempts: f64,
    pub expected_cost_div: f64,
    pub omen_trap_warning_pt: Option<String>,
    pub omen_trap_warning_en: Option<String>,
}

pub fn evaluate_craft_ev_and_omen_traps(
    hit_chance_pct: f64,
    attempt_cost_div: f64,
    open_prefixes: u8,
    open_suffixes: u8,
    omen_name: &str,
) -> CraftEvAndTrapReport {
    let clamped_pct = hit_chance_pct.clamp(0.1, 100.0);
    let expected_attempts = (100.0 / clamped_pct * 10.0).round() / 10.0;
    let expected_cost_div = (expected_attempts * attempt_cost_div.max(0.0) * 100.0).round() / 100.0;
    let low = omen_name.to_ascii_lowercase();
    let (warn_pt, warn_en) = if low.contains("dextral necromancy") && open_suffixes == 0 {
        (
            Some("⚠ ARMADILHA OMEN: Dextral Necromancy SOBRESCREVE um sufixo existente quando S:3/3 (diferente de Exaltation)!".into()),
            Some("⚠ OMEN TRAP: Dextral Necromancy OVERWRITES an existing suffix when S:3/3 (unlike Exaltation)!".into()),
        )
    } else if low.contains("sinistral necromancy") && open_prefixes == 0 {
        (
            Some("⚠ ARMADILHA OMEN: Sinistral Necromancy SOBRESCREVE um prefixo existente quando P:3/3 (diferente de Exaltation)!".into()),
            Some("⚠ OMEN TRAP: Sinistral Necromancy OVERWRITES an existing prefix when P:3/3 (unlike Exaltation)!".into()),
        )
    } else if low.contains("sanctification") {
        (
            Some("⚠ TRAVA PERMANENTE: Omen of Sanctification trava o item (0.80–1.20x direto, sem divine prévio).".into()),
            Some("⚠ PERMANENT LOCK: Omen of Sanctification locks the item (direct 0.80–1.20x, no prior divine).".into()),
        )
    } else {
        (None, None)
    };
    CraftEvAndTrapReport {
        expected_attempts,
        expected_cost_div,
        omen_trap_warning_pt: warn_pt,
        omen_trap_warning_en: warn_en,
    }
}

/// #4: 1-Key Single-Action Chat Commands (strictly 1 keypress = 1 server action, 100% GGG ToS compliant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickChatCommand {
    Hideout,
    Kingsmarch,
    Exit,
    Dnd,
}

#[inline]
pub fn format_single_action_chat_cmd(cmd: QuickChatCommand) -> &'static str {
    match cmd {
        QuickChatCommand::Hideout => "/hideout",
        QuickChatCommand::Kingsmarch => "/kingsmarch",
        QuickChatCommand::Exit => "/exit",
        QuickChatCommand::Dnd => "/dnd",
    }
}

/// #5: Act 5–6 Survival & Chaos Guard (surfaces cumulative res penalty + Act 6 Chaos Res spike).
#[derive(Debug, Clone)]
pub struct ActSurvivalAlert {
    pub act: u8,
    pub res_penalty_pct: i32,
    pub chaos_warning: bool,
    pub msg_pt: String,
    pub msg_en: String,
}

pub fn evaluate_act_survival_guard(act: u8, area_level: u32) -> Option<ActSurvivalAlert> {
    if act < 5 && area_level < 55 {
        return None;
    }
    let eff_act = if area_level >= 65 { 6 } else { act.clamp(5, 6) };
    let penalty = -(eff_act as i32) * 10;
    let chaos_warning = eff_act >= 6 || area_level >= 58;
    let msg_pt = if chaos_warning {
        format!("Ato {} (Lv {}): penalidade {}% Res Elemental · Alerta de Dano de Caos (busque >= 30% Chaos Res)!", eff_act, area_level, penalty)
    } else {
        format!("Ato {} (Lv {}): penalidade {}% Res Elemental · Revise resistências antes do boss.", eff_act, area_level, penalty)
    };
    let msg_en = if chaos_warning {
        format!("Act {} (Lv {}): {}% Ele Res penalty · Chaos Damage spike warning (aim for >= 30% Chaos Res)!", eff_act, area_level, penalty)
    } else {
        format!("Act {} (Lv {}): {}% Ele Res penalty · Recheck elemental resistances before boss.", eff_act, area_level, penalty)
    };
    Some(ActSurvivalAlert {
        act: eff_act,
        res_penalty_pct: penalty,
        chaos_warning,
        msg_pt,
        msg_en,
    })
}

#[cfg(test)]
mod onda3_tests {
    use super::*;

    #[test]
    fn test_onda3_death_context_omen_traps_quick_chat_and_act_guard() {
        let ws = "Item Class: Waystones\nRarity: Rare\n-14% maximum Player Resistances\nMonsters Penetrate 15% Elemental Resistances\n";
        let snap = build_death_context_snapshot("Crypt T15", 79, ws, 10);
        assert!(!snap.active_danger_mods.is_empty());
        assert!(snap.effective_res_warning.contains("-Max Res"));

        let trap = evaluate_craft_ev_and_omen_traps(25.0, 12.0, 1, 0, "Omen of Dextral Necromancy");
        assert!((trap.expected_attempts - 4.0).abs() < 0.01);
        assert!((trap.expected_cost_div - 48.0).abs() < 0.01);
        assert!(trap.omen_trap_warning_pt.as_deref().unwrap_or("").contains("SOBRESCREVE"));

        assert_eq!(format_single_action_chat_cmd(QuickChatCommand::Hideout), "/hideout");
        assert_eq!(format_single_action_chat_cmd(QuickChatCommand::Kingsmarch), "/kingsmarch");

        assert!(evaluate_act_survival_guard(2, 20).is_none());
        let act6 = evaluate_act_survival_guard(6, 60).expect("Act 6 must trigger Chaos Guard");
        assert_eq!(act6.res_penalty_pct, -60);
        assert!(act6.chaos_warning);
    }
}
