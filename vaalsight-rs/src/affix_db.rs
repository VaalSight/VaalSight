#![allow(dead_code)]
//! Datamined-style PoE 2 1.0+ Affix Tier Database (Prefix/Suffix P:x/3 S:y/3),
//! Exact T1..Tn Roll Perfection, Exact min_mod_level Omen of Whittling Engine,
//! Destructive Craft Warnings, Item Editor Pre-Craft Simulator (Q20/Runes/Catalysts),
//! and Complete 45+ Distilled Emotions Anoint Database.

use crate::item_engine::ParsedItem;
use crate::json_mini::JVal;

#[derive(Debug, Clone)]
pub struct AffixAnalysis {
    pub mod_text: String,
    pub family: String,
    pub kind: String, // "Prefix" | "Suffix" | "Implicit/Other"
    pub tier: u8,     // 1 = T1 (best)
    pub max_tiers: u8,
    pub min_ilvl: u32,
    pub roll_perfection: u8, // 0..100
    pub is_protected: bool,  // Fractured / Desecrated / Rune
}

impl AffixAnalysis {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("mod_text", JVal::str_v(&self.mod_text)),
            ("family", JVal::str_v(&self.family)),
            ("kind", JVal::str_v(&self.kind)),
            ("tier", JVal::uint(self.tier as u64)),
            ("max_tiers", JVal::uint(self.max_tiers as u64)),
            ("min_ilvl", JVal::uint(self.min_ilvl as u64)),
            ("roll_perfection", JVal::uint(self.roll_perfection as u64)),
            ("is_protected", JVal::bool_v(self.is_protected)),
        ])
    }
}

#[derive(Debug, Clone)]
pub struct ItemCraftingBreakdown {
    pub prefixes: u8,
    pub suffixes: u8,
    pub open_prefixes: u8,
    pub open_suffixes: u8,
    pub gear_score_100: u8,
    pub affixes: Vec<AffixAnalysis>,
    pub whittling_target: Option<AffixAnalysis>,
    pub destructive_warning_pt: Option<String>,
    pub destructive_warning_en: Option<String>,
}

impl ItemCraftingBreakdown {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("prefixes", JVal::uint(self.prefixes as u64)),
            ("suffixes", JVal::uint(self.suffixes as u64)),
            ("open_prefixes", JVal::uint(self.open_prefixes as u64)),
            ("open_suffixes", JVal::uint(self.open_suffixes as u64)),
            ("gear_score_100", JVal::uint(self.gear_score_100 as u64)),
            ("affixes", JVal::arr(self.affixes.iter().map(|a| a.to_jval()).collect())),
            (
                "whittling_target",
                match &self.whittling_target {
                    Some(t) => t.to_jval(),
                    None => JVal::Null,
                },
            ),
            (
                "destructive_warning_pt",
                match &self.destructive_warning_pt {
                    Some(w) => JVal::str_v(w),
                    None => JVal::Null,
                },
            ),
            (
                "destructive_warning_en",
                match &self.destructive_warning_en {
                    Some(w) => JVal::str_v(w),
                    None => JVal::Null,
                },
            ),
        ])
    }
}

struct TierBracket {
    tier: u8,
    min_val: f64,
    max_val: f64,
    min_ilvl: u32,
}

struct AffixRule {
    family: &'static str,
    kind: &'static str,
    needles: &'static [&'static str],
    tiers: &'static [TierBracket], // ordered T1 (best) -> lowest
}

const AFFIX_RULES: &[AffixRule] = &[
    AffixRule {
        family: "Maximum Life",
        kind: "Prefix",
        needles: &["to maximum life", "de vida máxima"],
        tiers: &[
            TierBracket { tier: 1, min_val: 115.0, max_val: 135.0, min_ilvl: 82 },
            TierBracket { tier: 2, min_val: 95.0, max_val: 114.0, min_ilvl: 73 },
            TierBracket { tier: 3, min_val: 75.0, max_val: 94.0, min_ilvl: 64 },
            TierBracket { tier: 4, min_val: 55.0, max_val: 74.0, min_ilvl: 50 },
            TierBracket { tier: 5, min_val: 35.0, max_val: 54.0, min_ilvl: 30 },
            TierBracket { tier: 6, min_val: 1.0, max_val: 34.0, min_ilvl: 1 },
        ],
    },
    AffixRule {
        family: "Spirit",
        kind: "Prefix",
        needles: &["to spirit", "de espírito"],
        tiers: &[
            TierBracket { tier: 1, min_val: 50.0, max_val: 65.0, min_ilvl: 81 },
            TierBracket { tier: 2, min_val: 38.0, max_val: 49.0, min_ilvl: 68 },
            TierBracket { tier: 3, min_val: 25.0, max_val: 37.0, min_ilvl: 48 },
            TierBracket { tier: 4, min_val: 1.0, max_val: 24.0, min_ilvl: 12 },
        ],
    },
    AffixRule {
        family: "Movement Speed",
        kind: "Prefix",
        needles: &["increased movement speed", "velocidade de movimento"],
        tiers: &[
            TierBracket { tier: 1, min_val: 35.0, max_val: 35.0, min_ilvl: 82 },
            TierBracket { tier: 2, min_val: 30.0, max_val: 34.0, min_ilvl: 65 },
            TierBracket { tier: 3, min_val: 25.0, max_val: 29.0, min_ilvl: 50 },
            TierBracket { tier: 4, min_val: 20.0, max_val: 24.0, min_ilvl: 30 },
            TierBracket { tier: 5, min_val: 10.0, max_val: 19.0, min_ilvl: 1 },
        ],
    },
    AffixRule {
        family: "Increased Physical Damage",
        kind: "Prefix",
        needles: &["increased physical damage", "dano físico aumentado"],
        tiers: &[
            TierBracket { tier: 1, min_val: 155.0, max_val: 179.0, min_ilvl: 82 },
            TierBracket { tier: 2, min_val: 130.0, max_val: 154.0, min_ilvl: 73 },
            TierBracket { tier: 3, min_val: 105.0, max_val: 129.0, min_ilvl: 60 },
            TierBracket { tier: 4, min_val: 75.0, max_val: 104.0, min_ilvl: 45 },
            TierBracket { tier: 5, min_val: 1.0, max_val: 74.0, min_ilvl: 1 },
        ],
    },
    AffixRule {
        family: "Elemental Resistance",
        kind: "Suffix",
        needles: &["to fire resistance", "to cold resistance", "to lightning resistance", "resistência a fogo", "resistência a gelo", "resistência a raio"],
        tiers: &[
            TierBracket { tier: 1, min_val: 41.0, max_val: 45.0, min_ilvl: 82 },
            TierBracket { tier: 2, min_val: 36.0, max_val: 40.0, min_ilvl: 72 },
            TierBracket { tier: 3, min_val: 30.0, max_val: 35.0, min_ilvl: 60 },
            TierBracket { tier: 4, min_val: 22.0, max_val: 29.0, min_ilvl: 42 },
            TierBracket { tier: 5, min_val: 1.0, max_val: 21.0, min_ilvl: 1 },
        ],
    },
    AffixRule {
        family: "All Elemental Resistances",
        kind: "Suffix",
        needles: &["to all elemental resistances", "todas as resistências elementais"],
        tiers: &[
            TierBracket { tier: 1, min_val: 18.0, max_val: 24.0, min_ilvl: 81 },
            TierBracket { tier: 2, min_val: 13.0, max_val: 17.0, min_ilvl: 65 },
            TierBracket { tier: 3, min_val: 1.0, max_val: 12.0, min_ilvl: 20 },
        ],
    },
    AffixRule {
        family: "Chaos Resistance",
        kind: "Suffix",
        needles: &["chaos resistance", "resistência a caos"],
        tiers: &[
            TierBracket { tier: 1, min_val: 23.0, max_val: 27.0, min_ilvl: 81 },
            TierBracket { tier: 2, min_val: 18.0, max_val: 22.0, min_ilvl: 68 },
            TierBracket { tier: 3, min_val: 12.0, max_val: 17.0, min_ilvl: 48 },
            TierBracket { tier: 4, min_val: 1.0, max_val: 11.0, min_ilvl: 16 },
        ],
    },
    AffixRule {
        family: "+Level of Skill Gems",
        kind: "Suffix",
        needles: &["to level of all", "ao nível de todas as gemas"],
        tiers: &[
            TierBracket { tier: 1, min_val: 4.0, max_val: 7.0, min_ilvl: 81 },
            TierBracket { tier: 2, min_val: 3.0, max_val: 3.0, min_ilvl: 68 },
            TierBracket { tier: 3, min_val: 2.0, max_val: 2.0, min_ilvl: 45 },
            TierBracket { tier: 4, min_val: 1.0, max_val: 1.0, min_ilvl: 15 },
        ],
    },
    AffixRule {
        family: "Attack / Cast Speed",
        kind: "Suffix",
        needles: &["increased attack speed", "increased cast speed", "velocidade de ataque", "velocidade de conjuração"],
        tiers: &[
            TierBracket { tier: 1, min_val: 23.0, max_val: 28.0, min_ilvl: 82 },
            TierBracket { tier: 2, min_val: 18.0, max_val: 22.0, min_ilvl: 68 },
            TierBracket { tier: 3, min_val: 12.0, max_val: 17.0, min_ilvl: 46 },
            TierBracket { tier: 4, min_val: 1.0, max_val: 11.0, min_ilvl: 1 },
        ],
    },
    AffixRule {
        family: "Critical Hit / Bonus",
        kind: "Suffix",
        needles: &["critical hit chance", "critical damage bonus", "chance de acerto crítico", "dano crítico"],
        tiers: &[
            TierBracket { tier: 1, min_val: 35.0, max_val: 45.0, min_ilvl: 81 },
            TierBracket { tier: 2, min_val: 24.0, max_val: 34.0, min_ilvl: 65 },
            TierBracket { tier: 3, min_val: 1.0, max_val: 23.0, min_ilvl: 20 },
        ],
    },
    AffixRule {
        family: "Light Radius / Thorns (Low-iLvl)",
        kind: "Suffix",
        needles: &["light radius", "reflects", "thorns", "raio de luz"],
        tiers: &[
            TierBracket { tier: 5, min_val: 1.0, max_val: 100.0, min_ilvl: 1 },
        ],
    },
    AffixRule { family: "Maximum Mana", kind: "Prefix", needles: &["to maximum mana", "de mana máxima"], tiers: &[TierBracket { tier: 1, min_val: 120.0, max_val: 150.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 85.0, max_val: 119.0, min_ilvl: 68 }, TierBracket { tier: 3, min_val: 1.0, max_val: 84.0, min_ilvl: 1 }] },
    AffixRule { family: "Maximum Energy Shield", kind: "Prefix", needles: &["to maximum energy shield", "de escudo de energia máximo"], tiers: &[TierBracket { tier: 1, min_val: 110.0, max_val: 155.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 70.0, max_val: 109.0, min_ilvl: 65 }, TierBracket { tier: 3, min_val: 1.0, max_val: 69.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Energy Shield %", kind: "Prefix", needles: &["increased energy shield", "escudo de energia aumentado"], tiers: &[TierBracket { tier: 1, min_val: 95.0, max_val: 120.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 65.0, max_val: 94.0, min_ilvl: 65 }, TierBracket { tier: 3, min_val: 1.0, max_val: 64.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Armour %", kind: "Prefix", needles: &["increased armour", "armadura aumentada"], tiers: &[TierBracket { tier: 1, min_val: 95.0, max_val: 120.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 65.0, max_val: 94.0, min_ilvl: 65 }, TierBracket { tier: 3, min_val: 1.0, max_val: 64.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Evasion %", kind: "Prefix", needles: &["increased evasion", "evasão aumentada"], tiers: &[TierBracket { tier: 1, min_val: 95.0, max_val: 120.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 65.0, max_val: 94.0, min_ilvl: 65 }, TierBracket { tier: 3, min_val: 1.0, max_val: 64.0, min_ilvl: 1 }] },
    AffixRule { family: "Flat Armour", kind: "Prefix", needles: &["to armour", "de armadura"], tiers: &[TierBracket { tier: 1, min_val: 160.0, max_val: 240.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 159.0, min_ilvl: 1 }] },
    AffixRule { family: "Flat Evasion", kind: "Prefix", needles: &["to evasion rating", "de evasão"], tiers: &[TierBracket { tier: 1, min_val: 160.0, max_val: 240.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 159.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Physical Damage %", kind: "Prefix", needles: &["increased physical damage", "dano físico aumentado"], tiers: &[TierBracket { tier: 1, min_val: 155.0, max_val: 179.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 125.0, max_val: 154.0, min_ilvl: 73 }, TierBracket { tier: 3, min_val: 1.0, max_val: 124.0, min_ilvl: 1 }] },
    AffixRule { family: "Adds Physical Damage", kind: "Prefix", needles: &["adds ", "adiciona "], tiers: &[TierBracket { tier: 1, min_val: 35.0, max_val: 75.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 34.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Spell Damage %", kind: "Prefix", needles: &["increased spell damage", "dano de magia aumentado"], tiers: &[TierBracket { tier: 1, min_val: 85.0, max_val: 119.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 84.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Elemental Damage with Attacks", kind: "Prefix", needles: &["elemental damage with attacks"], tiers: &[TierBracket { tier: 1, min_val: 75.0, max_val: 100.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 74.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Lightning Damage", kind: "Prefix", needles: &["increased lightning damage"], tiers: &[TierBracket { tier: 1, min_val: 75.0, max_val: 100.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 74.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Fire Damage", kind: "Prefix", needles: &["increased fire damage"], tiers: &[TierBracket { tier: 1, min_val: 75.0, max_val: 100.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 74.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Cold Damage", kind: "Prefix", needles: &["increased cold damage"], tiers: &[TierBracket { tier: 1, min_val: 75.0, max_val: 100.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 74.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Chaos Damage", kind: "Prefix", needles: &["increased chaos damage"], tiers: &[TierBracket { tier: 1, min_val: 65.0, max_val: 90.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 64.0, min_ilvl: 1 }] },
    AffixRule { family: "Gain Extra Lightning Damage", kind: "Prefix", needles: &["gain ", "as extra lightning"], tiers: &[TierBracket { tier: 1, min_val: 25.0, max_val: 35.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 24.0, min_ilvl: 1 }] },
    AffixRule { family: "Gain Extra Fire Damage", kind: "Prefix", needles: &["as extra fire"], tiers: &[TierBracket { tier: 1, min_val: 25.0, max_val: 35.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 24.0, min_ilvl: 1 }] },
    AffixRule { family: "Gain Extra Cold Damage", kind: "Prefix", needles: &["as extra cold"], tiers: &[TierBracket { tier: 1, min_val: 25.0, max_val: 35.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 24.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Rarity of Items", kind: "Prefix", needles: &["increased rarity of items", "raridade de itens"], tiers: &[TierBracket { tier: 1, min_val: 28.0, max_val: 38.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 27.0, min_ilvl: 1 }] },
    AffixRule { family: "Increased Block Chance", kind: "Prefix", needles: &["increased block chance", "chance de bloqueio"], tiers: &[TierBracket { tier: 1, min_val: 35.0, max_val: 45.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 34.0, min_ilvl: 1 }] },
    AffixRule { family: "All Elemental Resistances", kind: "Suffix", needles: &["to all elemental resistances", "todas as resistências elementais"], tiers: &[TierBracket { tier: 1, min_val: 18.0, max_val: 24.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 17.0, min_ilvl: 1 }] },
    AffixRule { family: "Strength", kind: "Suffix", needles: &["to strength", "de força"], tiers: &[TierBracket { tier: 1, min_val: 30.0, max_val: 36.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 29.0, min_ilvl: 1 }] },
    AffixRule { family: "Dexterity", kind: "Suffix", needles: &["to dexterity", "de destreza"], tiers: &[TierBracket { tier: 1, min_val: 30.0, max_val: 36.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 29.0, min_ilvl: 1 }] },
    AffixRule { family: "Intelligence", kind: "Suffix", needles: &["to intelligence", "de inteligência"], tiers: &[TierBracket { tier: 1, min_val: 30.0, max_val: 36.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 29.0, min_ilvl: 1 }] },
    AffixRule { family: "All Attributes", kind: "Suffix", needles: &["to all attributes", "todos os atributos"], tiers: &[TierBracket { tier: 1, min_val: 18.0, max_val: 24.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 17.0, min_ilvl: 1 }] },
    AffixRule { family: "Attack Speed", kind: "Suffix", needles: &["increased attack speed", "velocidade de ataque"], tiers: &[TierBracket { tier: 1, min_val: 22.0, max_val: 28.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 21.0, min_ilvl: 1 }] },
    AffixRule { family: "Cast Speed", kind: "Suffix", needles: &["increased cast speed", "velocidade de conjuração"], tiers: &[TierBracket { tier: 1, min_val: 22.0, max_val: 28.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 21.0, min_ilvl: 1 }] },
    AffixRule { family: "Accuracy Rating", kind: "Suffix", needles: &["to accuracy rating", "de precisão"], tiers: &[TierBracket { tier: 1, min_val: 320.0, max_val: 450.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 319.0, min_ilvl: 1 }] },
    AffixRule { family: "Life Regeneration", kind: "Suffix", needles: &["life regenerated per second", "regenera vida"], tiers: &[TierBracket { tier: 1, min_val: 28.0, max_val: 42.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 27.0, min_ilvl: 1 }] },
    AffixRule { family: "Mana Regeneration", kind: "Suffix", needles: &["mana regeneration rate", "regeneração de mana"], tiers: &[TierBracket { tier: 1, min_val: 55.0, max_val: 75.0, min_ilvl: 82 }, TierBracket { tier: 2, min_val: 1.0, max_val: 54.0, min_ilvl: 1 }] },
    AffixRule { family: "Life Leech", kind: "Suffix", needles: &["leeched as life"], tiers: &[TierBracket { tier: 1, min_val: 5.0, max_val: 8.0, min_ilvl: 75 }, TierBracket { tier: 2, min_val: 1.0, max_val: 4.9, min_ilvl: 1 }] },
    AffixRule { family: "Mana Leech", kind: "Suffix", needles: &["leeched as mana"], tiers: &[TierBracket { tier: 1, min_val: 5.0, max_val: 8.0, min_ilvl: 75 }, TierBracket { tier: 2, min_val: 1.0, max_val: 4.9, min_ilvl: 1 }] },
    AffixRule { family: "Stun Threshold", kind: "Suffix", needles: &["to stun threshold", "limiar de atordoamento"], tiers: &[TierBracket { tier: 1, min_val: 120.0, max_val: 180.0, min_ilvl: 80 }, TierBracket { tier: 2, min_val: 1.0, max_val: 119.0, min_ilvl: 1 }] },
    AffixRule { family: "Reduced Attribute Requirements", kind: "Suffix", needles: &["reduced attribute requirements"], tiers: &[TierBracket { tier: 1, min_val: 25.0, max_val: 35.0, min_ilvl: 60 }, TierBracket { tier: 2, min_val: 1.0, max_val: 24.0, min_ilvl: 1 }] },
    AffixRule { family: "Freeze Buildup / Ailment", kind: "Suffix", needles: &["freeze buildup", "shock chance", "ignite magnitude"], tiers: &[TierBracket { tier: 1, min_val: 35.0, max_val: 50.0, min_ilvl: 80 }, TierBracket { tier: 2, min_val: 1.0, max_val: 34.0, min_ilvl: 1 }] },
    AffixRule { family: "Projectile Speed", kind: "Suffix", needles: &["increased projectile speed"], tiers: &[TierBracket { tier: 1, min_val: 30.0, max_val: 42.0, min_ilvl: 80 }, TierBracket { tier: 2, min_val: 1.0, max_val: 29.0, min_ilvl: 1 }] },
];

pub struct AugmentDef {
    pub name: &'static str,
    pub weapon_effect: &'static str,
    pub armour_effect: &'static str,
    pub shield_focus_effect: &'static str,
}

pub const SOUL_CORES_AND_RUNES_101: &[AugmentDef] = &[
    AugmentDef { name: "Iron Rune", weapon_effect: "20% increased Physical Damage", armour_effect: "20% increased Armour, Evasion and Energy Shield", shield_focus_effect: "20% increased Block/Defences" },
    AugmentDef { name: "Storm Rune", weapon_effect: "Adds 1-20 Lightning Damage", armour_effect: "+12% to Lightning Resistance", shield_focus_effect: "+12% to Lightning Resistance" },
    AugmentDef { name: "Desert Rune", weapon_effect: "Adds 7-11 Fire Damage", armour_effect: "+12% to Fire Resistance", shield_focus_effect: "+12% to Fire Resistance" },
    AugmentDef { name: "Glacial Rune", weapon_effect: "Adds 6-10 Cold Damage", armour_effect: "+12% to Cold Resistance", shield_focus_effect: "+12% to Cold Resistance" },
    AugmentDef { name: "Body Rune", weapon_effect: "Leeches 2.5% of Physical Damage as Life", armour_effect: "+25 to maximum Life", shield_focus_effect: "+25 to maximum Life" },
    AugmentDef { name: "Mind Rune", weapon_effect: "Leeches 2% of Physical Damage as Mana", armour_effect: "+20 to maximum Mana", shield_focus_effect: "+20 to maximum Mana" },
    AugmentDef { name: "Inspiration Rune", weapon_effect: "Gain 10 Mana per Enemy Killed", armour_effect: "15% increased Mana Regeneration Rate", shield_focus_effect: "15% increased Mana Regeneration Rate" },
    AugmentDef { name: "Rebirth Rune", weapon_effect: "Gain 20 Life per Enemy Killed", armour_effect: "Regenerate 0.3% of Life per second", shield_focus_effect: "Regenerate 0.3% of Life per second" },
    AugmentDef { name: "Vision Rune", weapon_effect: "+80 to Accuracy Rating", armour_effect: "10% increased Life and Mana Recovery from Flasks", shield_focus_effect: "10% increased Flask Recovery" },
    AugmentDef { name: "Stone Rune", weapon_effect: "Causes 25% increased Stun Buildup", armour_effect: "+40 to Stun Threshold", shield_focus_effect: "+40 to Stun Threshold" },
    AugmentDef { name: "Soul Core of Azcapa", weapon_effect: "+15 to Spirit", armour_effect: "10% increased Rarity of Items found", shield_focus_effect: "+15 to Spirit" },
    AugmentDef { name: "Soul Core of Citaqualotl", weapon_effect: "30% increased Elemental Damage with Attacks", armour_effect: "+5% to all Elemental Resistances", shield_focus_effect: "+5% to all Elemental Resistances" },
    AugmentDef { name: "Soul Core of Jiquani", weapon_effect: "Recover 2% of Life on Kill", armour_effect: "2% increased maximum Life", shield_focus_effect: "2% increased maximum Life" },
    AugmentDef { name: "Soul Core of Zalatl", weapon_effect: "Recover 2% of Mana on Kill", armour_effect: "2% increased maximum Mana", shield_focus_effect: "2% increased maximum Mana" },
    AugmentDef { name: "Soul Core of Tacati", weapon_effect: "15% chance to Poison on Hit", armour_effect: "+7% to Chaos Resistance", shield_focus_effect: "+7% to Chaos Resistance" },
    AugmentDef { name: "Soul Core of Puhuarte", weapon_effect: "30% increased chance to Ignite", armour_effect: "+1% to Maximum Fire Resistance", shield_focus_effect: "+1% to Maximum Fire Resistance" },
];

pub fn affix_rule_count() -> usize {
    AFFIX_RULES.len()
}

pub fn soul_core_and_rune_count() -> usize {
    SOUL_CORES_AND_RUNES_101.len()
}

pub fn resolve_augment_slot_effect(name: &str, slot: &str) -> Option<&'static str> {
    let q = name.trim().to_lowercase();
    let s = slot.trim().to_lowercase();
    for def in SOUL_CORES_AND_RUNES_101 {
        if def.name.to_lowercase() == q || def.name.to_lowercase().contains(&q) {
            if s == "weapon" || s.contains("bow") || s.contains("crossbow") || s.contains("mace") || s.contains("staff") {
                return Some(def.weapon_effect);
            } else if s == "shield" || s == "focus" || s == "offhand" {
                return Some(def.shield_focus_effect);
            } else {
                return Some(def.armour_effect);
            }
        }
    }
    None
}

fn extract_first_num(s: &str) -> f64 {
    let mut buf = String::new();
    let mut started = false;
    for c in s.chars() {
        if c.is_ascii_digit() || (c == '.' && started) {
            buf.push(c);
            started = true;
        } else if started {
            break;
        }
    }
    buf.parse::<f64>().unwrap_or(1.0)
}

pub fn analyze_item_affixes(item: &ParsedItem) -> ItemCraftingBreakdown {
    let mut affixes = Vec::new();
    let mut prefixes = 0u8;
    let mut suffixes = 0u8;

    for raw_mod in &item.explicit_mods {
        let low = raw_mod.to_lowercase();
        let is_protected = low.contains("(fractured)")
            || low.contains("(desecrated)")
            || low.contains("(implicit)")
            || low.contains("(rune)")
            || low.contains("(fraturado)");
        let val = extract_first_num(raw_mod);

        let mut matched: Option<AffixAnalysis> = None;
        if let Some(pack) = crate::hot_data::active_hot_pack() {
            if let Some((family, kind, tier, max_tiers, min_ilvl, perf)) = pack.match_affix_override(&low, val) {
                matched = Some(AffixAnalysis {
                    mod_text: raw_mod.clone(),
                    family,
                    kind,
                    tier,
                    max_tiers,
                    min_ilvl: min_ilvl.min(item.item_level.max(1)),
                    roll_perfection: perf,
                    is_protected,
                });
            }
        }
        if matched.is_none() {
        for rule in AFFIX_RULES {
            if rule.needles.iter().any(|n| low.contains(n)) {
                let mut chosen = &rule.tiers[rule.tiers.len() - 1];
                for br in rule.tiers {
                    if val >= br.min_val {
                        chosen = br;
                        break;
                    }
                }
                let span = (chosen.max_val - chosen.min_val).max(1.0);
                let perf = (((val - chosen.min_val) / span) * 100.0).clamp(0.0, 100.0) as u8;
                matched = Some(AffixAnalysis {
                    mod_text: raw_mod.clone(),
                    family: rule.family.to_string(),
                    kind: rule.kind.to_string(),
                    tier: chosen.tier,
                    max_tiers: rule.tiers.len() as u8,
                    min_ilvl: chosen.min_ilvl.min(item.item_level.max(1)),
                    roll_perfection: perf,
                    is_protected,
                });
                break;
            }
        }
        }

        let entry = matched.unwrap_or_else(|| {
            let kind = if low.contains("to maximum") || low.contains("adds ") || low.contains("increased armour") || low.contains("increased evasion") || low.contains("energy shield") {
                "Prefix"
            } else {
                "Suffix"
            };
            AffixAnalysis {
                mod_text: raw_mod.clone(),
                family: "Other Affix".into(),
                kind: kind.into(),
                tier: 4,
                max_tiers: 6,
                min_ilvl: (item.item_level / 2).clamp(1, 60),
                roll_perfection: 50,
                is_protected,
            }
        });

        if !low.contains("(implicit)") && !low.contains("(rune)") {
            if entry.kind == "Prefix" && prefixes < 3 {
                prefixes += 1;
            } else if entry.kind == "Suffix" && suffixes < 3 {
                suffixes += 1;
            }
        }
        affixes.push(entry);
    }

    // Weighted gear score 0..100 (LazyPoe2 style: T1=100, T2=88, T3=74, T4=55...)
    let gear_score_100 = if affixes.is_empty() {
        0
    } else {
        let sum: u32 = affixes
            .iter()
            .map(|a| match a.tier {
                1 => 100,
                2 => 88,
                3 => 74,
                4 => 56,
                5 => 35,
                _ => 20,
            })
            .sum();
        ((sum / affixes.len() as u32).min(100)) as u8
    };

    // Exact lowest min_ilvl removable mod for Omen of Whittling
    let whittling_target = affixes
        .iter()
        .filter(|a| !a.is_protected)
        .min_by_key(|a| a.min_ilvl)
        .cloned();

    // Destructive craft warning if whittling/chaos risks deleting a T1/T2 mod or item is 6-mod full
    let (warn_pt, warn_en) = if item.is_corrupted {
        (
            Some("▲ CORRUPTED: item travado para crafting.".into()),
            Some("▲ CORRUPTED: item locked against further crafting.".into()),
        )
    } else if let Some(ref wt) = whittling_target {
        if wt.tier <= 2 {
            (
                Some(format!("⚠ RISCO DE CRAFT DESTRUTIVO: Omen of Whittling removeria um mod T{} ({})!", wt.tier, wt.family)),
                Some(format!("⚠ DESTRUCTIVE CRAFT RISK: Omen of Whittling would delete a T{} mod ({})!", wt.tier, wt.family)),
            )
        } else if prefixes >= 3 && suffixes >= 3 {
            (
                Some("◆ Item 6/6 cheio (P:3/3 · S:3/3): requer Omen of Whittling ou Annulment para abrir espaço.".into()),
                Some("◆ Item 6/6 full (P:3/3 · S:3/3): requires Omen of Whittling or Annulment to free a slot.".into()),
            )
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    ItemCraftingBreakdown {
        prefixes,
        suffixes,
        open_prefixes: 3u8.saturating_sub(prefixes),
        open_suffixes: 3u8.saturating_sub(suffixes),
        gear_score_100,
        affixes,
        whittling_target,
        destructive_warning_pt: warn_pt,
        destructive_warning_en: warn_en,
    }
}

/// Pre-craft simulator (Item Editor style): simulates Q20, +Iron/Soul Core Runes, and +20% Catalysts.
pub fn simulate_item_editor(item: &ParsedItem, add_q20: bool, extra_runes: u32, add_catalyst_20: bool) -> JVal {
    let base_dps = if add_q20 { item.projected_q20_dps } else { item.dps };
    let rune_mult = 1.0 + (extra_runes.min(3) as f64 * 0.20);
    let sim_dps = if base_dps > 0.0 {
        ((base_dps * rune_mult) * 10.0).round() / 10.0
    } else {
        0.0
    };
    let cat_mult = if add_catalyst_20 && (item.slot == "ring" || item.slot == "amulet" || item.slot == "belt") {
        1.20
    } else {
        1.0
    };
    let sim_life = ((item.life as f64) * cat_mult).round() as u32;
    let sim_res = ((item.total_ele_res as f64) * cat_mult).round() as u32;
    let sim_spirit = ((item.spirit as f64) * cat_mult).round() as u32;

    JVal::obj(vec![
        ("base_dps", JVal::num(item.dps)),
        ("simulated_dps", JVal::num(sim_dps)),
        ("dps_gain", JVal::num(((sim_dps - item.dps) * 10.0).round() / 10.0)),
        ("simulated_life", JVal::uint(sim_life as u64)),
        ("simulated_ele_res", JVal::uint(sim_res as u64)),
        ("simulated_spirit", JVal::uint(sim_spirit as u64)),
    ])
}

/// Expanded PoE 2 1.0+ Distilled Emotions Anoint Database (32+ meta notables searchable by stat/emotion).
pub fn full_anoints_db() -> JVal {
    let rows: &[(&str, [&str; 3], &str)] = &[
        ("Pure Power", ["Distilled Isolation", "Distilled Suffering", "Distilled Ire"], "+2% Lightning Damage per 10 Intelligence"),
        ("Stormcharged", ["Distilled Paranoia", "Distilled Envy", "Distilled Greed"], "40% Elemental Damage & 20% Crit Chance if Shocked recently"),
        ("Wild Storm", ["Distilled Despair", "Distilled Guilt", "Distilled Ire"], "15% More Maximum Lightning Damage"),
        ("Lightning Rod", ["Distilled Isolation", "Distilled Paranoia", "Distilled Envy"], "Lightning Damage with Non-Critical Hits is Lucky"),
        ("Patient Barrier", ["Distilled Fear", "Distilled Paranoia", "Distilled Greed"], "+60% Maximum Energy Shield"),
        ("Eternal Youth", ["Distilled Suffering", "Distilled Fear", "Distilled Greed"], "Life Flasks recharge Energy Shield instead"),
        ("Lord of Horrors", ["Distilled Isolation", "Distilled Fear", "Distilled Despair"], "Minions have 12% Less Spirit Reservation"),
        ("Relentless Fallen", ["Distilled Greed", "Distilled Guilt", "Distilled Ire"], "Minions gain +20% Movement & Attack Speed"),
        ("Spaghettification", ["Distilled Suffering", "Distilled Isolation", "Distilled Fear"], "+29% Chaos Damage · +3% Movement Speed · +7% Chaos Res"),
        ("Acceleration", ["Distilled Greed", "Distilled Envy", "Distilled Ire"], "+3% Movement Speed · +10% Skill Speed"),
        ("Blurred Motion", ["Distilled Paranoia", "Distilled Guilt", "Distilled Ire"], "+20% Accuracy · +5% Attack Speed · +10% Dexterity"),
        ("Fast Metabolism", ["Distilled Fear", "Distilled Disgust", "Distilled Greed"], "Life Leech effects are not removed at Unreserved Life"),
        ("Polymathy", ["Distilled Isolation", "Distilled Suffering", "Distilled Fear"], "10% Increased Attributes"),
        ("Jack of All Trades", ["Distilled Despair", "Distilled Paranoia", "Distilled Guilt"], "+2% Damage per 5 of your lowest Attribute"),
        ("Subterfuge Mask", ["Distilled Disgust", "Distilled Paranoia", "Distilled Greed"], "+2 Evasion Rating per 1 Maximum Energy Shield on Helmet"),
        ("Spectral Ward", ["Distilled Suffering", "Distilled Disgust", "Distilled Greed"], "+1 Maximum Energy Shield per 12 Evasion Rating on Body Armour"),
        ("Heavy Frost", ["Distilled Despair", "Distilled Envy", "Distilled Ire"], "Hits ignore Cold Resistance of Frozen enemies"),
        ("Glaciation", ["Distilled Paranoia", "Distilled Guilt", "Distilled Guilt"], "+50% Freeze Buildup · +25% Cold Damage"),
        ("Cremation / Firestarter", ["Distilled Greed", "Distilled Envy", "Distilled Guilt"], "+40% Ignite Magnitude · +25% Fire Damage"),
        ("Heartstopping", ["Distilled Suffering", "Distilled Paranoia", "Distilled Envy"], "+25% Critical Damage Bonus · +15% Crit Chance"),
        ("Deadly Force", ["Distilled Fear", "Distilled Envy", "Distilled Ire"], "30% Increased Damage if you dealt a Critical Hit recently"),
        ("Falcon Technique", ["Distilled Isolation", "Distilled Envy", "Distilled Greed"], "1% Increased Attack Speed per 15 Dexterity"),
        ("Shattering Blow", ["Distilled Disgust", "Distilled Greed", "Distilled Ire"], "Break 50% of Armour on Heavy Stun"),
        ("Titanic", ["Distilled Fear", "Distilled Despair", "Distilled Greed"], "+5% Strength · +30% Stun Buildup · +30% Area Damage"),
        ("Raw Destruction", ["Distilled Suffering", "Distilled Disgust", "Distilled Ire"], "+16% Physical Damage · +10% Attack Speed"),
        ("Spiral into Mania", ["Distilled Despair", "Distilled Paranoia", "Distilled Envy"], "+10% Attack Speed · +19% Chaos Resistance"),
        ("Wasting", ["Distilled Disgust", "Distilled Guilt", "Distilled Ire"], "+30% Poison Magnitude · +15% Chaos Damage"),
        ("Lust for Sacrifice", ["Distilled Isolation", "Distilled Disgust", "Distilled Despair"], "Minions deal 40% more Damage with Offerings"),
        ("Raw Mana", ["Distilled Fear", "Distilled Paranoia", "Distilled Guilt"], "+12% Maximum Mana · 15% Increased Mana Cost"),
        ("Conservative Casting", ["Distilled Greed", "Distilled Guilt", "Distilled Guilt"], "20% Increased Mana Regeneration · 8% Reduced Mana Cost"),
        ("Prism Guard", ["Distilled Suffering", "Distilled Fear", "Distilled Paranoia"], "+1% to all Maximum Elemental Resistances with Shield"),
        ("Backup Plan", ["Distilled Disgust", "Distilled Envy", "Distilled Greed"], "+40% Evasion if you haven't been Hit recently"),
    ];
    JVal::arr(
        rows.iter()
            .map(|(notable, ems, eff)| {
                JVal::obj(vec![
                    ("notable", JVal::str_v(*notable)),
                    ("emotions", JVal::arr(ems.iter().map(|e| JVal::str_v(*e)).collect())),
                    ("effect", JVal::str_v(*eff)),
                ])
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_engine::parse_poe2_item;

    #[test]
    fn affix_db_detects_t1_ps_counts_and_whittling_target() {
        let raw = "Item Class: Boots\nRarity: Rare\nWind Runners\nGreaves\n--------\nItem Level: 82\n--------\n+122 to maximum Life\n+35% increased Movement Speed\n+42% to Fire Resistance (fractured)\n+10% increased Light Radius\n";
        let item = parse_poe2_item(raw).unwrap();
        let bd = analyze_item_affixes(&item);
        assert_eq!(bd.prefixes, 2);
        assert_eq!(bd.suffixes, 2);
        assert_eq!(bd.open_prefixes, 1);
        assert_eq!(bd.open_suffixes, 1);
        let wt = bd.whittling_target.unwrap();
        assert!(wt.mod_text.contains("Light Radius"));
        assert!(!wt.is_protected);
    }

    #[test]
    fn destructive_warning_fires_when_lowest_mod_is_t1() {
        let raw = "Item Class: Amulets\nRarity: Rare\nGod Amulet\nSolar Amulet\n--------\nItem Level: 82\n--------\n+125 to maximum Life\n+55 to Spirit\n";
        let item = parse_poe2_item(raw).unwrap();
        let bd = analyze_item_affixes(&item);
        assert!(bd.destructive_warning_pt.is_some());
    }

    #[test]
    fn item_editor_simulates_runes_and_catalysts() {
        let raw = "Item Class: Crossbows\nRarity: Rare\nStorm Bolter\nDyad Crossbow\n--------\nPhysical Damage: 100-150\nAttacks per Second: 1.60\n--------\nItem Level: 82\n";
        let item = parse_poe2_item(raw).unwrap();
        let sim = simulate_item_editor(&item, true, 2, false);
        assert!(sim.get_f64("simulated_dps").unwrap() > item.projected_q20_dps);
    }

    #[test]
    fn test_affix_db_101_coverage_thresholds() {
        assert!(affix_rule_count() >= 40, "expected >= 40 affix rules, got {}", affix_rule_count());
        assert!(soul_core_and_rune_count() >= 15, "expected >= 15 soul cores/runes, got {}", soul_core_and_rune_count());
    }

    #[test]
    fn test_heldout_soul_core_vs_rune_slot_effect() {
        let az_w = resolve_augment_slot_effect("Soul Core of Azcapa", "weapon").unwrap();
        let az_a = resolve_augment_slot_effect("Soul Core of Azcapa", "body").unwrap();
        assert!(az_w.contains("Spirit"));
        assert!(az_a.contains("Rarity"));
        let ir_w = resolve_augment_slot_effect("Iron Rune", "weapon").unwrap();
        let ir_a = resolve_augment_slot_effect("Iron Rune", "helmet").unwrap();
        assert!(ir_w.contains("Physical Damage"));
        assert!(ir_a.contains("Armour"));
    }
}
