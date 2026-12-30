#![allow(dead_code)]
//! Embedded PoE 2 1.0+ Knowledge Base (PT-BR & EN):
//! Endgame Cheat-Sheets, 32+ Distilled Emotions Anoints, Campaign Acts 1-6,
//! Statlas 1.0 Map Reference, Build/PoB2 Presets, Regex Presets, and Sample Items.

use crate::affix_db;
use crate::json_mini::JVal;

pub fn endgame_cheatsheets(lang: &str) -> JVal {
    if lang == "en" {
        JVal::arr(vec![
            JVal::obj(vec![
                ("title", JVal::str_v("Trial of the Sekhemas (Honour)")),
                ("summary", JVal::str_v("Stack Honour Resistance (cap 75%) and Max Honour relics before Floor 3–4.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Avoid: Afflictions that remove Honour on hit, -40% MS, or blind room rewards."),
                    JVal::str_v("Priority Boons: +40% MS (Hare Foot), +50% Damage, Merchant 50% discount."),
                    JVal::str_v("Always keep 1 Thawing Charm or Anti-Poison charm for Zarokh / Scorpion."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Trial of Chaos (Ultimatum)")),
                ("summary", JVal::str_v("Pick arena hazards you can out-move; never stack Ruin + Petrification.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Safe picks: Blood Globules, Lightning Storm Rings, Escalating Monster Life."),
                    JVal::str_v("Dangerous: Impending Doom + Stalking Shade + -Max Resistances."),
                    JVal::str_v("Soul Cores & Vaal Fate rewards scale heavily at 10-trial inscribed keys."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Statlas & Waystones (PoE 2 1.0.1)")),
                ("summary", JVal::str_v("S-Tier open layouts: Sandspit, Savannah, Steppe, Blooming Field, Rustbowl.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Socket up to 3 Precursor Tablets directly in the Map Device (10 uses each) before juicing T15–T16 Waystones."),
                    JVal::str_v("Never run 'Cannot Regenerate' + '-Max Res' together on T15+; use F11 Stash Regex."),
                    JVal::str_v("Corrupt high-roll T15 Waystones to hit T16 or 8-mod maximum monster density."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Pinnacle Bosses & Charms")),
                ("summary", JVal::str_v("Swap Charms before entering Citadels and Arbiter of Ash.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Arbiter of Ash: Cap Fire Res 75%+ and bring Dousing Charm + high Movement Speed."),
                    JVal::str_v("Count Geonor / Cold Citadels: Thawing Charm prevents lethal Freeze chains."),
                    JVal::str_v("King in the Mists / Ritual: Amethyst Charm + Chaos Res >= 40%."),
                ])),
            ]),
        ])
    } else {
        JVal::arr(vec![
            JVal::obj(vec![
                ("title", JVal::str_v("Trial of the Sekhemas (Honra)")),
                ("summary", JVal::str_v("Priorize Relíquias de Honour Resistance (cap 75%) e Max Honour antes dos Andares 3–4.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Evite: Aflições de perda de Honra por hit, -40% MS ou ocultar recompensas das salas."),
                    JVal::str_v("Boons prioritários: +40% MS (Hare Foot), +50% Dano, 50% desconto no Mercador."),
                    JVal::str_v("Leve sempre Thawing Charm ou Anti-Poison para o Escorpião / Zarokh."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Trial of Chaos (Ultimatum)")),
                ("summary", JVal::str_v("Escolha perigos de arena fáceis de desviar; nunca acumule Ruin + Petrificação.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Escolhas seguras: Blood Globules, Anéis de Raio, Vida dos Monstros."),
                    JVal::str_v("Perigosos: Impending Doom + Stalking Shade + -Max Resistances."),
                    JVal::str_v("Soul Cores e fragmentos do Trialmaster escalam muito em chaves de 10 rodadas."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Statlas & Waystones (PoE 2 1.0.1)")),
                ("summary", JVal::str_v("Mapas S-Tier abertos: Sandspit, Savannah, Steppe, Blooming Field, Rustbowl.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Encaixe até 3 Precursor Tablets diretamente no Map Device (10 usos cada) antes de rodar Waystones T15–T16."),
                    JVal::str_v("Nunca rode 'Sem Regeneração' + '-Max Res' juntos em T15+; use F11 Regex no Baú."),
                    JVal::str_v("Corrompa T15 fortes para buscar T16 ou densidade máxima de 8 mods."),
                ])),
            ]),
            JVal::obj(vec![
                ("title", JVal::str_v("Pinnacle Bosses & Charms")),
                ("summary", JVal::str_v("Troque os Charms antes de entrar nas Cidadelas e no Arbiter of Ash.")),
                ("bullets", JVal::arr(vec![
                    JVal::str_v("Arbiter of Ash: Fire Res 75%+ obrigatória, Dousing Charm e alta velocidade de movimento."),
                    JVal::str_v("Conde Geonor / Cidadelas de Gelo: Thawing Charm evita Freeze letal."),
                    JVal::str_v("King in the Mists / Ritual: Amethyst Charm + Chaos Res >= 40%."),
                ])),
            ]),
        ])
    }
}

pub fn default_anoints() -> JVal {
    affix_db::full_anoints_db()
}

pub fn campaign_acts() -> JVal {
    let reward = |id: &str, boss: &str, rew: &str, hint: &str, ug: bool| {
        JVal::obj(vec![
            ("id", JVal::str_v(id)),
            ("boss", JVal::str_v(boss)),
            ("reward", JVal::str_v(rew)),
            ("hint", JVal::str_v(hint)),
            ("is_underground", JVal::bool_v(ug)),
        ])
    };
    let zone = |en: &str, pt: &str, rews: Vec<JVal>, mc: Option<(&str, bool, &str)>| {
        let mut entries = vec![
            ("names", JVal::obj(vec![("en", JVal::str_v(en)), ("pt_br", JVal::str_v(pt))])),
            ("permanent_rewards", JVal::arr(rews)),
        ];
        if let Some((title, rev, warn)) = mc {
            entries.push((
                "multi_choice_quest",
                JVal::obj(vec![
                    ("title", JVal::str_v(title)),
                    ("reversible", JVal::bool_v(rev)),
                    ("warning", JVal::str_v(warn)),
                ]),
            ));
        }
        JVal::obj(entries)
    };

    JVal::arr(vec![
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 1 — Ogham")),
            ("resistance_penalty", JVal::int(0)),
            ("zones", JVal::arr(vec![
                zone("Clearfell", "Clearfell", vec![reward("a1_beira", "Beira of the Rotten Pack", "+10% Cold Resistance", "Norte da zona — permanente!", false)], None),
                zone("Freythorn", "Freythorn", vec![reward("a1_freythorn_king_in_the_mists", "The King in the Mists", "+30 Spirit (Permanente)", "Complete os 4 altares de Ritual.", false)], None),
                zone("Ogham Farmlands", "Fazendas de Ogham", vec![reward("a1_una_lute", "Una's Lute", "+2 Weapon Set Passive Points", "Pegue o alaúde na cabana destruída e entregue para Una.", false)], None),
                zone("Ogham Manor", "Mansão de Ogham", vec![reward("a1_candlemass", "Candlemass, the Living Rite", "+20 Maximum Life", "Sala lateral no 1º andar da Mansão.", false)], None),
            ])),
        ]),
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 2 — Vastiri Desert")),
            ("resistance_penalty", JVal::int(-10)),
            ("zones", JVal::arr(vec![
                zone("Keth", "Keth", vec![reward("a2_kabala", "Kabala, Constrictor Queen", "+2 Weapon Set Passive Points", "Poço central em Keth.", false)], None),
                zone("Valley of the Titans", "Vale dos Titãs", vec![], Some(("Relíquias de Medallion", true, "Escolha entre +30% Charm Charges ou +15% Mana Recovery (pode trocar no altar)."))),
                zone("Deshar", "Deshar", vec![
                    reward("a2_letter", "Final Letter", "+2 Weapon Set Passive Points", "Entregue para Shambrin na Caravana.", false),
                    reward("a2_garukhan", "Sisters of Garukhan", "+10% Lightning Resistance", "Santuário nas Torres de Deshar.", false),
                ], None),
            ])),
        ]),
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 3 — Utzaal")),
            ("resistance_penalty", JVal::int(-20)),
            ("zones", JVal::arr(vec![
                zone("Jungle Ruins", "Ruínas da Selva", vec![reward("a3_silverfist", "Mighty Silverfist", "+2 Weapon Set Passive Points", "Cuidado com o slam físico letal.", false)], None),
                zone("The Azak Bog", "Pântano de Azak", vec![reward("a3_azaks_bog_ignagduk", "Ignagduk, the Bog Witch", "+30 Spirit (Permanente)", "Essencial para todas as builds.", false)], None),
                zone("The Venom Crypts", "Criptas de Veneno", vec![], Some(("Venom Draught (Servi)", false, "IRREVERSÍVEL: escolha Stun Threshold, Elemental Ailment Threshold ou Mana Regen."))),
                zone("Jiquani's Machinarium", "Maquinário de Jiquani", vec![reward("a3_blackjaw", "Blackjaw, the Remnant", "+10% Fire Resistance", "Sala lateral de fogo no Maquinário.", true)], None),
            ])),
        ]),
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 4 — Arquipélago Karui (Kingsmarch)")),
            ("resistance_penalty", JVal::int(-30)),
            ("zones", JVal::arr(vec![
                zone("Kingsmarch / Ngamakanui", "Kingsmarch / Ngamakanui", vec![reward("a4_passives", "Bosses das Ilhas Karui", "+4 Weapon Set Passive Points", "Complete as ilhas principais de Ngamakanui antes de zarpar ao Ato 5.", false)], None),
                zone("Whakapanu Island", "Ilha Whakapanu", vec![reward("a4_res_shrine", "Santuário Elemental Karui", "+10% All Elemental Resistances", "Compensa parte da penalidade de -30% do Ato 4.", false)], None),
            ])),
        ]),
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 5 — Oriath & Cripta Corrompida")),
            ("resistance_penalty", JVal::int(-40)),
            ("zones", JVal::arr(vec![
                zone("Blighted Crypt", "Cripta Corrompida", vec![reward("a5_blighted_crypt_spirit", "Guardião da Cripta", "+40 Spirit (Total 100 Campanha)", "Completa os 100 de Spirit base da campanha PoE 2 1.0.", true)], None),
                zone("Oriath Square", "Praça de Oriath", vec![reward("a5_oriath_passives", "Tribunal de Oriath", "+2 Weapon Set Passive Points", "Chefe opcional no pátio norte de Oriath.", false)], None),
            ])),
        ]),
        JVal::obj(vec![
            ("name", JVal::str_v("Ato 6 — Convergência & Endgame Atlas")),
            ("resistance_penalty", JVal::int(-60)),
            ("zones", JVal::arr(vec![
                zone("The Ziggurat Refuge", "Refúgio do Zigurate", vec![reward("a6_convergence_trial", "Guardião da Convergência", "+2 Passive Points & Atlas Unlock", "Ao concluir o Ato 6, a penalidade elemental fixa em -60% nos Mapas.", false)], None),
            ])),
        ]),
    ])
}

pub fn default_regex_presets() -> JVal {
    JVal::arr(vec![
        JVal::obj(vec![
            ("id", JVal::str_v("waystone_safe")),
            ("title", JVal::str_v("Waystones Seguros (<=50 chars)")),
            ("regex", JVal::str_v("!\"cannot regen|less recovery|penetrates\"")),
            ("description", JVal::str_v("Filtra Waystones sem mods letais dentro do teto de 50 chars.")),
        ]),
        JVal::obj(vec![
            ("id", JVal::str_v("waystone_8mod_juice")),
            ("title", JVal::str_v("Waystones 8-Mod / Delirium / Breach")),
            ("regex", JVal::str_v("\"delirium|breach|ritual|pack size\"")),
            ("description", JVal::str_v("Destaca Waystones e Precursor Tablets com alto juice.")),
        ]),
        JVal::obj(vec![
            ("id", JVal::str_v("vendor_build")),
            ("title", JVal::str_v("Vendor / NPC (MS, Spirit, +Gem, Vida)")),
            ("regex", JVal::str_v("\"movement|spirit|level of all|sockets: s\"")),
            ("description", JVal::str_v("Destaca botas MS, Spirit, +Skill Level e Sockets no NPC.")),
        ]),
        JVal::obj(vec![
            ("id", JVal::str_v("stash_salvage")),
            ("title", JVal::str_v("Stash — Salvage & Quality")),
            ("regex", JVal::str_v("\"sockets: s|quality: \\+\"")),
            ("description", JVal::str_v("Destaca itens para Salvage Bench (Artificer/Quality).")),
        ]),
    ])
}

pub fn build_presets() -> JVal {
    JVal::arr(vec![
        JVal::obj(vec![("id", JVal::str_v("la_deadeye")), ("name", JVal::str_v("Lightning Arrow Deadeye")), ("class", JVal::str_v("Ranger")), ("focus", JVal::str_v("Bow DPS · MS · Lightning · Evasion"))]),
        JVal::obj(vec![("id", JVal::str_v("spark_stormweaver")), ("name", JVal::str_v("Archmage Spark Stormweaver")), ("class", JVal::str_v("Sorceress")), ("focus", JVal::str_v("Mana · +Gem Lvl · Cast Speed · ES"))]),
        JVal::obj(vec![("id", JVal::str_v("minion_infernalist")), ("name", JVal::str_v("Arsonist Minion Infernalist")), ("class", JVal::str_v("Witch")), ("focus", JVal::str_v("Spirit · +Minion Lvl · Life · Fire Res"))]),
        JVal::obj(vec![("id", JVal::str_v("invoker_monk")), ("name", JVal::str_v("Ice Strike / Tempest Invoker")), ("class", JVal::str_v("Monk")), ("focus", JVal::str_v("Quarterstaff DPS · Crit · Spirit · ES/EV"))]),
        JVal::obj(vec![("id", JVal::str_v("titan_slam")), ("name", JVal::str_v("Hammer of the Gods Titan")), ("class", JVal::str_v("Warrior")), ("focus", JVal::str_v("2H Mace Phys · Life · Armour · Stun"))]),
        JVal::obj(vec![("id", JVal::str_v("gemling_stacker")), ("name", JVal::str_v("Attribute Stacker Gemling")), ("class", JVal::str_v("Mercenary")), ("focus", JVal::str_v("All Attributes · Attack Speed · All Res"))]),
    ])
}

pub fn sample_items() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "Crossbow Rara T1",
            "Item Class: Crossbows\nRarity: Rare\nStorm Bolter\nDyad Crossbow\n--------\nPhysical Damage: 92-168\nElemental Damage: 55-110\nAttacks per Second: 1.65\n--------\nItem Level: 81\n--------\n+96 to maximum Life\n+38% to Lightning Resistance\n+12% increased Light Radius\n",
        ),
        (
            "Waystone T15 Letal",
            "Item Class: Waystones\nRarity: Rare\nDread Passage\nWaystone (Tier 15)\n--------\nWaystone Tier: 15\n--------\nPlayers cannot Regenerate Life, Mana or Energy Shield\nMonsters Penetrate 15% Elemental Resistances\nPatches of Burning Ground\n",
        ),
        (
            "Amulet +Spirit",
            "Item Class: Amulets\nRarity: Rare\nSolar Torque\nSolar Amulet\n--------\nItem Level: 82\n--------\n+42 to Spirit\n+88 to maximum Life\n+22% to all Elemental Resistances\n+19% to Chaos Resistance\n",
        ),
    ]
}

/// PoE 2 1.0.1 Endgame Reference (Trial of the Sekhemas, Trial of Chaos, 75-pt Atlas, Castles & Strongholds).
pub fn endgame_101_reference() -> JVal {
    JVal::obj(vec![
        ("atlas_max_points", JVal::uint(75)),
        ("waystone_max_tier", JVal::uint(16)),
        ("castles_count_min", JVal::uint(100)),
        ("sekhema", JVal::obj(vec![
            ("currency", JVal::str_v("Sacred Water")),
            ("chase_drop", JVal::str_v("Time-Lost Jewels")),
            ("boss", JVal::str_v("Zarokh, the Temporal")),
            ("honour_res_cap", JVal::uint(75)),
        ])),
        ("trial_of_chaos", JVal::obj(vec![
            ("chase_drop", JVal::str_v("Soul Cores")),
            ("boss", JVal::str_v("Trialmaster")),
            ("max_trials", JVal::uint(10)),
        ])),
        ("atlas_features", JVal::arr(vec![
            JVal::str_v("Overseer Tablets"),
            JVal::str_v("Strongholds"),
            JVal::str_v("100+ Castles"),
            JVal::str_v("Waystones T1-T16"),
        ])),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_endgame_101_sekhema_chaos_atlas75_data() {
        let eg = endgame_101_reference();
        assert_eq!(eg.get_u64("atlas_max_points"), Some(75));
        assert_eq!(eg.get_u64("waystone_max_tier"), Some(16));
        assert!(eg.get_u64("castles_count_min").unwrap_or(0) >= 100);
        let s = eg.to_json();
        assert!(s.contains("Time-Lost Jewels") && s.contains("Sacred Water"));
        assert!(s.contains("Soul Cores") && s.contains("Trialmaster"));
        assert!(s.contains("Overseer Tablets") && s.contains("Strongholds"));
    }

    #[test]
    fn test_endgame_post_031_map_device_tablets_and_regex_syntax() {
        let en = endgame_cheatsheets("en").to_json();
        let pt = endgame_cheatsheets("pt_br").to_json();
        assert!(!en.contains("overlapping Towers"));
        assert!(!pt.contains("Torres sobrepostas"));
        assert!(en.contains("Map Device"));
        assert!(pt.contains("Map Device"));

        let presets = default_regex_presets().to_json();
        assert!(presets.contains("!\\\"cannot regen"), "Expected ! outside quotes in presets: {}", presets);
        assert!(!presets.contains("\\\"!cannot regen"));
    }
}
