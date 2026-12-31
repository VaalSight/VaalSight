#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod affix_db;
mod backend_linux;
mod backend_macos;
mod companion;
mod crypto_ed25519;
mod data;
#[cfg(target_os = "windows")]
#[allow(dead_code)]
mod deck_ui;
mod dump_tab;
mod economy;
mod hot_data;
#[cfg(target_os = "windows")]
mod hud;
#[cfg(not(target_os = "windows"))]
mod hud {
    #[allow(dead_code)]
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
}
mod i18n;
mod installer;
mod item_engine;
mod json_mini;
mod platform;
mod pob2;
mod poe2;
mod poe2_theme;
mod state;
mod updater;
#[cfg(target_os = "windows")]
mod win32;
#[cfg(not(target_os = "windows"))]
#[allow(dead_code)]
mod win32 {
    pub struct OwnedDc(pub *mut std::ffi::c_void);
    pub struct OwnedGdiObj(pub *mut std::ffi::c_void);
}
mod winhttp;
mod xinput;

use state::AppState;
#[cfg(target_os = "windows")]
use std::sync::{Arc, Mutex};
#[cfg(target_os = "windows")]
use std::thread;
#[cfg(target_os = "windows")]
use std::time::Duration;

fn run_self_test() -> Result<(), String> {
    let st = AppState::new(0);

    // 1. Sample Weapon Analysis + Affix Breakdown + Item Editor Sim
    let samples = data::sample_items();
    let weapon_txt = samples.first().map(|(_, s)| *s).unwrap_or("");
    let dec = item_engine::evaluate_item(
        weapon_txt,
        &st.equipped,
        st.pinned_item.as_ref(),
        &st.league,
        &st.lang,
        Some(&st.build_profile),
    )
    .ok_or_else(|| "sample weapon evaluate_item failed".to_string())?;
    if dec.affix_breakdown.is_none() {
        return Err("affix_breakdown missing".into());
    }
    let sim = affix_db::simulate_item_editor(&dec.item, true, 2, false);
    if sim.get_f64("simulated_dps").unwrap_or(0.0) <= 0.0 {
        return Err("item_editor_sim failed".into());
    }

    // 2. Waystone BRICK + Regex 50-char + EXP Calc + PoB2 Import
    let ws_txt = samples.get(1).map(|(_, s)| *s).unwrap_or("");
    let ws_dec = item_engine::evaluate_item(
        ws_txt,
        &st.equipped,
        None,
        &st.league,
        &st.lang,
        Some(&st.build_profile),
    )
    .ok_or_else(|| "sample waystone evaluate_item failed".to_string())?;
    if ws_dec.verdict != "BRICK" {
        return Err("sample waystone BRICK failed".into());
    }
    let avoid = vec![
        "no_regen".to_string(),
        "less_recovery".to_string(),
        "minus_max_res".to_string(),
        "ele_pen".to_string(),
    ];
    let rx = poe2::build_custom_waystone_regex(&avoid, 50);
    if rx.is_empty() || rx.len() > 50 {
        return Err(format!("custom_regex 50-char failed: {}", rx));
    }
    let (mult, _) = pob2::poe2_exp_multiplier_pct(20, 20);
    if (mult - 100.0).abs() > 0.01 {
        return Err("exp_calc failed".into());
    }
    let prof = pob2::BuildProfile::from_preset_or_text("Arsonist Minion Infernalist");
    if prof.w_spirit <= 1.0 {
        return Err("import_pob failed".into());
    }

    // 3. VaalSight v4.0 Frontier Subsystems Self-Test (i18n, SHA-256, Popover, RePoE 1.0.1, Weapon Set)
    let i18n_keys = i18n::audit_i18n_tables()?;
    if i18n_keys < 25 {
        return Err("i18n key count below threshold".into());
    }
    if updater::sha256_hex(b"abc") != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("sha256 self-test failed".into());
    }
    if pob2::poe2_campaign_res_penalty(7) != -60 {
        return Err("6-act res penalty self-test failed".into());
    }
    if affix_db::affix_rule_count() < 40 || affix_db::soul_core_and_rune_count() < 15 {
        return Err("affix_db 1.0.1 coverage self-test failed".into());
    }
    if data::endgame_101_reference().to_json().is_empty() {
        return Err("endgame_101_reference empty".into());
    }
    let mut st_ws = AppState::new(0);
    if st_ws.cycle_weapon_set() != 2 {
        return Err("weapon set cycle self-test failed".into());
    }

    // 4. VaalSight Frontier Subsystems Self-Test (PoE 2 Design Kit, Hot-Data SHA-256, Dump-Tab, XInput)
    if poe2_theme::rarity_argb("Unique") != 0xFFAF_6025
        || !poe2_theme::ggg_disclaimer(true).contains("Grinding Gear Games")
    {
        return Err("poe2_theme self-test failed".into());
    }
    let hot_json = br#"{"schema_version":"1.0","patch_version":"1.0.1","affix_rules":[],"runes":[]}"#;
    let hot_sha = updater::sha256_hex(hot_json);
    if hot_data::HotDataPack::from_verified_bytes(hot_json, &hot_sha).is_err() {
        return Err("hot_data verified load self-test failed".into());
    }
    let dt_plan = dump_tab::build_dump_tab_plan(
        dump_tab::StashBounds { left: 0, top: 0, width: 480, height: 480 },
        dump_tab::StashTabKind::Standard12x12,
        &[dump_tab::DumpTabItemInput {
            name: "Test Div".into(),
            col: 0,
            row: 0,
            w_cells: 1,
            h_cells: 1,
            median_ex: 180.0,
            hours_listed: 1.0,
        }],
        120.0,
    );
    if dt_plan.jackpot_count != 1 || dt_plan.tos_automated_clicks != 0 {
        return Err("dump_tab self-test failed".into());
    }
    let mut gp_det = xinput::GamepadEdgeDetector::new();
    let gp_act = gp_det.update(&xinput::XINPUT_GAMEPAD {
        wButtons: xinput::XINPUT_GAMEPAD_LEFT_SHOULDER | xinput::XINPUT_GAMEPAD_Y,
        ..Default::default()
    });
    if gp_act != Some(xinput::GamepadAction::PriceCheck) || !gp_det.zero_game_inputs_injected {
        return Err("xinput edge detector self-test failed".into());
    }

    // 5. VaalSight v5.0 Horizon Subsystems Self-Test (Cross-OS, Ed25519 RFC 8032, CVD, poe.ninja, Merchant Anti-Scam, Companion)
    let caps = platform::detect_capabilities_from_env(platform::HostOs::current(), None, None, None, 1920, 1080);
    if platform::clamp_font_px_for_display(10.0, 1280, 800, 1.0) < 12.0 || caps.os.as_str().is_empty() {
        return Err("platform cross-os self-test failed".into());
    }
    let pk_vec1 = crypto_ed25519::decode_hex("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a")
        .ok_or_else(|| "ed25519 pk hex failed".to_string())?;
    let sig_vec1 = crypto_ed25519::decode_hex("e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b")
        .ok_or_else(|| "ed25519 sig hex failed".to_string())?;
    let mut pk_arr = [0u8; 32];
    let mut sig_arr = [0u8; 64];
    pk_arr.copy_from_slice(&pk_vec1);
    sig_arr.copy_from_slice(&sig_vec1);
    if !crypto_ed25519::verify_ed25519(&pk_arr, b"", &sig_arr) {
        return Err("ed25519 rfc8032 self-test failed".into());
    }
    if poe2_theme::rarity_argb_for_mode("Unique", poe2_theme::ColorMode::ColorblindOkabeIto) != poe2_theme::CVD_UNIQUE
        || poe2_theme::rarity_glyph_tag("Rare") != "[R]"
    {
        return Err("okabe-ito cvd self-test failed".into());
    }
    let scam = economy::evaluate_merchant_listing(1.0, "divine", 15.0, 120.0, 82);
    if scam.severity != economy::MerchantScamSeverity::ScamAlert {
        return Err("merchant anti-scam self-test failed".into());
    }
    if !companion::build_companion_status_json(&st.league, env!("CARGO_PKG_VERSION"), caps.os.as_str()).contains("\"read_only\":true") {
        return Err("companion status json self-test failed".into());
    }
    let lin_plan = backend_linux::plan_linux_overlay(Some("wayland-0"), None, Some("hypr"), None, Some("Hyprland"), false);
    let mac_plan = backend_macos::plan_macos_overlay(27);
    if !lin_plan.layer_protocol.contains("zwlr_layer_shell_v1")
        || !mac_plan.tcc_permission_label_en.contains("Device Control and Data Access")
    {
        return Err("cross-os linux/macos backend self-test failed".into());
    }
    let vrx = poe2::build_vendor_regex(&["ms".into(), "spirit".into(), "gem_lvl".into(), "sockets".into()], 50);
    let ehp_endgame = pob2::estimate_effective_hp(2500.0, 1200.0, 3000.0, 2000.0, 135, 20, -60);
    if vrx.is_empty() || vrx.len() > 50 || ehp_endgame <= 3700.0 || poe2::infer_act_and_penalty("Blighted Crypt") != (5, -40) {
        return Err("wave-c pob2/6-act/vendor-regex self-test failed".into());
    }
    let sample_repoe2 = r#"{"Mod1":{"generation_type":"prefix","groups":["Life"],"required_level":82,"stats":[{"id":"base_maximum_life","min":130,"max":149}]}}"#;
    let repoe2_pack = hot_data::HotDataPack::from_repoe2_mods_json(sample_repoe2, "1.0.2")
        .map_err(|_| "wave-d repoe2 normalizer self-test failed".to_string())?;
    if repoe2_pack.affix_rules.len() != 1 || repoe2_pack.sha256.len() != 64 {
        return Err("wave-d repoe2 canonical sha256 self-test failed".into());
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn spawn_xinput_watcher(state: Arc<Mutex<AppState>>) {
    thread::spawn(move || {
        let mut detector = xinput::GamepadEdgeDetector::new();
        loop {
            if let Some(xs) = xinput::poll_xinput_state(0) {
                if let Some(action) = detector.update(&xs.Gamepad) {
                    if let Ok(mut st) = state.lock() {
                        let is_en = st.lang == "en";
                        match action {
                            xinput::GamepadAction::ToggleRadial => {
                                let sec = detector.active_sector.label(is_en);
                                st.set_hud_toast(
                                    if is_en { "◎ VaalSight Radial HUD (LB+RB)" } else { "◎ VaalSight HUD Radial (LB+RB)" },
                                    format!("▸ {}", sec),
                                    if is_en { "RS / D-Pad Select · A Confirm · B Close" } else { "RS / D-Pad Selecionar · A Confirmar · B Fechar" },
                                    "trade",
                                );
                                hud::notify_hud_refresh(&st);
                            }
                            xinput::GamepadAction::SelectSector(sec) => {
                                st.set_hud_toast(
                                    if is_en { "◎ VaalSight Radial HUD" } else { "◎ VaalSight HUD Radial" },
                                    format!("▸ {}", sec.label(is_en)),
                                    if is_en { "Press A to confirm · B to dismiss" } else { "Pressione A p/ confirmar · B p/ fechar" },
                                    "info",
                                );
                                hud::notify_hud_refresh(&st);
                            }
                            xinput::GamepadAction::CycleWeaponSet => {
                                let ws = st.cycle_weapon_set();
                                st.set_hud_toast(
                                    format!("⚔ Weapon Set {}", ws),
                                    if is_en { "Cycled via Controller (LB+Left)." } else { "Alternado via Controle (LB+Esq)." },
                                    poe2_theme::ggg_disclaimer(is_en),
                                    "info",
                                );
                                hud::notify_hud_refresh(&st);
                            }
                            xinput::GamepadAction::DismissOverlay => {
                                st.hud_visible = false;
                                hud::notify_hud_refresh(&st);
                            }
                            xinput::GamepadAction::PriceCheck
                            | xinput::GamepadAction::PinCard
                            | xinput::GamepadAction::ConfirmRadial(_) => {
                                st.set_hud_toast(
                                    if is_en { "◎ Controller Action Ready" } else { "◎ Ação de Controle Ativa" },
                                    if is_en { "Use Ctrl+C / hover item for live Trade2 check." } else { "Copie o item para consulta Trade2 ao vivo." },
                                    poe2_theme::ggg_disclaimer(is_en),
                                    "upgrade",
                                );
                                hud::notify_hud_refresh(&st);
                            }
                        }
                    }
                }
                thread::sleep(Duration::from_millis(40));
            } else {
                // Zero CPU footprint when no XInput gamepad is connected
                thread::sleep(Duration::from_millis(1000));
            }
        }
    });
}

#[cfg(target_os = "windows")]
fn apply_zone_guide_banner(st: &mut AppState, zone: &str, act: u8, pen: i32) {
    let is_en = st.lang == "en";
    let zlow = zone.to_ascii_lowercase();
    let is_atlas = act >= 6
        && (st.area_level >= 65
            || zlow.contains("map")
            || zlow.contains("citadel")
            || zlow.contains("simulacrum")
            || zlow.contains("breach"));
    if is_atlas {
        let ws_note = st
            .last_decision
            .as_ref()
            .and_then(|d| d.waystone_scan.as_ref())
            .map(|w| format!(" · Waystone T{}: {}", w.tier, w.verdict))
            .unwrap_or_default();
        let pb_note = st.last_zone_delta.as_ref().map(|(_, delta, elapsed)| {
            if *delta <= 0 {
                format!(" · PB {}s ({}s)", elapsed, delta)
            } else {
                format!(" · +{}s PB", delta)
            }
        }).unwrap_or_default();
        let objective = if is_en {
            format!("Maps: {} · Deaths: {}{}{}", st.zones_visited, st.death_count, pb_note, ws_note)
        } else {
            format!("Mapas: {} · Mortes: {}{}{}", st.zones_visited, st.death_count, pb_note, ws_note)
        };
        st.zone_guide_bar = Some(crate::state::ZoneGuideBanner {
            title: format!("⚑ Atlas · {}", zone),
            objective,
            bonus_tip: if is_en { "F9 Atlas & Log".into() } else { "F9 Atlas e Log".into() },
            penalty: pen,
        });
        return;
    }
    let guide = poe2::lookup_campaign_zone_guide(zone, act, pen, is_en);
    let rew_done = poe2::zone_hint_reward_id(zone)
        .map(|id| st.completed_rewards.contains(id))
        .unwrap_or(false);
    let title = if is_en {
        format!("⚑ Act {} · {}", act, zone)
    } else {
        format!("⚑ Ato {} · {}", act, zone)
    };
    let bonus_tip = if rew_done {
        if is_en {
            "✓ Permanent bonus already completed (F9).".to_string()
        } else {
            "✓ Bônus permanente já concluído (F9).".to_string()
        }
    } else {
        guide.bonus_tip
    };
    st.zone_guide_bar = Some(crate::state::ZoneGuideBanner {
        title,
        objective: guide.objective,
        bonus_tip,
        penalty: pen,
    });
}

#[cfg(target_os = "windows")]
fn spawn_client_log_watcher(state: Arc<Mutex<AppState>>) {
    thread::spawn(move || {
        let mut tailer = poe2::ClientLogTailer::new();
        let (initial_zone, initial_lvl, initial_area) = tailer.read_initial_context();
        if initial_zone.is_some() || initial_lvl.is_some() || initial_area.is_some() {
            if let Ok(mut st) = state.lock() {
                if let Some((_cname, cls, lvl)) = initial_lvl {
                    st.char_level = lvl;
                    if st.build_profile.source == "preset" && !cls.is_empty() {
                        let mut detected = pob2::BuildProfile::from_preset_or_text(&cls);
                        detected.level = lvl;
                        detected.source = "client-log-auto".to_string();
                        st.active_build = detected.name.clone();
                        st.build_profile = detected;
                    }
                }
                if let Some(al) = initial_area {
                    st.area_level = al;
                }
                if let Some(initial_zone) = initial_zone {
                    let (act, pen) = poe2::infer_act_and_penalty(&initial_zone);
                    st.current_act = act;
                    st.current_penalty = pen;
                    apply_zone_guide_banner(&mut st, &initial_zone, act, pen);
                    st.current_zone = Some(initial_zone);
                    hud::notify_zone_bar_refresh(&st);
                }
            }
            deck_ui::invalidate_deck();
        }
        let mut last_build_mtime = pob2::BuildProfile::latest_build_planner_mtime();
        let mut build_poll_ticks: u32 = 0;
        loop {
            thread::sleep(Duration::from_millis(900));
            build_poll_ticks = build_poll_ticks.wrapping_add(1);
            if build_poll_ticks % 30 == 0 {
                let cur_mtime = pob2::BuildProfile::latest_build_planner_mtime();
                if cur_mtime.is_some() && cur_mtime != last_build_mtime {
                    last_build_mtime = cur_mtime;
                    if let Some(detected) = pob2::BuildProfile::auto_detect_poe2_build_planner_profile() {
                        if let Ok(mut st) = state.lock() {
                            if st.build_profile.source == "preset"
                                || st.build_profile.source == "poe2-buildplanner-auto"
                                || st.build_profile.source == "client-log-auto"
                            {
                                st.active_build = detected.name.clone();
                                st.build_profile = detected;
                                deck_ui::invalidate_deck();
                            }
                        }
                    }
                }
            }
            let events = tailer.poll();
            if events.is_empty() {
                continue;
            }
            if let Ok(mut st) = state.lock() {
                let is_en = st.lang == "en";
                for ev in events {
                    match ev {
                        poe2::LogEvent::ZoneEntered(zone) => {
                            let (act, pen) = poe2::infer_act_and_penalty(&zone);
                            if act > st.current_act {
                                let secs = st.session_start.elapsed().as_secs();
                                let split_lbl = if is_en {
                                    format!("Act {} ({})", act, zone)
                                } else {
                                    format!("Ato {} ({})", act, zone)
                                };
                                st.act_splits.push((split_lbl, secs));
                                st.act_splits.truncate(12);
                            }
                            st.record_zone_transition(&zone, None);
                            st.current_act = act;
                            st.current_penalty = pen;
                            st.zones_visited += 1;
                            apply_zone_guide_banner(&mut st, &zone, act, pen);
                            hud::notify_zone_bar_refresh(&st);
                            st.current_zone = Some(zone);
                            deck_ui::invalidate_deck();
                        }
                        poe2::LogEvent::PlayerLevelUp { name: _, class_name, level } => {
                            st.char_level = level;
                            if st.build_profile.source == "preset" && !class_name.is_empty() {
                                let mut detected = pob2::BuildProfile::from_preset_or_text(&class_name);
                                detected.level = level;
                                detected.source = "client-log-auto".to_string();
                                st.active_build = detected.name.clone();
                                st.build_profile = detected;
                            } else {
                                st.build_profile.level = level;
                            }
                            hud::notify_zone_bar_refresh(&st);
                            deck_ui::invalidate_deck();
                        }
                        poe2::LogEvent::AreaLevel(al) => {
                            st.area_level = al;
                            hud::notify_zone_bar_refresh(&st);
                        }
                        poe2::LogEvent::PlayerDied(msg) => {
                            st.death_count += 1;
                            st.recent_deaths.insert(0, msg);
                            st.recent_deaths.truncate(10);
                        }
                        poe2::LogEvent::TradeWhisper {
                            direction,
                            item,
                            price,
                            currency,
                        } => {
                            if direction == "in" {
                                let _ = st.record_sale(&item, price, &currency);
                                let ref_median_ex = st
                                    .last_price_check
                                    .as_ref()
                                    .filter(|pc| pc.ok && pc.median_ex > 0.0)
                                    .map(|pc| pc.median_ex)
                                    .unwrap_or_else(|| {
                                        let k = item.to_lowercase();
                                        st.economy.rates.get(&k).copied().unwrap_or(0.0)
                                    });
                                let scam_check = if ref_median_ex > 0.0 {
                                    Some(economy::evaluate_merchant_listing(
                                        price,
                                        &currency,
                                        ref_median_ex,
                                        st.economy.div_in_ex,
                                        st.char_level,
                                    ))
                                } else {
                                    None
                                };
                                let (t1, t3, sev) = match scam_check {
                                    Some(ref sc) if sc.severity == economy::MerchantScamSeverity::ScamAlert => (
                                        if is_en {
                                            format!("⚠ ANGE SCAM ALERT · {:.1} {}", price, currency)
                                        } else {
                                            format!("⚠ ALERTA GOLPE ANGE · {:.1} {}", price, currency)
                                        },
                                        sc.warning.clone().unwrap_or_else(|| "Merchant Tab Divine/Exalted mismatch detected!".into()),
                                        "brick",
                                    ),
                                    Some(ref sc) if sc.severity == economy::MerchantScamSeverity::Caution => (
                                        if is_en {
                                            format!("⚠ Trade Check · {:.1} {}", price, currency)
                                        } else {
                                            format!("⚠ Conferir Trade · {:.1} {}", price, currency)
                                        },
                                        sc.warning.clone().unwrap_or_else(|| "Check listing currency before confirming.".into()),
                                        "warn",
                                    ),
                                    _ => (
                                        if is_en {
                                            format!("◆ Trade Offer · {:.1} {}", price, currency)
                                        } else {
                                            format!("◆ Oferta Trade · {:.1} {}", price, currency)
                                        },
                                        if is_en {
                                            "Recorded automatically in Merchant Log (Client.txt).".to_string()
                                        } else {
                                            "Salvo automaticamente no Merchant Log (Client.txt).".to_string()
                                        },
                                        "trade",
                                    ),
                                };
                                st.set_hud_toast(t1, item, t3, sev);
                                hud::notify_hud_refresh(&st);
                            }
                        }
                    }
                }
            }
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    #[cfg(target_os = "windows")]
    if args.iter().any(|a| a == "--uninstall") {
        installer::run_uninstall();
        return;
    }

    #[cfg(target_os = "windows")]
    if args.iter().any(|a| a == "--install") {
        let _ = installer::install_self_to_localappdata(true, true, false);
        return;
    }

    if args.iter().any(|a| a == "--companion") {
        let caps = platform::detect_capabilities_from_env(platform::HostOs::current(), None, None, None, 1920, 1080);
        if let Some(serve_pos) = args.iter().position(|a| a == "--serve") {
            let addr = args
                .get(serve_pos + 1)
                .map(|s| s.as_str())
                .unwrap_or(companion::DEFAULT_COMPANION_ADDR);
            if let Err(e) = companion::run_companion_lan_server(addr, env!("CARGO_PKG_VERSION"), caps.os.as_str()) {
                eprintln!("VAALSIGHT_COMPANION_ERROR: {}", e);
                std::process::exit(1);
            }
            return;
        }
        let status_json = companion::build_companion_status_json("Standard", env!("CARGO_PKG_VERSION"), caps.os.as_str());
        println!("{}", status_json);
        return;
    }

    if args.iter().any(|a| a == "--self-test") {
        match run_self_test() {
            Ok(()) => {
                println!("VAALSIGHT_SELF_TEST_OK");
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("VAALSIGHT_SELF_TEST_FAIL: {}", e);
                std::process::exit(1);
            }
        }
    }

    if let Some(pos) = args.iter().position(|a| a == "--visual-test") {
        #[cfg(feature = "visual-audit")]
        {
            let dir = args
                .get(pos + 1)
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::env::temp_dir().join("vaalsight_visual_audit"));
            #[cfg(target_os = "windows")]
            let mut files = match hud::run_visual_hud_audit(&dir) {
                Ok(mut f) => {
                    match deck_ui::render_deck_audit_pngs(&dir) {
                        Ok(mut deck_files) => f.append(&mut deck_files),
                        Err(e) => {
                            eprintln!("DECK_VISUAL_TEST_FAIL: {}", e);
                            std::process::exit(1);
                        }
                    }
                    f
                }
                Err(e) => {
                    eprintln!("VISUAL_TEST_FAIL: {}", e);
                    std::process::exit(1);
                }
            };
            #[cfg(not(target_os = "windows"))]
            let mut files: Vec<String> = {
                let _ = std::fs::create_dir_all(&dir);
                Vec::new()
            };

            let dump_bmp = dir.join("17_dump_tab_badges.bmp");
            if let Err(e) = dump_tab::render_dump_tab_audit_bmp(&dump_bmp) {
                eprintln!("DUMP_TAB_VISUAL_TEST_FAIL: {}", e);
                std::process::exit(1);
            }
            files.push(dump_bmp.to_string_lossy().into_owned());

            let radial_bmp = dir.join("18_gamepad_radial_hud.bmp");
            if let Err(e) = xinput::render_gamepad_radial_audit_bmp(&radial_bmp) {
                eprintln!("RADIAL_VISUAL_TEST_FAIL: {}", e);
                std::process::exit(1);
            }
            files.push(radial_bmp.to_string_lossy().into_owned());

            for f in files {
                println!("RENDERED: {}", f);
            }
            std::process::exit(0);
        }
        #[cfg(not(feature = "visual-audit"))]
        {
            let _ = pos;
            eprintln!("--visual-test requires building with --features visual-audit");
            std::process::exit(2);
        }
    }

    let _single_guard = match installer::acquire_single_instance() {
        Some(g) => g,
        None => return,
    };

    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            installer::register_arp(&exe, env!("CARGO_PKG_VERSION"));
        }

        let state = Arc::new(Mutex::new(AppState::new(0)));
        spawn_client_log_watcher(Arc::clone(&state));
        spawn_xinput_watcher(Arc::clone(&state));

        let start_minimized = args.iter().any(|a| a == "--minimized");
        hud::run_native_hud_and_tray_loop(state, !start_minimized);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let caps = platform::detect_runtime_capabilities();
        let mut st = AppState::new(0);
        let mut tailer = poe2::ClientLogTailer::new();
        println!(
            "VaalSight v{} ({} / {:?}) — native POSIX overlay & Client.txt watcher active. (Ctrl+C item to evaluate, or use --companion --serve 0.0.0.0:47820)",
            env!("CARGO_PKG_VERSION"),
            caps.os.as_str(),
            caps.display
        );
        #[cfg(target_os = "macos")]
        let mut mac_clip_change_count: i64 = -1;
        #[cfg(target_os = "macos")]
        let mut mac_surface = backend_macos::MacOsOverlaySurface::new(380, 128, 15);
        #[cfg(target_os = "linux")]
        let mut last_lin_clip = String::new();
        #[cfg(target_os = "linux")]
        let mut lin_surface = {
            let plan = backend_linux::plan_linux_overlay(
                std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
                std::env::var("GAMESCOPE_WAYLAND_DISPLAY").ok().as_deref(),
                std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok().as_deref(),
                std::env::var("SWAYSOCK").ok().as_deref(),
                std::env::var("XDG_CURRENT_DESKTOP").ok().as_deref(),
                caps.is_steam_deck,
            );
            let s = backend_linux::LinuxOverlaySurface::new(380, 128, plan);
            if let Ok(mode) = s.present_native() {
                println!("[Overlay] {}", mode);
            }
            s
        };
        loop {
            for ev in tailer.poll() {
                if let poe2::LogEvent::ZoneEntered(zone) = ev {
                    let (act, pen) = poe2::infer_act_and_penalty(&zone);
                    st.record_zone_transition(&zone, None);
                    st.current_act = act;
                    st.current_penalty = pen;
                    st.zones_visited += 1;
                    st.current_zone = Some(zone.clone());
                    println!("[Zone] Act {} · {} (Ele {}%)", act, zone, pen);
                }
            }
            #[cfg(target_os = "macos")]
            if let Some(clip) = backend_macos::poll_macos_clipboard_item(&mut mac_clip_change_count) {
                let prof = st.build_profile.clone();
                if let Some(dec) = item_engine::evaluate_item(&clip, &st.equipped, st.pinned_item.as_ref(), &st.league, &st.lang, Some(&prof)) {
                    let (l1, l2, l3, _) = dec.hud_lines_for_stage(&st.lang, st.colorblind_mode, st.current_act, st.expert_mode);
                    mac_surface.render_card_bgra(&dec.severity, st.colorblind_mode);
                    let _ = mac_surface.present_native_nspanel();
                    println!("[Item] {} | {} | {}", l1, l2, l3);
                    st.last_decision = Some(dec);
                }
            }
            #[cfg(target_os = "linux")]
            if let Some(clip) = backend_linux::read_linux_clipboard_item() {
                if clip != last_lin_clip {
                    last_lin_clip = clip.clone();
                    let prof = st.build_profile.clone();
                    if let Some(dec) = item_engine::evaluate_item(&clip, &st.equipped, st.pinned_item.as_ref(), &st.league, &st.lang, Some(&prof)) {
                        let (l1, l2, l3, _) = dec.hud_lines_for_stage(&st.lang, st.colorblind_mode, st.current_act, st.expert_mode);
                        lin_surface.render_card_bgra(&dec.severity, st.colorblind_mode);
                        println!("[Item] {} | {} | {}", l1, l2, l3);
                        st.last_decision = Some(dec);
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(350));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_main_self_test_suite_passes_end_to_end() {
        run_self_test().expect("main run_self_test must pass cleanly");
    }
}
