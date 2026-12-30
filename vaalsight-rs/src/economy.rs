#![allow(dead_code)]
//! Live Economy & Trade2 Engine v2 (PoE 2 1.0.1 Frontier):
//! - Multi-window RateLimitGovernor (X-Rate-Limit-Policy/Rules/Ip/State + Retry-After + Cloudflare HTML guard)
//! - Instant Buyout (`securable`) default with automatic `available` fallback on zero hits
//! - Sanctified / Mirrored / Corrupted / Fractured / Equipment (`rune_sockets`, DPS, Armour/EV/ES) guardrails
//! - Official GGG zero-auth Currency Exchange CDN parser (`web.poecdn.com/api/currency-exchange/poe2/<hour>`)
//! - Dynamic `/api/trade2/data/stats` fuzzy matcher + pseudo Total Elemental Resistance + Weighted Sum builder
//! - Same-account price-fixer bait deduplication + `<60%` outlier filter.

use crate::item_engine::ParsedItem;
use crate::json_mini::{parse_json, JVal};
use crate::winhttp;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitWindow {
    pub max_hits: u32,
    pub period_secs: u64,
    pub penalty_secs: u64,
    pub current_hits: u32,
    pub active_penalty_secs: u64,
}

#[derive(Debug, Clone)]
pub struct RateLimitGovernor {
    pub blocked_until: Option<Instant>,
    pub last_policy: String,
    pub last_rules: String,
    pub last_state_header: String,
    pub windows: Vec<RateLimitWindow>,
    pub requests_in_window: u32,
    pub window_start: Instant,
}

impl RateLimitGovernor {
    pub fn new() -> Self {
        Self {
            blocked_until: None,
            last_policy: String::new(),
            last_rules: String::new(),
            last_state_header: String::new(),
            windows: Vec::new(),
            requests_in_window: 0,
            window_start: Instant::now(),
        }
    }

    /// Parses GGG multi-window headers, e.g. limits `"5:10:60,15:60:120,30:300:300"`
    /// and state `"4:10:0,15:60:0,12:300:0"`.
    pub fn parse_windows(limit_hdr: Option<&str>, state_hdr: Option<&str>) -> Vec<RateLimitWindow> {
        let mut out = Vec::new();
        let lim_parts: Vec<&str> = limit_hdr
            .map(|s| s.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).collect())
            .unwrap_or_default();
        let st_parts: Vec<&str> = state_hdr
            .map(|s| s.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).collect())
            .unwrap_or_default();

        let count = lim_parts.len().max(st_parts.len());
        for i in 0..count {
            let l_nums: Vec<u64> = lim_parts
                .get(i)
                .map(|s| s.split(':').filter_map(|n| n.trim().parse::<u64>().ok()).collect())
                .unwrap_or_default();
            let s_nums: Vec<u64> = st_parts
                .get(i)
                .map(|s| s.split(':').filter_map(|n| n.trim().parse::<u64>().ok()).collect())
                .unwrap_or_default();
            let max_hits = l_nums.first().copied().unwrap_or(12) as u32;
            let period_secs = l_nums
                .get(1)
                .copied()
                .or_else(|| s_nums.get(1).copied())
                .unwrap_or(60);
            let penalty_secs = l_nums.get(2).copied().unwrap_or(60);
            let current_hits = s_nums.first().copied().unwrap_or(0) as u32;
            let active_penalty_secs = s_nums.get(2).copied().unwrap_or(0);
            out.push(RateLimitWindow {
                max_hits,
                period_secs,
                penalty_secs,
                current_hits,
                active_penalty_secs,
            });
        }
        out
    }

    /// Computes required wait seconds across all active windows (tightest window wins).
    pub fn required_wait_secs(&self) -> u64 {
        let mut worst = 0u64;
        for w in &self.windows {
            if w.active_penalty_secs > 0 {
                worst = worst.max(w.active_penalty_secs);
            } else if w.max_hits > 0 && w.current_hits >= w.max_hits {
                worst = worst.max(w.period_secs.min(60).max(2));
            }
        }
        worst
    }

    pub fn can_request(&mut self) -> Result<(), u64> {
        let now = Instant::now();
        if let Some(until) = self.blocked_until {
            if now < until {
                return Err(until.duration_since(now).as_secs().max(1));
            }
            self.blocked_until = None;
        }
        if now.duration_since(self.window_start) >= Duration::from_secs(60) {
            self.window_start = now;
            self.requests_in_window = 0;
        }
        if self.requests_in_window >= 12 {
            let wait = 60u64.saturating_sub(now.duration_since(self.window_start).as_secs()).max(1);
            return Err(wait);
        }
        self.requests_in_window += 1;
        Ok(())
    }

    pub fn record_response(&mut self, status: u32, state_hdr: Option<&str>, retry_after: Option<u64>) {
        self.record_response_full(status, None, None, None, state_hdr, retry_after);
    }

    pub fn record_response_full(
        &mut self,
        status: u32,
        policy: Option<&str>,
        rules: Option<&str>,
        limits_hdr: Option<&str>,
        state_hdr: Option<&str>,
        retry_after: Option<u64>,
    ) {
        if let Some(p) = policy {
            self.last_policy = p.to_string();
        }
        if let Some(r) = rules {
            self.last_rules = r.to_string();
        }
        if let Some(h) = state_hdr {
            self.last_state_header = h.to_string();
        }
        if limits_hdr.is_some() || state_hdr.is_some() {
            self.windows = Self::parse_windows(limits_hdr, state_hdr);
        }
        let window_wait = self.required_wait_secs();
        if status == 429 {
            let wait = retry_after.unwrap_or(window_wait.max(20)).clamp(5, 180);
            self.blocked_until = Some(Instant::now() + Duration::from_secs(wait));
        } else if window_wait > 0 {
            self.blocked_until = Some(Instant::now() + Duration::from_secs(window_wait.clamp(1, 120)));
        }
    }
}

pub fn is_cloudflare_html_challenge(body: &str) -> bool {
    let t = body.trim_start();
    t.starts_with("<!DOCTYPE") || t.starts_with("<!doctype") || t.starts_with("<html")
}

#[derive(Debug, Clone)]
pub struct ListingRow {
    pub price: f64,
    pub currency: String,
    pub exalted_equiv: f64,
    pub seller: String,
    pub indexed: String,
    pub is_stale_fixer: bool,
}

#[derive(Debug, Clone)]
pub struct PriceCheckResult {
    pub ok: bool,
    pub source: String,
    pub mode: String,
    pub status_used: String,
    pub median_ex: f64,
    pub median_div: f64,
    pub range_low_ex: f64,
    pub range_high_ex: f64,
    pub confidence: String,
    pub filtered_fixers: usize,
    pub deduped_accounts: usize,
    pub total_found: usize,
    pub listings: Vec<ListingRow>,
    pub guardrails_applied: Vec<String>,
    pub error: Option<String>,
}

impl PriceCheckResult {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("ok", JVal::bool_v(self.ok)),
            ("source", JVal::str_v(&self.source)),
            ("mode", JVal::str_v(&self.mode)),
            ("status_used", JVal::str_v(&self.status_used)),
            ("median_ex", JVal::num((self.median_ex * 10.0).round() / 10.0)),
            ("median_div", JVal::num((self.median_div * 100.0).round() / 100.0)),
            ("range_low_ex", JVal::num((self.range_low_ex * 10.0).round() / 10.0)),
            ("range_high_ex", JVal::num((self.range_high_ex * 10.0).round() / 10.0)),
            ("confidence", JVal::str_v(&self.confidence)),
            ("filtered_fixers", JVal::uint(self.filtered_fixers as u64)),
            ("deduped_accounts", JVal::uint(self.deduped_accounts as u64)),
            ("total_found", JVal::uint(self.total_found as u64)),
            (
                "guardrails_applied",
                JVal::arr(self.guardrails_applied.iter().map(JVal::str_v).collect()),
            ),
            (
                "listings",
                JVal::arr(
                    self.listings
                        .iter()
                        .map(|l| {
                            JVal::obj(vec![
                                ("price", JVal::num(l.price)),
                                ("currency", JVal::str_v(&l.currency)),
                                ("exalted_equiv", JVal::num((l.exalted_equiv * 10.0).round() / 10.0)),
                                ("seller", JVal::str_v(&l.seller)),
                                ("indexed", JVal::str_v(&l.indexed)),
                                ("is_stale_fixer", JVal::bool_v(l.is_stale_fixer)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "error",
                match &self.error {
                    Some(e) => JVal::str_v(e),
                    None => JVal::Null,
                },
            ),
        ])
    }
}

/// Deduplicates same-account bait spam (collapses N listings from the same seller into 1 representative median row).
pub fn dedup_same_account_listings(rows: Vec<ListingRow>) -> (Vec<ListingRow>, usize) {
    let mut by_seller: HashMap<String, Vec<ListingRow>> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut deduped_count = 0usize;
    for r in rows {
        let key = r.seller.trim().to_lowercase();
        let norm_key = if key.is_empty() {
            format!("__anon_{}", order.len())
        } else {
            key
        };
        if !by_seller.contains_key(&norm_key) {
            order.push(norm_key.clone());
        }
        by_seller.entry(norm_key).or_default().push(r);
    }
    let mut out = Vec::with_capacity(order.len());
    for k in order {
        if let Some(mut group) = by_seller.remove(&k) {
            if group.len() > 1 {
                deduped_count += group.len() - 1;
                group.sort_by(|a, b| {
                    a.exalted_equiv
                        .partial_cmp(&b.exalted_equiv)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                let mid = group.len() / 2;
                out.push(group.swap_remove(mid));
            } else if let Some(single) = group.into_iter().next() {
                out.push(single);
            }
        }
    }
    (out, deduped_count)
}

/// Deduplicates same-account bait, drops suspicious price-fixers (< 60% of raw median),
/// and computes clean median, p25-p75 range, and confidence.
pub fn filter_price_fixers_and_summarize(
    rows: Vec<ListingRow>,
    div_in_ex: f64,
) -> (f64, f64, f64, f64, String, usize, Vec<ListingRow>) {
    let (mut rows, _deduped) = dedup_same_account_listings(rows);
    if rows.is_empty() {
        return (0.0, 0.0, 0.0, 0.0, "LOW".to_string(), 0, rows);
    }
    rows.sort_by(|a, b| {
        a.exalted_equiv
            .partial_cmp(&b.exalted_equiv)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let raw_med = rows[rows.len() / 2].exalted_equiv;
    let cutoff = raw_med * 0.60;
    let mut fixers = 0usize;
    let mut clean: Vec<f64> = Vec::new();
    let total_rows = rows.len();
    for r in &mut rows {
        if total_rows >= 4 && r.exalted_equiv < cutoff {
            r.is_stale_fixer = true;
            fixers += 1;
        } else {
            clean.push(r.exalted_equiv);
        }
    }
    if clean.is_empty() {
        clean.push(raw_med);
    }
    let n = clean.len();
    let median_ex = clean[n / 2];
    let low_ex = clean[n / 4];
    let high_ex = clean[(n * 3 / 4).min(n - 1)];
    let median_div = if div_in_ex > 0.0 { median_ex / div_in_ex } else { 0.0 };
    let confidence = if n >= 8 {
        "HIGH"
    } else if n >= 3 {
        "MEDIUM"
    } else {
        "LOW"
    };
    (median_ex, median_div, low_ex, high_ex, confidence.to_string(), fixers, rows)
}

fn map_item_to_trade2_category(item: &ParsedItem) -> Option<&'static str> {
    let cls = item.item_class.to_lowercase();
    let name = item.name.to_lowercase();
    if cls.contains("mana flask") || name.contains("mana flask") {
        return Some("flask.mana");
    }
    if cls.contains("life flask") || name.contains("life flask") {
        return Some("flask.life");
    }
    if cls.contains("charm") || name.contains("charm") {
        return Some("flask.charm");
    }
    if cls.contains("buckler") {
        return Some("armour.buckler");
    }
    if cls.contains("targe") || cls.contains("tower shield") || cls.contains("crest shield") {
        return Some("armour.shield");
    }
    match item.slot.as_str() {
        "weapon" => {
            if cls.contains("crossbow") { Some("weapon.crossbow") }
            else if cls.contains("bow") { Some("weapon.bow") }
            else if cls.contains("quarterstaff") { Some("weapon.warstaff") }
            else if cls.contains("staff") { Some("weapon.staff") }
            else if cls.contains("wand") { Some("weapon.wand") }
            else if cls.contains("sceptre") { Some("weapon.sceptre") }
            else if cls.contains("two hand mace") { Some("weapon.twomace") }
            else if cls.contains("mace") { Some("weapon.onemace") }
            else if cls.contains("spear") { Some("weapon.spear") }
            else { Some("weapon") }
        }
        "body" => Some("armour.chest"),
        "helmet" => Some("armour.helmet"),
        "boots" => Some("armour.boots"),
        "gloves" => Some("armour.gloves"),
        "quiver" => Some("armour.quiver"),
        "shield" => Some("armour.shield"),
        "focus" => Some("armour.focus"),
        "ring" => Some("accessory.ring"),
        "amulet" => Some("accessory.amulet"),
        "belt" => Some("accessory.belt"),
        "jewel" => Some("jewel"),
        "waystone" => Some("map.waystone"),
        _ => None,
    }
}

const POE2_TRADE_HOST: &str = "www.pathofexile.com";
const POE2_CDN_HOST: &str = "web.poecdn.com";

/// Official GGG zero-auth Currency Exchange CDN market entry.
#[derive(Debug, Clone)]
pub struct CurrencyExchangeMarket {
    pub pair_a: String,
    pub pair_b: String,
    pub volume_traded: u64,
    pub lowest_ratio: f64,
    pub highest_ratio: f64,
    pub thin_book: bool,
}

/// Parses `GET https://web.poecdn.com/api/currency-exchange/poe2/<unix_hour>` JSON.
pub fn parse_currency_exchange_cdn_json(body: &str) -> Vec<CurrencyExchangeMarket> {
    let mut out = Vec::new();
    let root = parse_json(body);
    let markets_val = root.get("markets").or_else(|| root.get("result"));
    if let Some(JVal::Arr(arr)) = markets_val {
        for m in arr {
            let pair = m.get_str_vec("market_pair");
            if pair.len() < 2 {
                continue;
            }
            let vol = m.get_u64("volume_traded").unwrap_or(0);
            let low = m.get_f64("lowest_ratio").unwrap_or(0.0);
            let high = m.get_f64("highest_ratio").unwrap_or(low);
            if low <= 0.0 && high <= 0.0 {
                continue;
            }
            out.push(CurrencyExchangeMarket {
                pair_a: pair[0].to_lowercase(),
                pair_b: pair[1].to_lowercase(),
                volume_traded: vol,
                lowest_ratio: low,
                highest_ratio: high,
                thin_book: vol < 20,
            });
        }
    }
    out
}

/// Looks up `(mid_ratio, thin_book)` for `from -> to`, handling both forward and reverse `market_pair`.
pub fn lookup_currency_pair_ratio(
    markets: &[CurrencyExchangeMarket],
    from_currency: &str,
    to_currency: &str,
) -> Option<(f64, bool)> {
    let f = from_currency.trim().to_lowercase();
    let t = to_currency.trim().to_lowercase();
    for m in markets {
        let mid = if m.lowest_ratio > 0.0 && m.highest_ratio > 0.0 {
            (m.lowest_ratio + m.highest_ratio) * 0.5
        } else {
            m.lowest_ratio.max(m.highest_ratio)
        };
        if mid <= 0.0 {
            continue;
        }
        if m.pair_a == f && m.pair_b == t {
            return Some((mid, m.thin_book));
        }
        if m.pair_a == t && m.pair_b == f {
            return Some((1.0 / mid, m.thin_book));
        }
    }
    None
}

/// Parses official GGG `/api/trade2/data/stats` JSON into `(stat_id, label)` pairs.
pub fn parse_trade2_stats_json(body: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let root = parse_json(body);
    if let Some(JVal::Arr(groups)) = root.get("result") {
        for g in groups {
            if let Some(JVal::Arr(entries)) = g.get("entries") {
                for e in entries {
                    if let (Some(id), Some(text)) = (e.get_str("id"), e.get_str("text")) {
                        if !id.is_empty() && !text.is_empty() {
                            out.push((id.to_string(), text.to_string()));
                        }
                    }
                }
            }
        }
    }
    out
}

/// Normalizes a mod string or stat template by collapsing numeric literals into `#` and stripping `+/-/%`.
pub fn normalize_stat_template(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_num = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (ch == '.' && in_num) {
            if !in_num {
                out.push('#');
                in_num = true;
            }
        } else {
            in_num = false;
            if ch == '+' || ch == '-' || ch == '%' || ch == '(' || ch == ')' {
                continue;
            }
            if ch.is_whitespace() {
                if !out.ends_with(' ') && !out.is_empty() {
                    out.push(' ');
                }
            } else {
                for lc in ch.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out.trim().to_string()
}

/// Dynamic cached catalog from `/api/trade2/data/stats` supporting exact & fuzzy template matching.
#[derive(Debug, Clone, Default)]
pub struct Trade2StatsCatalog {
    pub entries: Vec<(String, String, String)>, // (stat_id, raw_text, normalized_template)
}

impl Trade2StatsCatalog {
    pub fn from_json(body: &str) -> Self {
        let pairs = parse_trade2_stats_json(body);
        let entries = pairs
            .into_iter()
            .map(|(id, txt)| {
                let norm = normalize_stat_template(&txt);
                (id, txt, norm)
            })
            .collect();
        Self { entries }
    }

    pub fn match_mod_line(&self, mod_line: &str) -> Option<(String, String)> {
        let target = normalize_stat_template(mod_line);
        if target.is_empty() {
            return None;
        }
        // Pass 1: exact normalized match
        for (id, raw, norm) in &self.entries {
            if norm == &target {
                return Some((id.clone(), raw.clone()));
            }
        }
        // Pass 2: fuzzy token overlap (handles +/-/% and slight phrasing drift)
        let t_tokens: Vec<&str> = target.split_whitespace().collect();
        let mut best: Option<(usize, &String, &String)> = None;
        for (id, raw, norm) in &self.entries {
            let n_tokens: Vec<&str> = norm.split_whitespace().collect();
            if n_tokens.is_empty() {
                continue;
            }
            let hits = t_tokens.iter().filter(|tk| n_tokens.contains(tk)).count();
            if hits >= 2 && hits * 100 / n_tokens.len().max(t_tokens.len()) >= 75 {
                if best.map(|b| hits > b.0).unwrap_or(true) {
                    best = Some((hits, id, raw));
                }
            }
        }
        best.map(|(_, id, raw)| (id.clone(), raw.clone()))
    }
}

/// Builds a GGG Trade2 `weight` (weighted sum) stat group payload.
pub fn build_weighted_sum_stat_group(weighted_stats: &[(&str, f64)], min_sum: f64) -> JVal {
    let filters: Vec<JVal> = weighted_stats
        .iter()
        .map(|(id, weight)| {
            JVal::obj(vec![
                ("id", JVal::str_v(*id)),
                ("value", JVal::obj(vec![("weight", JVal::num(*weight))])),
            ])
        })
        .collect();
    JVal::obj(vec![
        ("type", JVal::str_v("weight")),
        ("value", JVal::obj(vec![("min", JVal::num(min_sum))])),
        ("filters", JVal::arr(filters)),
    ])
}

/// Returns `Some("available")` fallback status when `"securable"` (Instant Buyout) yields 0 listings.
pub fn select_trade2_status_fallback(current_status: &str, total_found: usize) -> Option<&'static str> {
    if current_status == "securable" && total_found == 0 {
        Some("available")
    } else {
        None
    }
}

/// Formats the official Path of Exile 2 Trade2 web URL for a league and query ID.
pub fn build_trade2_search_url(league: &str, query_id: &str) -> String {
    let enc = league.trim().replace(' ', "%20");
    let scheme = "https";
    if query_id.trim().is_empty() {
        format!("{}://{}/trade2/search/poe2/{}", scheme, POE2_TRADE_HOST, enc)
    } else {
        format!("{}://{}/trade2/search/poe2/{}/{}", scheme, POE2_TRADE_HOST, enc, query_id.trim())
    }
}

fn extract_first_number(s: &str) -> Option<f64> {
    let mut buf = String::new();
    let mut started = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (ch == '.' && started) {
            buf.push(ch);
            started = true;
        } else if ch == ',' && started {
            continue;
        } else if started {
            break;
        }
    }
    if buf.is_empty() { None } else { buf.parse::<f64>().ok() }
}

/// Maps EN & PT-BR item affixes to canonical PoE 2 Trade2 `stat_filters` with roll-tolerance min scaling,
/// optional dynamic `/api/trade2/data/stats` catalog, and pseudo Total Elemental Resistance aggregation.
pub fn build_trade2_stat_filters_with_catalog(
    item: &ParsedItem,
    mode: &str,
    roll_tolerance_pct: f64,
    catalog: Option<&Trade2StatsCatalog>,
    use_pseudo_ele_res: bool,
) -> (Vec<JVal>, Vec<String>) {
    if mode == "base" || item.rarity.eq_ignore_ascii_case("Unique") {
        return (Vec::new(), Vec::new());
    }
    let eff_tol = if mode == "exact" { 2.0 } else { roll_tolerance_pct };
    let factor = (1.0 - (eff_tol / 100.0)).clamp(0.5, 1.0);
    let mut filters = Vec::new();
    let mut labels = Vec::new();
    let mut seen_ids: Vec<String> = Vec::new();

    if use_pseudo_ele_res && item.total_ele_res >= 30 {
        let min_res = ((item.total_ele_res as f64) * factor).floor().max(1.0);
        let pid = "pseudo.pseudo_total_elemental_resistance".to_string();
        seen_ids.push(pid.clone());
        filters.push(JVal::obj(vec![
            ("id", JVal::str_v(&pid)),
            ("value", JVal::obj(vec![("min", JVal::num(min_res))])),
        ]));
        labels.push(format!("PseudoEleRes>={:.0}", min_res));
    }

    for raw in item.explicit_mods.iter().chain(item.fractured_mods.iter()) {
        let low = raw.to_lowercase();
        let Some(val) = extract_first_number(&low) else { continue; };
        if val <= 0.0 {
            continue;
        }
        let is_ele_res = low.contains("fire resistance")
            || low.contains("cold resistance")
            || low.contains("lightning resistance")
            || low.contains("all elemental resistances")
            || low.contains("resistência a fogo")
            || low.contains("resistência a gelo")
            || low.contains("resistência a raio")
            || low.contains("todas as resistências elementais");
        if use_pseudo_ele_res && is_ele_res && item.total_ele_res >= 30 {
            continue;
        }

        let matched: Option<(String, String, bool)> = if (low.contains("maximum life") || low.contains("vida máxima") || low.contains("vida maxima")) && !low.contains("%") {
            Some(("explicit.stat_3299347043".into(), "Life".into(), false))
        } else if low.contains("all elemental resistances") || low.contains("todas as resistências elementais") || low.contains("todas as resistencias elementais") {
            Some(("explicit.stat_2901986750".into(), "AllEleRes".into(), false))
        } else if low.contains("fire resistance") || low.contains("resistência a fogo") || low.contains("resistencia a fogo") {
            Some(("explicit.stat_3372524247".into(), "FireRes".into(), false))
        } else if low.contains("cold resistance") || low.contains("resistência a gelo") || low.contains("resistencia a gelo") {
            Some(("explicit.stat_4220027924".into(), "ColdRes".into(), false))
        } else if low.contains("lightning resistance") || low.contains("resistência a raio") || low.contains("resistencia a raio") {
            Some(("explicit.stat_1671376347".into(), "LightRes".into(), false))
        } else if low.contains("chaos resistance") || low.contains("resistência a caos") || low.contains("resistencia a caos") {
            Some(("explicit.stat_2923486259".into(), "ChaosRes".into(), false))
        } else if (low.contains("to spirit") || low.contains("de espírito") || low.contains("de espirito")) && !low.contains("%") {
            Some(("explicit.stat_3981240776".into(), "Spirit".into(), false))
        } else if low.contains("movement speed") || low.contains("velocidade de movimento") {
            Some(("explicit.stat_2250533757".into(), "MoveSpd".into(), false))
        } else if low.contains("level of all projectile skills") || low.contains("nível de todas as habilidades de projétil") || low.contains("nivel de todas as habilidades de projetil") {
            Some(("explicit.stat_709508406".into(), "+ProjSkills".into(), true))
        } else if low.contains("level of all spell skills") || low.contains("habilidades de magia") {
            Some(("explicit.stat_124131830".into(), "+SpellSkills".into(), true))
        } else if low.contains("level of all minion skills") || low.contains("habilidades de lacaio") {
            Some(("explicit.stat_2162097452".into(), "+MinionSkills".into(), true))
        } else if low.contains("level of all melee skills") || low.contains("habilidades corpo a corpo") {
            Some(("explicit.stat_9187492".into(), "+MeleeSkills".into(), true))
        } else if low.contains("attack speed") || low.contains("velocidade de ataque") {
            Some(("explicit.stat_681332047".into(), "AtkSpd".into(), false))
        } else if low.contains("cast speed") || low.contains("velocidade de conjuração") || low.contains("velocidade de conjuracao") {
            Some(("explicit.stat_2891184298".into(), "CastSpd".into(), false))
        } else if low.contains("critical hit chance") || low.contains("chance de acerto crítico") || low.contains("chance de acerto critico") {
            Some(("explicit.stat_587431675".into(), "CritChance".into(), false))
        } else if let Some(cat) = catalog {
            cat.match_mod_line(raw).map(|(id, txt)| (id, txt, false))
        } else {
            None
        };

        if let Some((stat_id, tag, exact_int)) = matched {
            if seen_ids.contains(&stat_id) {
                continue;
            }
            seen_ids.push(stat_id.clone());
            let min_val = if exact_int {
                val.floor().max(1.0)
            } else {
                (val * factor).floor().max(1.0)
            };
            filters.push(JVal::obj(vec![
                ("id", JVal::str_v(&stat_id)),
                ("value", JVal::obj(vec![("min", JVal::num(min_val))])),
            ]));
            labels.push(format!("{}>={:.0}", tag, min_val));
            if filters.len() >= 5 {
                break;
            }
        }
    }
    (filters, labels)
}

pub fn build_trade2_stat_filters(item: &ParsedItem, mode: &str, roll_tolerance_pct: f64) -> (Vec<JVal>, Vec<String>) {
    build_trade2_stat_filters_with_catalog(item, mode, roll_tolerance_pct, None, false)
}

/// Builds a GGG Trade2 JSON query payload with explicit `status.option` (`securable` default for Instant Buyout),
/// Sanctified/Mirrored/Corrupted/Fractured guardrails, and `equipment_filters` (`rune_sockets`, DPS, Armour/EV/ES).
pub fn build_trade2_query_with_status(
    item: &ParsedItem,
    mode: &str,
    roll_tolerance_pct: f64,
    status_option: &str,
) -> (JVal, Vec<String>) {
    let mut guardrails = Vec::new();
    let eff_status = if status_option.trim().is_empty() {
        "securable"
    } else {
        status_option.trim()
    };
    let mut query_fields: Vec<(&str, JVal)> = vec![
        ("status", JVal::obj(vec![("option", JVal::str_v(eff_status))])),
    ];
    if eff_status == "securable" {
        guardrails.push("Instant Buyout (securable)".into());
    } else if eff_status == "available" {
        guardrails.push("Buyout + In-Person (available)".into());
    }

    let mut type_filters: Vec<(&str, JVal)> = Vec::new();

    if item.rarity.eq_ignore_ascii_case("Unique") {
        let base_name = item.name.split(" · ").next().unwrap_or(&item.name);
        query_fields.push(("name", JVal::str_v(base_name)));
        guardrails.push(format!("Unique: {}", base_name));
    } else if item.rarity.eq_ignore_ascii_case("Magic") {
        if let Some(cat) = map_item_to_trade2_category(item) {
            type_filters.push(("category", JVal::obj(vec![("option", JVal::str_v(cat))])));
            guardrails.push(format!("Categoria: {}", cat));
        }
        type_filters.push(("rarity", JVal::obj(vec![("option", JVal::str_v("magic"))])));
        guardrails.push("Magic".into());
    } else {
        let raw_base = if item.name.contains(" · ") {
            item.name.split(" · ").last().unwrap_or("").trim()
        } else {
            item.name.trim()
        };
        let clean_base = if item.is_exceptional {
            crate::item_engine::strip_exceptional_prefix(raw_base)
        } else {
            raw_base.to_string()
        };
        if !clean_base.is_empty() {
            query_fields.push(("type", JVal::str_v(&clean_base)));
            if item.is_exceptional && clean_base != raw_base {
                guardrails.push(format!("Exceptional Base: {} (prefixo removido)", clean_base));
            } else {
                guardrails.push(format!("Base: {}", clean_base));
            }
        } else if let Some(cat) = map_item_to_trade2_category(item) {
            type_filters.push(("category", JVal::obj(vec![("option", JVal::str_v(cat))])));
            guardrails.push(format!("Categoria: {}", cat));
        }
    }

    let mut misc_filters: Vec<(&str, JVal)> = Vec::new();
    if item.is_corrupted {
        misc_filters.push(("corrupted", JVal::obj(vec![("option", JVal::str_v("true"))])));
        guardrails.push("Corrupted=true (isolado)".into());
    } else if item.rarity.eq_ignore_ascii_case("Unique") || mode == "exact" {
        misc_filters.push(("corrupted", JVal::obj(vec![("option", JVal::str_v("false"))])));
        guardrails.push("Not Corrupted (proteção contra brick barato)".into());
    }
    if item.is_sanctified {
        misc_filters.push(("sanctified", JVal::obj(vec![("option", JVal::str_v("true"))])));
        guardrails.push("Sanctified=true (rolls travados 80-120%, imodificável)".into());
    }
    if item.is_mirrored {
        misc_filters.push(("mirrored", JVal::obj(vec![("option", JVal::str_v("true"))])));
        guardrails.push("Mirrored=true (cópia imodificável)".into());
    }
    if item.is_fractured {
        misc_filters.push(("fractured_item", JVal::obj(vec![("option", JVal::str_v("true"))])));
        guardrails.push("Fractured=true (proteção de base valiosa)".into());
    }
    if item.item_level >= 75 && mode != "base" {
        misc_filters.push(("ilvl", JVal::obj(vec![("min", JVal::uint(item.item_level as u64))])));
    }

    let mut eq_filters: Vec<(&str, JVal)> = Vec::new();
    let factor = (1.0 - (roll_tolerance_pct / 100.0)).clamp(0.5, 1.0);
    if item.projected_q20_dps > 40.0 && mode != "base" {
        let min_dps = (item.projected_q20_dps * factor).floor();
        eq_filters.push(("dps", JVal::obj(vec![("min", JVal::num(min_dps))])));
        guardrails.push(format!("Q20 DPS >= {:.0} (flat mods omitidos)", min_dps));
    }
    if item.is_exceptional {
        let min_aug = item.rune_sockets.max(3) as u64;
        eq_filters.push(("total_augmented_sockets", JVal::obj(vec![("min", JVal::uint(min_aug))])));
        guardrails.push(format!("Exceptional: total_augmented_sockets >= {}", min_aug));
    } else if item.rune_sockets > 0 && mode != "base" {
        eq_filters.push(("rune_sockets", JVal::obj(vec![("min", JVal::uint(item.rune_sockets as u64))])));
        guardrails.push(format!("Rune Sockets >= {}", item.rune_sockets));
    }
    if item.armour >= 200 && mode != "base" {
        let min_ar = ((item.armour as f64) * factor).floor();
        eq_filters.push(("ar", JVal::obj(vec![("min", JVal::num(min_ar))])));
    }
    if item.evasion >= 200 && mode != "base" {
        let min_ev = ((item.evasion as f64) * factor).floor();
        eq_filters.push(("ev", JVal::obj(vec![("min", JVal::num(min_ev))])));
    }
    if item.energy_shield >= 120 && mode != "base" {
        let min_es = ((item.energy_shield as f64) * factor).floor();
        eq_filters.push(("es", JVal::obj(vec![("min", JVal::num(min_es))])));
    }

    let mut filters_obj: Vec<(&str, JVal)> = Vec::new();
    if !type_filters.is_empty() {
        filters_obj.push(("type_filters", JVal::obj(vec![("filters", JVal::obj(type_filters))])));
    }
    if !misc_filters.is_empty() {
        filters_obj.push(("misc_filters", JVal::obj(vec![("filters", JVal::obj(misc_filters))])));
    }
    if !eq_filters.is_empty() {
        filters_obj.push(("equipment_filters", JVal::obj(vec![("filters", JVal::obj(eq_filters))])));
    }
    if !filters_obj.is_empty() {
        query_fields.push(("filters", JVal::obj(filters_obj)));
    }

    let (stat_filters, stat_labels) = build_trade2_stat_filters(item, mode, roll_tolerance_pct);
    if !stat_filters.is_empty() {
        guardrails.push(format!("Stats: {}", stat_labels.join(", ")));
        query_fields.push((
            "stats",
            JVal::arr(vec![JVal::obj(vec![
                ("type", JVal::str_v("and")),
                ("filters", JVal::arr(stat_filters)),
            ])]),
        ));
    }

    let payload = JVal::obj(vec![
        ("query", JVal::obj(query_fields)),
        ("sort", JVal::obj(vec![("price", JVal::str_v("asc"))])),
    ]);
    (payload, guardrails)
}

/// Default Trade2 query builder using PoE 2 1.0.1 Instant Buyout (`securable`).
pub fn build_trade2_query(item: &ParsedItem, mode: &str, roll_tolerance_pct: f64) -> (JVal, Vec<String>) {
    build_trade2_query_with_status(item, mode, roll_tolerance_pct, "securable")
}

pub fn currency_to_exalted(price: f64, currency: &str, div_in_ex: f64) -> f64 {
    let c = currency.to_lowercase();
    if c.contains("div") {
        price * div_in_ex
    } else if c.contains("mirror") {
        price * div_in_ex * 650.0
    } else if c.contains("chaos") {
        price * 2.5
    } else if c.contains("alch") || c.contains("regal") || c.contains("vaal") {
        price * 0.25
    } else {
        price
    }
}

pub struct LiveEconomyCache {
    pub div_in_ex: f64,
    pub rates: HashMap<String, f64>,
    pub cdn_markets: Vec<CurrencyExchangeMarket>,
    pub last_sync: Option<Instant>,
    pub source_label: String,
}

impl LiveEconomyCache {
    pub fn new() -> Self {
        let mut rates = HashMap::new();
        rates.insert("divine orb".into(), 120.0);
        rates.insert("exalted orb".into(), 1.0);
        rates.insert("chaos orb".into(), 2.5);
        rates.insert("omen of whittling".into(), 880.0);
        rates.insert("perfect jeweller's orb".into(), 290.0);
        rates.insert("greater jeweller's orb".into(), 24.0);
        Self {
            div_in_ex: 120.0,
            rates,
            cdn_markets: Vec::new(),
            last_sync: None,
            source_label: "baseline-local".into(),
        }
    }

    pub fn is_stale(&self) -> bool {
        match self.last_sync {
            Some(t) => t.elapsed() > Duration::from_secs(1800),
            None => true,
        }
    }

    /// Refreshes executed currency exchange rates from GGG's zero-auth Currency Exchange CDN.
    pub fn try_sync_ggg_currency_cdn(&mut self, unix_hour: u64) -> bool {
        let path = format!("/api/currency-exchange/poe2/{}", unix_hour);
        if let Ok(resp) = winhttp::https_request("GET", POE2_CDN_HOST, &path, &[], None) {
            if resp.status == 200 && !is_cloudflare_html_challenge(&resp.body) {
                let parsed = parse_currency_exchange_cdn_json(&resp.body);
                if !parsed.is_empty() {
                    if let Some((div_ratio, _)) = lookup_currency_pair_ratio(&parsed, "divine", "exalted") {
                        if div_ratio > 1.0 {
                            self.div_in_ex = div_ratio;
                            self.rates.insert("divine orb".into(), div_ratio);
                        }
                    }
                    self.cdn_markets = parsed;
                    self.last_sync = Some(Instant::now());
                    self.source_label = "web.poecdn.com (GGG CDN)".into();
                    return true;
                }
            }
        }
        false
    }

    /// Refreshes live currency rates from PoE2Scout OAS 3.1 API (canonical `api.poe2scout.com`, zero GGG Trade2 quota).
    pub fn try_sync_poe2scout(&mut self, league: &str) -> bool {
        let path = build_poe2scout_currency_path(league);
        let ua = format!("VaalSight/{} (contact: VaalSight-OSS; PoE2 Native Overlay; GPL-3.0-or-later)", env!("CARGO_PKG_VERSION"));
        let headers = [("User-Agent", ua.as_str()), ("Accept", "application/json")];
        if let Ok(resp) = winhttp::https_request("GET", POE2SCOUT_HOST, &path, &headers, None) {
            if resp.status == 200 && !is_cloudflare_html_challenge(&resp.body) {
                let pts = parse_poe2scout_items_json(&resp.body);
                if !pts.is_empty() {
                    let mut updated = 0usize;
                    for pt in &pts {
                        if pt.primary_value > 0.0 {
                            let low = pt.name.to_lowercase();
                            if low == "divine orb" || low == "divine" {
                                self.div_in_ex = pt.primary_value;
                            }
                            self.rates.insert(low, pt.primary_value);
                            updated += 1;
                        }
                    }
                    if updated > 0 {
                        self.last_sync = Some(Instant::now());
                        self.source_label = "api.poe2scout.com (live)".into();
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Refreshes live currency rates from poe.ninja PoE 2 exchange overview (fallback only, polite User-Agent).
    pub fn try_sync_poe_ninja(&mut self, league: &str) -> bool {
        let enc = league.replace(' ', "%20");
        let path = format!("/poe2/api/economy/exchange/current/overview?league={}&type=Currency", enc);
        let ua = format!("VaalSight/{} (contact: VaalSight-OSS; PoE2 Native Overlay; GPL-3.0-or-later)", env!("CARGO_PKG_VERSION"));
        let headers = [("User-Agent", ua.as_str()), ("Accept", "application/json")];
        if let Ok(resp) = winhttp::https_request("GET", "poe.ninja", &path, &headers, None) {
            if resp.status == 200 && !is_cloudflare_html_challenge(&resp.body) {
                let pts = parse_poe_ninja_exchange_json(&resp.body);
                if !pts.is_empty() {
                    for pt in &pts {
                        let low = pt.name.to_lowercase();
                        if pt.primary_value > 0.0 {
                            if low == "divine orb" || low == "divine" {
                                self.div_in_ex = pt.primary_value;
                            }
                            self.rates.insert(low, pt.primary_value);
                        }
                    }
                    self.last_sync = Some(Instant::now());
                    self.source_label = "poe.ninja (live)".into();
                    return true;
                }
            }
        }
        false
    }

    /// Cascades live economy providers in policy-compliant order:
    /// 1) Official GGG zero-auth Currency Exchange CDN (`web.poecdn.com`)
    /// 2) Canonical PoE2Scout OAS 3.1 API (`api.poe2scout.com`)
    /// 3) poe.ninja fallback (avoids hammering poe.ninja on every startup)
    pub fn sync_best_available(&mut self, league: &str) -> bool {
        let unix_hour = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| (d.as_secs() / 3600).saturating_sub(1))
            .unwrap_or(0);
        if unix_hour > 0 && self.try_sync_ggg_currency_cdn(unix_hour) {
            return true;
        }
        if self.try_sync_poe2scout(league) {
            return true;
        }
        if self.try_sync_poe_ninja(league) {
            return true;
        }
        false
    }

    pub fn summary_jval(&self) -> JVal {
        JVal::obj(vec![
            ("div_in_ex", JVal::num((self.div_in_ex * 10.0).round() / 10.0)),
            ("source", JVal::str_v(&self.source_label)),
            ("is_stale", JVal::bool_v(self.is_stale())),
            ("tracked_currencies", JVal::uint(self.rates.len() as u64)),
            ("cdn_markets", JVal::uint(self.cdn_markets.len() as u64)),
        ])
    }
}

/// Trade2 unauthenticated filter complexity budget (avoids `"Query is too complex"` 400 errors).
pub const TRADE2_UNAUTH_FILTER_CAP: usize = 6;

/// Returns `true` when an unauthenticated Trade2 query would exceed the complexity cap,
/// signalling the UI to offer a 1-click fallback to the user's default browser (where they are signed in).
#[inline]
pub fn trade2_query_exceeds_unauth_budget(active_filters: usize, has_session: bool) -> bool {
    !has_session && active_filters > TRADE2_UNAUTH_FILTER_CAP
}

/// Computed pseudo-stat totals and open affix slots for Trade2 weighted-sum / pseudo queries.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PseudoStatSummary {
    pub total_ele_res: f64,
    pub total_attributes: f64,
    pub open_prefixes: u8,
    pub open_suffixes: u8,
}

/// Computes `+#% total Elemental Resistance`, `+# total to Attributes`, and estimated
/// `# Empty Prefix/Suffix Modifiers` directly from a parsed PoE 2 item.
pub fn compute_pseudo_stat_summary(item: &crate::item_engine::ParsedItem) -> PseudoStatSummary {
    let mut total_ele_res = 0.0;
    let mut total_attributes = 0.0;
    for m in item.implicit_mods.iter().chain(item.explicit_mods.iter()).chain(item.augment_mods.iter()) {
        let low = m.to_ascii_lowercase();
        let val = extract_first_number(m).unwrap_or(0.0);
        if val <= 0.0 {
            continue;
        }
        if low.contains("to all elemental resistances") {
            total_ele_res += val * 3.0;
        } else if low.contains("fire resistance") || low.contains("cold resistance") || low.contains("lightning resistance") {
            total_ele_res += val;
        }
        if low.contains("to all attributes") {
            total_attributes += val * 3.0;
        } else if low.contains("to strength") || low.contains("to dexterity") || low.contains("to intelligence") {
            total_attributes += val;
        }
    }
    let exp_count = item.explicit_mods.len().min(6) as u8;
    let est_prefixes = exp_count.div_ceil(2).min(3);
    let est_suffixes = exp_count.saturating_sub(est_prefixes).min(3);
    PseudoStatSummary {
        total_ele_res,
        total_attributes,
        open_prefixes: 3u8.saturating_sub(est_prefixes),
        open_suffixes: 3u8.saturating_sub(est_suffixes),
    }
}

/// Onda 3 (#2): Real-time Trade2 currency normalization against live GGG CDN / economy rates.
/// Catches official Trade2 misconversions (e.g., `5 Orb of Annulment` = ~250 Ex sneaking under a 100 Ex cap).
#[derive(Debug, Clone)]
pub struct NormalizedListing {
    pub raw_amount: f64,
    pub raw_currency: String,
    pub real_ex_value: f64,
    pub exceeds_budget: bool,
    pub is_misleading_conversion: bool,
}

pub fn normalize_trade2_listing_to_ex(
    amount: f64,
    currency: &str,
    max_budget_ex: f64,
    econ: &LiveEconomyCache,
) -> NormalizedListing {
    let low = currency.trim().to_ascii_lowercase();
    let rate_ex = if low.contains("divine") || low == "div" {
        econ.div_in_ex.max(1.0)
    } else if low.contains("exalt") || low == "ex" {
        1.0
    } else if low.contains("annul") {
        econ.rates.get("orb of annulment").copied().unwrap_or(50.0)
    } else if low.contains("chaos") {
        econ.rates.get("chaos orb").copied().unwrap_or(4.0)
    } else if low.contains("vaal") {
        econ.rates.get("vaal orb").copied().unwrap_or(1.5)
    } else {
        econ.rates.get(&low).copied().unwrap_or(1.0)
    };
    let real_ex_value = (amount.max(0.0) * rate_ex * 10.0).round() / 10.0;
    let exceeds_budget = max_budget_ex > 0.0 && real_ex_value > max_budget_ex;
    let is_misleading_conversion = exceeds_budget && !low.contains("exalt") && !low.contains("divine");
    NormalizedListing {
        raw_amount: amount,
        raw_currency: currency.to_string(),
        real_ex_value,
        exceeds_budget,
        is_misleading_conversion,
    }
}

/// Executes a live Trade2 API Search + Fetch with Instant Buyout (`securable`) -> `available` fallback,
/// multi-window RateLimitGovernor, same-account bait deduplication, & Anti-Price-Fixer summary.
pub fn run_live_trade2_price_check(
    item: &ParsedItem,
    league: &str,
    mode: &str,
    roll_tolerance_pct: f64,
    poesessid: Option<&str>,
    gov: &mut RateLimitGovernor,
    econ: &LiveEconomyCache,
) -> PriceCheckResult {
    let mut status_opt = "securable";
    let (mut query_payload, mut guardrails) = build_trade2_query_with_status(item, mode, roll_tolerance_pct, status_opt);

    if let Err(wait) = gov.can_request() {
        return PriceCheckResult {
            ok: false,
            source: "trade2-rate-limited".into(),
            mode: mode.into(),
            status_used: status_opt.into(),
            median_ex: 0.0,
            median_div: 0.0,
            range_low_ex: 0.0,
            range_high_ex: 0.0,
            confidence: "LOW".into(),
            filtered_fixers: 0,
            deduped_accounts: 0,
            total_found: 0,
            listings: Vec::new(),
            guardrails_applied: guardrails,
            error: Some(format!("Rate-limit ativo — aguarde {}s antes da próxima consulta.", wait)),
        };
    }

    let enc = league.replace(' ', "%20");
    let search_path = format!("/api/trade2/search/poe2/{}", enc);
    let mut headers: Vec<(&str, &str)> = Vec::new();
    let cookie_val;
    if let Some(sess) = poesessid.filter(|s| !s.trim().is_empty()) {
        cookie_val = format!("POESESSID={}", sess.trim());
        headers.push(("Cookie", &cookie_val));
    }

    let mut body_str = query_payload.to_json();
    let mut resp = match winhttp::https_request("POST", POE2_TRADE_HOST, &search_path, &headers, Some(&body_str)) {
        Ok(r) => r,
        Err(e) => {
            return PriceCheckResult {
                ok: false,
                source: "trade2-offline".into(),
                mode: mode.into(),
                status_used: status_opt.into(),
                median_ex: 0.0,
                median_div: 0.0,
                range_low_ex: 0.0,
                range_high_ex: 0.0,
                confidence: "LOW".into(),
                filtered_fixers: 0,
                deduped_accounts: 0,
                total_found: 0,
                listings: Vec::new(),
                guardrails_applied: guardrails,
                error: Some(format!("Falha de rede na API Trade2: {}", e)),
            };
        }
    };

    gov.record_response_full(
        resp.status,
        resp.rate_limit_policy.as_deref(),
        resp.rate_limit_rules.as_deref(),
        resp.rate_limit_limits.as_deref(),
        resp.rate_limit_state.as_deref(),
        resp.retry_after_secs,
    );

    if is_cloudflare_html_challenge(&resp.body) || winhttp::looks_like_html_interstitial(&resp.body) {
        let key = item.name.split(" · ").next().unwrap_or(&item.name).trim().to_lowercase();
        if let Some(&cached_ex) = econ.rates.get(&key) {
            let div_rate = econ.div_in_ex.max(1.0);
            return PriceCheckResult {
                ok: true,
                source: format!("fallback-cache ({})", econ.source_label),
                mode: mode.into(),
                status_used: "cache-fallback".into(),
                median_ex: (cached_ex * 10.0).round() / 10.0,
                median_div: ((cached_ex / div_rate) * 100.0).round() / 100.0,
                range_low_ex: (cached_ex * 0.9 * 10.0).round() / 10.0,
                range_high_ex: (cached_ex * 1.1 * 10.0).round() / 10.0,
                confidence: "MEDIUM".into(),
                filtered_fixers: 0,
                deduped_accounts: 0,
                total_found: 1,
                listings: Vec::new(),
                guardrails_applied: guardrails,
                error: Some("Cloudflare ativo no Trade2 — exibindo cotação poe.ninja/cache local.".into()),
            };
        }
        if item.rarity == "Rare" {
            let mut est = estimate_rare_item_offline(item, econ.div_in_ex, mode);
            est.guardrails_applied = guardrails;
            est.error = Some("Cloudflare ativo no Trade2 — exibindo estimativa estatística offline.".into());
            return est;
        }
        return PriceCheckResult {
            ok: false,
            source: "trade2-cloudflare".into(),
            mode: mode.into(),
            status_used: status_opt.into(),
            median_ex: 0.0,
            median_div: 0.0,
            range_low_ex: 0.0,
            range_high_ex: 0.0,
            confidence: "LOW".into(),
            filtered_fixers: 0,
            deduped_accounts: 0,
            total_found: 0,
            listings: Vec::new(),
            guardrails_applied: guardrails,
            error: Some("Cloudflare exigiu verificação (configure POESESSID ou sincronize poe.ninja/poe2scout).".into()),
        };
    }

    if resp.status != 200 {
        return PriceCheckResult {
            ok: false,
            source: "trade2-http-error".into(),
            mode: mode.into(),
            status_used: status_opt.into(),
            median_ex: 0.0,
            median_div: 0.0,
            range_low_ex: 0.0,
            range_high_ex: 0.0,
            confidence: "LOW".into(),
            filtered_fixers: 0,
            deduped_accounts: 0,
            total_found: 0,
            listings: Vec::new(),
            guardrails_applied: guardrails,
            error: Some(format!("Trade2 API retornou HTTP {}.", resp.status)),
        };
    }

    let mut parsed = parse_json(&resp.body);
    let mut total_found = parsed.get_u64("total").unwrap_or(0) as usize;
    if let Some(fb) = select_trade2_status_fallback(status_opt, total_found) {
        if gov.can_request().is_ok() {
            status_opt = fb;
            let (q2, g2) = build_trade2_query_with_status(item, mode, roll_tolerance_pct, status_opt);
            query_payload = q2;
            guardrails = g2;
            body_str = query_payload.to_json();
            if let Ok(r2) = winhttp::https_request("POST", POE2_TRADE_HOST, &search_path, &headers, Some(&body_str)) {
                gov.record_response_full(
                    r2.status,
                    r2.rate_limit_policy.as_deref(),
                    r2.rate_limit_rules.as_deref(),
                    r2.rate_limit_limits.as_deref(),
                    r2.rate_limit_state.as_deref(),
                    r2.retry_after_secs,
                );
                if r2.status == 200 && !is_cloudflare_html_challenge(&r2.body) {
                    resp = r2;
                    parsed = parse_json(&resp.body);
                    total_found = parsed.get_u64("total").unwrap_or(0) as usize;
                }
            }
        }
    }

    let query_id = parsed.get_str("id").unwrap_or("");
    let ids: Vec<String> = parsed.get_str_vec("result").into_iter().take(10).collect();

    if query_id.is_empty() || ids.is_empty() {
        return PriceCheckResult {
            ok: true,
            source: "trade2-live".into(),
            mode: mode.into(),
            status_used: status_opt.into(),
            median_ex: 0.0,
            median_div: 0.0,
            range_low_ex: 0.0,
            range_high_ex: 0.0,
            confidence: "LOW".into(),
            filtered_fixers: 0,
            deduped_accounts: 0,
            total_found,
            listings: Vec::new(),
            guardrails_applied: guardrails,
            error: Some("Nenhum anúncio equivalente encontrado com os filtros atuais.".into()),
        };
    }

    let fetch_path = format!("/api/trade2/fetch/{}?query={}", ids.join(","), query_id);
    let mut rows = Vec::new();
    if let Ok(fresp) = winhttp::https_request("GET", POE2_TRADE_HOST, &fetch_path, &headers, None) {
        gov.record_response_full(
            fresp.status,
            fresp.rate_limit_policy.as_deref(),
            fresp.rate_limit_rules.as_deref(),
            fresp.rate_limit_limits.as_deref(),
            fresp.rate_limit_state.as_deref(),
            fresp.retry_after_secs,
        );
        if fresp.status == 200 && !is_cloudflare_html_challenge(&fresp.body) {
            let fv = parse_json(&fresp.body);
            if let Some(JVal::Arr(results)) = fv.get("result") {
                for r in results {
                    if let Some(listing) = r.get("listing") {
                        let price_obj = listing.get("price");
                        let amount = price_obj.and_then(|p| p.get_f64("amount")).unwrap_or(0.0);
                        let currency = price_obj.and_then(|p| p.get_str("currency")).unwrap_or("exalted").to_string();
                        if amount > 0.0 {
                            let seller = listing
                                .get("account")
                                .and_then(|a| a.get_str("name"))
                                .unwrap_or("Exile")
                                .to_string();
                            let indexed = listing.get_str("indexed").unwrap_or("").to_string();
                            let ex_eq = currency_to_exalted(amount, &currency, econ.div_in_ex);
                            rows.push(ListingRow {
                                price: amount,
                                currency,
                                exalted_equiv: ex_eq,
                                seller,
                                indexed,
                                is_stale_fixer: false,
                            });
                        }
                    }
                }
            }
        }
    }

    let (_, deduped_accounts) = dedup_same_account_listings(rows.clone());
    let (med_ex, med_div, low_ex, high_ex, conf, fixers, final_rows) =
        filter_price_fixers_and_summarize(rows, econ.div_in_ex);

    PriceCheckResult {
        ok: true,
        source: "trade2-live".into(),
        mode: mode.into(),
        status_used: status_opt.into(),
        median_ex: med_ex,
        median_div: med_div,
        range_low_ex: low_ex,
        range_high_ex: high_ex,
        confidence: conf,
        filtered_fixers: fixers,
        deduped_accounts,
        total_found,
        listings: final_rows,
        guardrails_applied: guardrails,
        error: None,
    }
}

/// Official poe.ninja PoE 2 1.0+ Exchange overview categories (15 types).
pub const POE_NINJA_EXCHANGE_TYPES: &[&str] = &[
    "Currency",
    "Fragments",
    "Abyss",
    "UncutGems",
    "LineageSupportGems",
    "Essences",
    "SoulCores",
    "Idols",
    "Runes",
    "Ritual",
    "Expedition",
    "Delirium",
    "Breach",
    "Verisium",
    "Forgemarks",
];

/// Official poe.ninja PoE 2 1.0+ Stash overview categories (9 types).
pub const POE_NINJA_STASH_TYPES: &[&str] = &[
    "UniqueWeapons",
    "UniqueArmours",
    "UniqueAccessories",
    "UniqueFlasks",
    "UniqueCharms",
    "UniqueJewels",
    "UniqueSanctumRelics",
    "UniqueTablets",
    "PrecursorTablets",
];

#[derive(Debug, Clone, PartialEq)]
pub struct PoeNinjaPricePoint {
    pub id: String,
    pub name: String,
    pub primary_value: f64,
    pub volume_primary: f64,
}

/// Builds the official poe.ninja PoE 2 exchange overview URL for a league and category.
pub fn build_poe_ninja_exchange_url(league: &str, category: &str) -> String {
    format!(
        "https://poe.ninja/poe2/api/economy/exchange/current/overview?league={}&type={}",
        league.replace(' ', "%20"),
        category
    )
}

/// Parses a `poe.ninja` PoE 2 exchange overview JSON payload (`lines` + `items` lookup).
pub fn parse_poe_ninja_exchange_json(body: &str) -> Vec<PoeNinjaPricePoint> {
    let v = parse_json(body);
    let mut name_map: HashMap<String, String> = HashMap::new();
    if let Some(JVal::Arr(items)) = v.get("items") {
        for it in items {
            if let (Some(id), Some(name)) = (it.get_str("id"), it.get_str("name")) {
                name_map.insert(id.to_string(), name.to_string());
            }
        }
    }
    let mut out = Vec::new();
    if let Some(JVal::Arr(lines)) = v.get("lines") {
        for ln in lines {
            let id = ln.get_str("id").unwrap_or("").to_string();
            let primary_value = ln
                .get_f64("primaryValue")
                .or_else(|| ln.get_f64("exaltedValue"))
                .unwrap_or(0.0);
            if id.is_empty() || primary_value <= 0.0 {
                continue;
            }
            let volume_primary = ln.get_f64("volumePrimaryValue").unwrap_or(0.0);
            let name = name_map.get(&id).cloned().unwrap_or_else(|| id.clone());
            out.push(PoeNinjaPricePoint {
                id,
                name,
                primary_value,
                volume_primary,
            });
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MerchantScamSeverity {
    Safe,
    Caution,
    ScamAlert,
}

/// Official poe2scout OAS 3.1 fallback host.
pub const POE2SCOUT_HOST: &str = "api.poe2scout.com";

pub fn build_poe2scout_currency_path(league: &str) -> String {
    format!("/items/currency/currency?league={}", league.replace(' ', "%20"))
}

pub fn build_poe2scout_unique_path(league: &str, category: &str) -> String {
    format!(
        "/items/unique/{}?league={}",
        category.trim().to_lowercase(),
        league.replace(' ', "%20")
    )
}

/// Parses `poe2scout` OAS 3.1 JSON payloads (`{"items":[{"text":"...","currentPrice":...}]}` or top-level array).
pub fn parse_poe2scout_items_json(body: &str) -> Vec<PoeNinjaPricePoint> {
    let v = parse_json(body);
    let arr_opt = match v.get("items") {
        Some(JVal::Arr(a)) => Some(a),
        _ => match &v {
            JVal::Arr(a) => Some(a),
            _ => None,
        },
    };
    let mut out = Vec::new();
    if let Some(items) = arr_opt {
        for it in items {
            let name = it
                .get_str("text")
                .or_else(|| it.get_str("name"))
                .unwrap_or("")
                .trim();
            let price = it
                .get_f64("currentPrice")
                .or_else(|| it.get_f64("exaltedValue"))
                .or_else(|| it.get_f64("price"))
                .unwrap_or(0.0);
            if name.is_empty() || price <= 0.0 {
                continue;
            }
            let id = it
                .get_str("apiId")
                .or_else(|| it.get_str("id"))
                .map(|s| s.to_string())
                .unwrap_or_else(|| name.to_lowercase().replace(' ', "-"));
            let vol = it.get_f64("volume").unwrap_or(0.0);
            out.push(PoeNinjaPricePoint {
                id,
                name: name.to_string(),
                primary_value: price,
                volume_primary: vol,
            });
        }
    }
    out
}

/// Fetches live `poe2scout` currency rates as a resilient fallback when `poe.ninja` or Trade2 is unavailable.
#[cfg(target_os = "windows")]
pub fn sync_poe2scout_fallback(econ: &mut LiveEconomyCache, league: &str) -> Result<usize, String> {
    let path = build_poe2scout_currency_path(league);
    let headers = [
        ("User-Agent", concat!("VaalSight/", env!("CARGO_PKG_VERSION"), " (contact: VaalSight-OSS; PoE2 Native Rust Overlay; GPL-3.0-or-later)")),
        ("Accept", "application/json"),
    ];
    let resp = winhttp::https_request("GET", POE2SCOUT_HOST, &path, &headers, None)?;
    if resp.status != 200 {
        return Err(format!("poe2scout HTTP {}", resp.status));
    }
    let pts = parse_poe2scout_items_json(&resp.body);
    let mut updated = 0usize;
    for pt in pts {
        let key = pt.name.to_lowercase();
        if key == "divine orb" && pt.primary_value >= 5.0 {
            econ.div_in_ex = pt.primary_value;
        }
        econ.rates.insert(key, pt.primary_value);
        updated += 1;
    }
    if updated > 0 {
        econ.source_label = "poe2scout-live".to_string();
    }
    Ok(updated)
}

#[cfg(not(target_os = "windows"))]
pub fn sync_poe2scout_fallback(_econ: &mut LiveEconomyCache, _league: &str) -> Result<usize, String> {
    Err("poe2scout live sync uses platform HTTP client".to_string())
}

/// Offline statistical rare-item price estimator (0% GPU, 0 network, 0 crates).
/// Provides an instant calibrated Exalted/Divine band whenever Trade2 hits 429/Cloudflare or offline.
pub fn estimate_rare_item_offline(item: &ParsedItem, div_in_ex: f64, mode: &str) -> PriceCheckResult {
    let div_rate = div_in_ex.max(1.0);
    let mut score = 0.0f64;

    if item.item_level >= 82 {
        score += 14.0;
    } else if item.item_level >= 78 {
        score += 6.0;
    }

    if item.projected_q20_dps >= 650.0 {
        score += (item.projected_q20_dps - 500.0) * 0.45;
    } else if item.projected_q20_dps >= 400.0 {
        score += (item.projected_q20_dps - 320.0) * 0.16;
    }

    if item.life >= 90 {
        score += (item.life as f64 - 65.0) * 0.35;
    }
    if item.energy_shield >= 450 {
        score += (item.energy_shield as f64 - 350.0) * 0.18;
    }
    if item.spirit >= 35 {
        score += (item.spirit as f64 - 20.0) * 1.45;
    }
    if item.total_ele_res >= 70 {
        score += (item.total_ele_res as f64 - 50.0) * 0.42;
    }
    if item.chaos_res >= 20 {
        score += (item.chaos_res as f64 - 12.0) * 1.25;
    }
    if item.movement_speed >= 30 {
        score += 28.0 + ((item.movement_speed - 30) as f64 * 9.0);
    }
    if item.plus_gem_levels > 0 {
        score += (item.plus_gem_levels as f64).powf(1.55) * 24.0;
    }

    let t1_count = item.advanced_tiers.iter().filter(|(_, t)| *t == 1).count() as f64;
    score += t1_count * 22.0;

    if item.is_exceptional {
        score *= 1.45;
    }
    if item.is_double_corrupted {
        score *= 1.35;
    }
    if !item.forgemarked_mods.is_empty() {
        score *= 1.15;
    }
    if item.is_sanctified {
        score *= 1.25;
    }

    let median_ex = (score.max(1.0) * 10.0).round() / 10.0;
    let range_low_ex = ((median_ex * 0.72).max(1.0) * 10.0).round() / 10.0;
    let range_high_ex = ((median_ex * 1.38) * 10.0).round() / 10.0;
    let median_div = ((median_ex / div_rate) * 100.0).round() / 100.0;
    let confidence = if t1_count >= 2.0 || item.plus_gem_levels >= 2 || item.projected_q20_dps >= 650.0 {
        "MEDIUM"
    } else {
        "LOW"
    };

    PriceCheckResult {
        ok: true,
        source: "offline-ml-estimator".into(),
        mode: mode.into(),
        status_used: "offline-statistical".into(),
        median_ex,
        median_div,
        range_low_ex,
        range_high_ex,
        confidence: confidence.into(),
        filtered_fixers: 0,
        deduped_accounts: 0,
        total_found: 0,
        listings: Vec::new(),
        guardrails_applied: vec!["Offline statistical regression (0% GPU / 0 network)".into()],
        error: None,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MerchantListingAudit {
    pub severity: MerchantScamSeverity,
    pub listed_ex_equiv: f64,
    pub ratio_vs_median: f64,
    pub estimated_gold_fee: u64,
    pub gold_tax_arbitrage: bool,
    pub warning: Option<String>,
}

/// Merchant Tab (Ange Async Trading) Divine/Exalted bait, Gold-tax arbitrage & Gold-fee estimator.
pub fn evaluate_merchant_listing(
    listed_amount: f64,
    listed_currency: &str,
    median_ex: f64,
    div_in_ex: f64,
    item_ilvl: u32,
) -> MerchantListingAudit {
    let listed_ex = currency_to_exalted(listed_amount, listed_currency, div_in_ex);
    let ratio = if median_ex > 0.0 { listed_ex / median_ex } else { 1.0 };
    let base_gold = 1200u64 + (item_ilvl as u64).saturating_mul(65);
    let value_gold = (listed_ex.min(10000.0) * 18.0) as u64;
    let estimated_gold_fee = base_gold.saturating_add(value_gold);

    let low_cur = listed_currency.trim().to_lowercase();
    let is_div = low_cur.contains("div");
    let is_ex = low_cur.contains("ex") || low_cur.is_empty();
    let gold_tax_arbitrage = is_ex && listed_amount >= 4000.0;

    if is_div && median_ex > 0.0 && median_ex < div_in_ex * 0.45 && ratio >= 2.5 {
        return MerchantListingAudit {
            severity: MerchantScamSeverity::ScamAlert,
            listed_ex_equiv: listed_ex,
            ratio_vs_median: ratio,
            estimated_gold_fee,
            gold_tax_arbitrage: false,
            warning: Some(format!(
                "ALERTA ANGE: anúncio em Divine ({:.1}x acima da mediana {:.0} Ex) — possível isca Divine/Exalted.",
                ratio, median_ex
            )),
        };
    }
    if gold_tax_arbitrage {
        let eq_div = listed_amount / div_in_ex.max(1.0);
        return MerchantListingAudit {
            severity: MerchantScamSeverity::Caution,
            listed_ex_equiv: listed_ex,
            ratio_vs_median: ratio,
            estimated_gold_fee,
            gold_tax_arbitrage: true,
            warning: Some(format!(
                "ALERTA GOLD-TAX: {:.0} Ex (~{:.1} Div) em Exalted repassa taxa excessiva de Ouro (~{} Gold) ao comprador.",
                listed_amount, eq_div, estimated_gold_fee
            )),
        };
    }
    if median_ex > 0.0 && ratio >= 1.8 {
        return MerchantListingAudit {
            severity: MerchantScamSeverity::Caution,
            listed_ex_equiv: listed_ex,
            ratio_vs_median: ratio,
            estimated_gold_fee,
            gold_tax_arbitrage: false,
            warning: Some(format!("Preço {:.1}x acima da mediana do mercado.", ratio)),
        };
    }
    MerchantListingAudit {
        severity: MerchantScamSeverity::Safe,
        listed_ex_equiv: listed_ex,
        ratio_vs_median: ratio,
        estimated_gold_fee,
        gold_tax_arbitrage: false,
        warning: None,
    }
}

/// Onda L4: Currency Exchange liquidity metric (`vol/h` + tier badge).
#[derive(Debug, Clone)]
pub struct CurrencyLiquidity {
    pub vol_per_hour: f64,
    pub tier: &'static str,
    pub badge: String,
}

pub fn compute_currency_liquidity(volume_24h: f64) -> CurrencyLiquidity {
    let vph = (volume_24h.max(0.0)) / 24.0;
    let tier = if vph >= 500.0 {
        "High"
    } else if vph >= 50.0 {
        "Medium"
    } else {
        "Low"
    };
    let badge = if vph >= 100.0 {
        format!("{:.0} vol/h ({})", vph, tier)
    } else {
        format!("{:.1} vol/h ({})", vph, tier)
    };
    CurrencyLiquidity {
        vol_per_hour: vph,
        tier,
        badge,
    }
}

/// Onda L4: Deterministic <1ms offline instant price estimate returned before any Trade2 HTTP request.
#[derive(Debug, Clone)]
pub struct OfflinePriceEstimate {
    pub estimated_ex: f64,
    pub estimated_div: f64,
    pub confidence: &'static str,
    pub source: &'static str,
}

pub fn estimate_item_price_offline_instant(item: &ParsedItem, div_in_ex: f64) -> OfflinePriceEstimate {
    let div_rate = div_in_ex.max(1.0);
    let est = estimate_rare_item_offline(item, div_rate, "similar");
    let ex = est.median_ex.max(1.0);
    OfflinePriceEstimate {
        estimated_ex: ex,
        estimated_div: ex / div_rate,
        confidence: if est.ok { "INSTANT-EST" } else { "LOW" },
        source: "offline-instant",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_engine::parse_poe2_item;

    #[test]
    fn magic_flask_and_rare_armour_never_emit_empty_trade2_query() {
        let flask_txt = "Item Class: Mana Flasks\nRarity: Magic\nOpaque Medium Mana Flask of the Apprentice\n--------\nRecovers 110 Mana over 3.00 Seconds\nItem Level: 4\n";
        let flask = parse_poe2_item(flask_txt).unwrap();
        let (q_flask, g_flask) = build_trade2_query(&flask, "similar", 10.0);
        let j_flask = q_flask.to_json();
        assert!(j_flask.contains("\"flask.mana\""), "Magic flask must filter category flask.mana: {}", j_flask);
        assert!(j_flask.contains("\"magic\""), "Magic flask must filter rarity magic: {}", j_flask);
        assert!(!g_flask.is_empty());

        let rare_txt = "Item Class: Body Armours\nRarity: Rare\nDamnation Ward\nQuilted Vest\n--------\nEvasion Rating: 49\nItem Level: 4\n--------\n+6% to Fire Resistance\n+6% to Cold Resistance\n";
        let rare = parse_poe2_item(rare_txt).unwrap();
        let (q_rare, _) = build_trade2_query(&rare, "similar", 10.0);
        let j_rare = q_rare.to_json();
        assert!(j_rare.contains("\"Quilted Vest\""), "Rare armour must filter base type Quilted Vest: {}", j_rare);
    }

    #[test]
    fn price_fixer_filter_drops_under_60_percent_outliers() {
        let rows = vec![
            ListingRow { price: 5.0, currency: "exalted".into(), exalted_equiv: 5.0, seller: "fixer1".into(), indexed: "1m".into(), is_stale_fixer: false },
            ListingRow { price: 100.0, currency: "exalted".into(), exalted_equiv: 100.0, seller: "legit1".into(), indexed: "2h".into(), is_stale_fixer: false },
            ListingRow { price: 110.0, currency: "exalted".into(), exalted_equiv: 110.0, seller: "legit2".into(), indexed: "3h".into(), is_stale_fixer: false },
            ListingRow { price: 120.0, currency: "exalted".into(), exalted_equiv: 120.0, seller: "legit3".into(), indexed: "5h".into(), is_stale_fixer: false },
            ListingRow { price: 130.0, currency: "exalted".into(), exalted_equiv: 130.0, seller: "legit4".into(), indexed: "6h".into(), is_stale_fixer: false },
        ];
        let (med, _, _, _, conf, fixers, out) = filter_price_fixers_and_summarize(rows, 120.0);
        assert_eq!(fixers, 1);
        assert!(out[0].is_stale_fixer);
        assert!(med >= 110.0);
        assert_eq!(conf, "MEDIUM");
    }

    #[test]
    fn trade2_query_applies_corrupted_and_fractured_guardrails() {
        let raw = "Item Class: Amulets\nRarity: Unique\nAstramentis\nStellar Amulet\n--------\nItem Level: 82\n--------\n+95 to all Attributes\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, guards) = build_trade2_query(&item, "similar", 10.0);
        assert!(q.to_json().contains("\"corrupted\":{\"option\":\"false\"}"));
        assert!(guards.iter().any(|g| g.contains("Not Corrupted")));
    }

    #[test]
    fn rate_limit_governor_blocks_after_429_and_detects_cloudflare() {
        let mut gov = RateLimitGovernor::new();
        assert!(gov.can_request().is_ok());
        gov.record_response(429, Some("15:60:20"), Some(15));
        assert!(gov.can_request().is_err());
        assert!(is_cloudflare_html_challenge("<!DOCTYPE html><html>Just a moment..."));
        assert!(!is_cloudflare_html_challenge("{\"id\":\"abc\"}"));
    }

    #[test]
    fn trade2_rare_armour_emits_life_and_resistance_stat_filters() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Waxed Jacket\n--------\nItem Level: 81\n--------\n+100 to maximum Life\n+40% to Fire Resistance\n+35% to Cold Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, guards) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("explicit.stat_3299347043"));
        assert!(j.contains("explicit.stat_3372524247"));
        assert!(j.contains("explicit.stat_4220027924"));
        assert!(guards.iter().any(|g| g.contains("Stats:")));
    }

    #[test]
    fn trade2_rare_amulet_emits_spirit_and_skill_level_stat_filters() {
        let raw = "Item Class: Amulets\nRarity: Rare\nGale Torc\nSolar Amulet\n--------\nItem Level: 80\n--------\n+45 to Spirit\n+2 to Level of all Projectile Skills\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, _) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("explicit.stat_3981240776"));
        assert!(j.contains("explicit.stat_709508406"));
    }

    #[test]
    fn trade2_stat_filter_applies_roll_tolerance_min_value() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nIron Hide\nExpert Waxed Jacket\n--------\nItem Level: 80\n--------\n+100 to maximum Life\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q10, _) = build_trade2_query(&item, "similar", 10.0);
        let (q20, _) = build_trade2_query(&item, "similar", 20.0);
        assert!(q10.to_json().contains("\"min\":90"));
        assert!(q20.to_json().contains("\"min\":80"));
    }

    #[test]
    fn trade2_stats_catalog_parses_official_json_structure() {
        let sample = r#"{"result":[{"id":"explicit","entries":[{"id":"explicit.stat_3299347043","text":"+# to maximum Life"},{"id":"explicit.stat_3981240776","text":"+# to Spirit"}]}]}"#;
        let parsed = parse_trade2_stats_json(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, "explicit.stat_3299347043");
        assert_eq!(parsed[1].0, "explicit.stat_3981240776");
    }

    #[test]
    fn trade2_search_url_builder_formats_league_and_query_id() {
        let url = build_trade2_search_url("Conquerors of Wraeclast", "abcXYZ99");
        assert!(url.starts_with("https://"));
        assert!(url.ends_with("/trade2/search/poe2/Conquerors%20of%20Wraeclast/abcXYZ99"));
    }

    #[test]
    fn trade2_rare_boots_emit_movement_speed_and_res_stat_filters() {
        let raw = "Item Class: Boots\nRarity: Rare\nViper Stride\nExpert Lizardscale Boots\n--------\nItem Level: 79\n--------\n30% increased Movement Speed\n+38% to Lightning Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, _) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("explicit.stat_2250533757"));
        assert!(j.contains("explicit.stat_1671376347"));
    }

    #[test]
    fn trade2_base_mode_skips_stat_filters_unlike_similar_mode() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nStorm Coat\nExpert Waxed Jacket\n--------\nItem Level: 81\n--------\n+100 to maximum Life\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q_base, _) = build_trade2_query(&item, "base", 10.0);
        let (q_sim, _) = build_trade2_query(&item, "similar", 10.0);
        assert!(!q_base.to_json().contains("\"stats\""));
        assert!(q_sim.to_json().contains("\"stats\""));
    }

    #[test]
    fn trade2_ptbr_item_mods_map_to_canonical_stat_ids() {
        let raw = "Classe do Item: Peitorais\nRaridade: Raro\nManto Sombrio\nJaqueta Encerada\n--------\nNível do Item: 80\n--------\n+90 de Vida máxima\n+38% de Resistência a Fogo\n+30 de Espírito\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, _) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("explicit.stat_3299347043"));
        assert!(j.contains("explicit.stat_3372524247"));
        assert!(j.contains("explicit.stat_3981240776"));
    }

    // --- Eval Harness v3: Trade2 Engine v2 (T01..T08 & H01..H07) ---

    #[test]
    fn test_trade2_v2_default_securable_and_available_fallback() {
        let raw = "Item Class: Amulets\nRarity: Unique\nAstramentis\nStellar Amulet\n--------\nItem Level: 82\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, guards) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("\"status\":{\"option\":\"securable\"}"), "expected securable default: {}", j);
        assert!(guards.iter().any(|g| g.contains("securable")));
        assert_eq!(select_trade2_status_fallback("securable", 0), Some("available"));
        assert_eq!(select_trade2_status_fallback("securable", 5), None);
    }

    #[test]
    fn test_trade2_v2_sanctified_and_mirrored_guardrails() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nAegis Shell\nExpert Hexer's Robe\n--------\nItem Level: 82\n--------\n+110 to maximum Life\n--------\nSanctified\nMirrored\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, guards) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("\"sanctified\":{\"option\":\"true\"}"), "missing sanctified: {}", j);
        assert!(j.contains("\"mirrored\":{\"option\":\"true\"}"), "missing mirrored: {}", j);
        assert!(guards.iter().any(|g| g.contains("Sanctified=true")));
        assert!(guards.iter().any(|g| g.contains("Mirrored=true")));
    }

    #[test]
    fn test_trade2_v2_equipment_filters_rune_sockets_and_dps() {
        let raw = "Item Class: Crossbows\nRarity: Rare\nDread Bolt\nExpert Bombard Crossbow\n--------\nQuality: +20%\nPhysical Damage: 180-320\nAttacks per Second: 1.60\nSockets: S S\nItem Level: 82\n--------\n+30% to Fire Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, _) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("\"equipment_filters\""), "missing equipment_filters: {}", j);
        assert!(j.contains("\"rune_sockets\":{\"min\":2}"), "missing rune_sockets: {}", j);
        assert!(j.contains("\"dps\":{\"min\":"), "missing dps filter: {}", j);
    }

    #[test]
    fn test_currency_exchange_cdn_parser_and_thin_book_flag() {
        let sample = r#"{"markets":[{"market_pair":["divine","exalted"],"volume_traded":420,"lowest_ratio":118.0,"highest_ratio":122.0},{"market_pair":["mirror","divine"],"volume_traded":8,"lowest_ratio":620.0,"highest_ratio":640.0}]}"#;
        let markets = parse_currency_exchange_cdn_json(sample);
        assert_eq!(markets.len(), 2);
        let (div_ex, thin1) = lookup_currency_pair_ratio(&markets, "divine", "exalted").unwrap();
        assert!((div_ex - 120.0).abs() < 0.01);
        assert!(!thin1);
        let (mir_div, thin2) = lookup_currency_pair_ratio(&markets, "mirror", "divine").unwrap();
        assert!((mir_div - 630.0).abs() < 0.01);
        assert!(thin2);
    }

    #[test]
    fn test_dynamic_stats_matcher_and_pseudo_total_ele_res() {
        let stats_json = r##"{"result":[{"id":"explicit","entries":[{"id":"explicit.stat_999111","text":"#% increased Rarity of Items found"}]}]}"##;
        let cat = Trade2StatsCatalog::from_json(stats_json);
        let raw = "Item Class: Rings\nRarity: Rare\nGold Loop\nGold Ring\n--------\nItem Level: 81\n--------\n25% increased Rarity of Items found\n+35% to Fire Resistance\n+35% to Cold Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let (filters, labels) = build_trade2_stat_filters_with_catalog(&item, "similar", 10.0, Some(&cat), true);
        let j = JVal::arr(filters).to_json();
        assert!(j.contains("pseudo.pseudo_total_elemental_resistance"), "missing pseudo ele res: {}", j);
        assert!(j.contains("explicit.stat_999111"), "missing dynamic catalog stat: {}", j);
        assert!(labels.iter().any(|l| l.starts_with("PseudoEleRes>=")));
    }

    #[test]
    fn test_weighted_sum_stat_group_payload() {
        let g = build_weighted_sum_stat_group(&[("explicit.stat_3372524247", 1.0), ("explicit.stat_4220027924", 1.0)], 75.0);
        let j = g.to_json();
        assert!(j.contains("\"type\":\"weight\""));
        assert!(j.contains("\"min\":75"));
        assert!(j.contains("\"weight\":1"));
    }

    #[test]
    fn test_same_account_bait_deduplication() {
        let rows = vec![
            ListingRow { price: 10.0, currency: "exalted".into(), exalted_equiv: 10.0, seller: "BaitBot".into(), indexed: "1m".into(), is_stale_fixer: false },
            ListingRow { price: 11.0, currency: "exalted".into(), exalted_equiv: 11.0, seller: "BaitBot".into(), indexed: "2m".into(), is_stale_fixer: false },
            ListingRow { price: 12.0, currency: "exalted".into(), exalted_equiv: 12.0, seller: "BaitBot".into(), indexed: "3m".into(), is_stale_fixer: false },
            ListingRow { price: 100.0, currency: "exalted".into(), exalted_equiv: 100.0, seller: "Real1".into(), indexed: "1h".into(), is_stale_fixer: false },
            ListingRow { price: 105.0, currency: "exalted".into(), exalted_equiv: 105.0, seller: "Real2".into(), indexed: "2h".into(), is_stale_fixer: false },
            ListingRow { price: 110.0, currency: "exalted".into(), exalted_equiv: 110.0, seller: "Real3".into(), indexed: "3h".into(), is_stale_fixer: false },
        ];
        let (deduped, removed) = dedup_same_account_listings(rows.clone());
        assert_eq!(removed, 2);
        assert_eq!(deduped.len(), 4);
        let (med, _, _, _, _, fixers, _) = filter_price_fixers_and_summarize(rows, 120.0);
        assert_eq!(fixers, 1);
        assert!(med >= 100.0);
    }

    #[test]
    fn test_rate_limit_governor_multi_window_and_retry_after() {
        let mut gov = RateLimitGovernor::new();
        gov.record_response_full(
            200,
            Some("trade-search-request-limit"),
            Some("Ip"),
            Some("5:10:60,15:60:120,30:300:300"),
            Some("5:10:0,8:60:0,12:300:0"),
            None,
        );
        assert_eq!(gov.windows.len(), 3);
        assert!(gov.required_wait_secs() >= 10);
        assert!(gov.can_request().is_err());
    }

    #[test]
    fn test_heldout_trade2_securable_fallback_to_available() {
        assert_eq!(select_trade2_status_fallback("securable", 0), Some("available"));
        assert_eq!(select_trade2_status_fallback("available", 0), None);
    }

    #[test]
    fn test_heldout_sanctified_trade_filter_and_warning() {
        let raw = "Item Class: Amulets\nRarity: Rare\nSun Charm\nSolar Amulet\n--------\nItem Level: 82\n--------\n+40 to Spirit\n--------\nSanctified\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, guards) = build_trade2_query(&item, "similar", 10.0);
        assert!(q.to_json().contains("\"sanctified\":{\"option\":\"true\"}"));
        assert!(guards.iter().any(|g| g.contains("imodificável")));
    }

    #[test]
    fn test_heldout_rune_sockets_in_equipment_filters() {
        let raw = "Item Class: Body Armours\nRarity: Rare\nIron Carapace\nExpert Plate\n--------\nArmour: 640\nSockets: S S S\nItem Level: 82\n";
        let item = parse_poe2_item(raw).unwrap();
        let (q, _) = build_trade2_query(&item, "similar", 10.0);
        let j = q.to_json();
        assert!(j.contains("\"rune_sockets\":{\"min\":3}"));
        assert!(j.contains("\"ar\":{\"min\":"));
    }

    #[test]
    fn test_heldout_currency_cdn_reverse_pair_ratio() {
        let sample = r#"{"markets":[{"market_pair":["divine","exalted"],"volume_traded":250,"lowest_ratio":100.0,"highest_ratio":100.0}]}"#;
        let markets = parse_currency_exchange_cdn_json(sample);
        let (ex_to_div, thin) = lookup_currency_pair_ratio(&markets, "exalted", "divine").unwrap();
        assert!((ex_to_div - 0.01).abs() < 0.0001);
        assert!(!thin);
    }

    #[test]
    fn test_heldout_dynamic_stats_fuzzy_template_match() {
        let stats_json = r#"{"result":[{"id":"explicit","entries":[{"id":"explicit.stat_777888","text":"+#% to Global Critical Damage Bonus"}]}]}"#;
        let cat = Trade2StatsCatalog::from_json(stats_json);
        let m = cat.match_mod_line("+34% to Global Critical Damage Bonus");
        assert!(m.is_some());
        assert_eq!(m.unwrap().0, "explicit.stat_777888");
    }

    #[test]
    fn test_heldout_bait_dedup_four_to_one() {
        let rows: Vec<ListingRow> = (1..=4)
            .map(|i| ListingRow {
                price: i as f64 * 5.0,
                currency: "exalted".into(),
                exalted_equiv: i as f64 * 5.0,
                seller: "SameFixer".into(),
                indexed: "1m".into(),
                is_stale_fixer: false,
            })
            .collect();
        let (out, removed) = dedup_same_account_listings(rows);
        assert_eq!(out.len(), 1);
        assert_eq!(removed, 3);
    }

    #[test]
    fn test_heldout_rate_limit_tightest_window() {
        let windows = RateLimitGovernor::parse_windows(
            Some("5:10:60,15:60:120,30:300:300"),
            Some("2:10:0,15:60:0,10:300:0"),
        );
        let mut gov = RateLimitGovernor::new();
        gov.windows = windows;
        assert_eq!(gov.required_wait_secs(), 60);
    }

    #[test]
    fn test_poe_ninja_exchange_parser_and_catalog_coverage() {
        assert_eq!(POE_NINJA_EXCHANGE_TYPES.len(), 15);
        assert_eq!(POE_NINJA_STASH_TYPES.len(), 9);
        let url = build_poe_ninja_exchange_url("Dawn of the Hunt", "Currency");
        assert!(url.contains("/poe2/api/economy/exchange/current/overview?league=Dawn%20of%20the%20Hunt&type=Currency"));
        let sample = r#"{"items":[{"id":"divine","name":"Divine Orb"},{"id":"chaos","name":"Chaos Orb"}],"lines":[{"id":"divine","primaryValue":125.0,"volumePrimaryValue":84000.0},{"id":"chaos","primaryValue":4.5,"volumePrimaryValue":12000.0}]}"#;
        let pts = parse_poe_ninja_exchange_json(sample);
        assert_eq!(pts.len(), 2);
        assert_eq!(pts[0].name, "Divine Orb");
        assert!((pts[0].primary_value - 125.0).abs() < 0.01);
    }

    #[test]
    fn test_merchant_tab_divine_exalted_scam_guard() {
        let scam = evaluate_merchant_listing(1.0, "divine", 15.0, 120.0, 82);
        assert_eq!(scam.severity, MerchantScamSeverity::ScamAlert);
        assert!(scam.warning.is_some());
        assert!(scam.estimated_gold_fee > 1200);

        let safe = evaluate_merchant_listing(16.0, "exalted", 15.0, 120.0, 82);
        assert_eq!(safe.severity, MerchantScamSeverity::Safe);
        assert!(safe.warning.is_none());
    }

    #[test]
    fn test_exceptional_item_strips_prefix_and_sets_total_augmented_sockets() {
        let raw = "Item Class: Bows\nRarity: Normal\nExceptional Dualstring Bow\n--------\nQuality: +24% (augmented)\nSockets: S S S\n--------\nItem Level: 82\n";
        let item = crate::item_engine::parse_poe2_item(raw).expect("must parse exceptional bow");
        assert!(item.is_exceptional);
        let (q, guardrails) = build_trade2_query(&item, "similar", 10.0);
        let js = q.to_json();
        assert!(js.contains("\"type\":\"Dualstring Bow\""), "must strip Exceptional prefix: {}", js);
        assert!(js.contains("\"total_augmented_sockets\":{\"min\":3}"), "must enforce 3 sockets: {}", js);
        assert!(guardrails.iter().any(|g| g.contains("Exceptional")));
    }

    #[test]
    fn test_poe2scout_path_and_json_parser() {
        assert_eq!(POE2SCOUT_HOST, "api.poe2scout.com");
        let cp = build_poe2scout_currency_path("Dawn of the Hunt");
        assert_eq!(cp, "/items/currency/currency?league=Dawn%20of%20the%20Hunt");
        let up = build_poe2scout_unique_path("Standard", "Accessory");
        assert_eq!(up, "/items/unique/accessory?league=Standard");
        let sample = r#"{"items":[{"apiId":"divine","text":"Divine Orb","currentPrice":132.5,"volume":4200},{"apiId":"chaos","text":"Chaos Orb","currentPrice":4.2,"volume":980}]}"#;
        let pts = parse_poe2scout_items_json(sample);
        assert_eq!(pts.len(), 2);
        assert_eq!(pts[0].name, "Divine Orb");
        assert!((pts[0].primary_value - 132.5).abs() < 0.01);
    }

    #[test]
    fn test_offline_rare_estimator_calibrated_bands() {
        let raw = "Item Class: Boots\nRarity: Rare\nStorm Stride\nExpert Greaves\n--------\nItem Level: 82\n--------\n{ Prefix Modifier \"Hellion's\" (Tier: 1) }\n35% increased Movement Speed\n{ Prefix Modifier \"Vigorous\" (Tier: 1) }\n+115 to maximum Life\n+42% to Fire Resistance\n+38% to Cold Resistance\n+24% to Chaos Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let est = estimate_rare_item_offline(&item, 120.0, "similar");
        assert!(est.ok);
        assert_eq!(est.source, "offline-ml-estimator");
        assert!(est.median_ex >= 100.0, "high-tier ilvl82 35% MS boots should estimate >= 100 Ex, got {}", est.median_ex);
        assert!(est.range_low_ex < est.median_ex && est.median_ex < est.range_high_ex);
        assert_eq!(est.confidence, "MEDIUM");
    }

    #[test]
    fn test_wave2_pseudo_stats_complexity_raii_roll_ramp_and_glyphs() {
        let raw = "Item Class: Rings\nRarity: Rare\nVortex Coil\nRuby Ring\n--------\nItem Level: 82\n--------\n+25% to Fire Resistance (implicit)\n+15% to all Elemental Resistances\n+35% to Cold Resistance\n+20 to all Attributes\n+25 to Dexterity\n";
        let item = parse_poe2_item(raw).unwrap();
        let ps = compute_pseudo_stat_summary(&item);
        // 25 (imp fire) + 15*3 (all ele) + 35 (cold) = 105
        assert!((ps.total_ele_res - 105.0).abs() < 0.01, "expected 105 ele res, got {}", ps.total_ele_res);
        // 20*3 (all attr) + 25 (dex) = 85
        assert!((ps.total_attributes - 85.0).abs() < 0.01, "expected 85 attrs, got {}", ps.total_attributes);
        assert_eq!(ps.open_prefixes + ps.open_suffixes, 2);
        assert!(trade2_query_exceeds_unauth_budget(7, false));
        assert!(!trade2_query_exceeds_unauth_budget(6, false));
        assert!(!trade2_query_exceeds_unauth_budget(9, true));
        // Null RAII guards must drop cleanly without crashing
        let _dc = crate::win32::OwnedDc(std::ptr::null_mut());
        let _obj = crate::win32::OwnedGdiObj(std::ptr::null_mut());
        // Monotonic lightness roll ramp tokens distinct from Okabe-Ito rail
        assert_ne!(crate::poe2_theme::ROLL_BAR_TRACK, crate::poe2_theme::ROLL_BAR_TOP);
        assert_ne!(crate::poe2_theme::ROLL_BAR_TOP, crate::poe2_theme::VAAL_IDENTITY_RAIL);
        // Dynamic KB+M vs Gamepad prompt glyph
        assert_eq!(crate::xinput::active_prompt_glyph(false, "Ctrl+D", "LB+X"), "Ctrl+D");
        assert_eq!(crate::xinput::active_prompt_glyph(true, "Ctrl+D", "LB+X"), "LB+X");

        // Onda 3 (#2): Real currency normalization catches 5 Annulments (~250 Ex) exceeding 100 Ex budget
        let econ = LiveEconomyCache::new();
        let norm = normalize_trade2_listing_to_ex(5.0, "Orb of Annulment", 100.0, &econ);
        assert!(norm.real_ex_value >= 200.0 && norm.exceeds_budget && norm.is_misleading_conversion);
        let fair = normalize_trade2_listing_to_ex(45.0, "Exalted Orb", 100.0, &econ);
        assert!(!fair.exceeds_budget && !fair.is_misleading_conversion);

        // Onda 3 (#6): Salvage & Reforge 3:1 Micro-Card tags
        let ws = parse_poe2_item("Item Class: Waystones\nRarity: Normal\nWaystone (Tier 12)\n--------\nItem Level: 79\n").unwrap();
        assert_eq!(crate::hud::detect_salvage_or_reforge_tag(&ws), Some("[REFORGE 3:1]"));
        let qual = parse_poe2_item("Item Class: Bows\nRarity: Normal\nDualstring Bow\n--------\nQuality: +14% (augmented)\nSockets: S\n--------\nItem Level: 60\n").unwrap();
        assert_eq!(crate::hud::detect_salvage_or_reforge_tag(&qual), Some("[SALVAGE]"));
    }

    #[test]
    fn test_merchant_gold_tax_arbitrage_flag() {
        let arb = evaluate_merchant_listing(5400.0, "exalted", 5200.0, 120.0, 82);
        assert!(arb.gold_tax_arbitrage);
        assert_eq!(arb.severity, MerchantScamSeverity::Caution);
        assert!(arb.warning.as_deref().unwrap_or("").contains("GOLD-TAX"));
        assert!(arb.estimated_gold_fee > 90_000);
    }

    #[test]
    fn test_onda_l_currency_liquidity_and_offline_instant() {
        let hi = compute_currency_liquidity(84_000.0);
        assert!((hi.vol_per_hour - 3500.0).abs() < 0.01);
        assert_eq!(hi.tier, "High");
        assert!(hi.badge.contains("vol/h"));

        let lo = compute_currency_liquidity(48.0);
        assert!((lo.vol_per_hour - 2.0).abs() < 0.01);
        assert_eq!(lo.tier, "Low");

        let t0 = std::time::Instant::now();
        let raw = "Item Class: Boots\nRarity: Rare\nStorm Stride\nExpert Greaves\n--------\nItem Level: 82\n--------\n35% increased Movement Speed\n+115 to maximum Life\n+42% to Fire Resistance\n";
        let item = parse_poe2_item(raw).unwrap();
        let est = estimate_item_price_offline_instant(&item, 120.0);
        assert!(t0.elapsed().as_millis() < 50, "offline instant estimate must run before Trade2 API in <50ms");
        assert!(est.estimated_ex > 0.0);
        assert!((est.estimated_div - (est.estimated_ex / 120.0)).abs() < 0.01);
        assert_eq!(est.source, "offline-instant");
    }

    #[test]
    fn test_onda_p3_market_liquidity_and_cornering_guard() {
        let cornered = vec![
            ListingRow { price: 10.0, currency: "divine".into(), exalted_equiv: 1200.0, seller: "Whale1".into(), indexed: "5m".into(), is_stale_fixer: false },
            ListingRow { price: 10.5, currency: "divine".into(), exalted_equiv: 1260.0, seller: "Whale1".into(), indexed: "6m".into(), is_stale_fixer: false },
            ListingRow { price: 11.0, currency: "divine".into(), exalted_equiv: 1320.0, seller: "Whale1".into(), indexed: "7m".into(), is_stale_fixer: false },
            ListingRow { price: 12.0, currency: "divine".into(), exalted_equiv: 1440.0, seller: "Whale2".into(), indexed: "8m".into(), is_stale_fixer: false },
        ];
        let g = evaluate_market_liquidity_guard(&cornered);
        assert!(g.low_liquidity);
        assert!(g.cornered_market);
        assert_eq!(g.unique_sellers, 2);
        assert_eq!(g.top_seller_share_pct, 75);

        let healthy: Vec<ListingRow> = (1..=12)
            .map(|i| ListingRow {
                price: 4.0,
                currency: "divine".into(),
                exalted_equiv: 480.0,
                seller: format!("Seller{}", i),
                indexed: "10m".into(),
                is_stale_fixer: false,
            })
            .collect();
        let gh = evaluate_market_liquidity_guard(&healthy);
        assert!(!gh.low_liquidity);
        assert!(!gh.cornered_market);
        assert_eq!(gh.unique_sellers, 12);
    }
}

// ============================================================================
// Onda P3 — Trade2 Market Liquidity, Seller Diversity & Cornering Guard
// ============================================================================

#[derive(Debug, Clone)]
pub struct MarketLiquidityGuard {
    pub listing_count: usize,
    pub unique_sellers: usize,
    pub top_seller_share_pct: u32,
    pub low_liquidity: bool,
    pub cornered_market: bool,
    pub summary_badge: String,
}

/// Evaluates Trade2 Instant Buyout seller diversity and flags thin (<10 listings)
/// or cornered markets (single seller controls >= 40% of listings).
pub fn evaluate_market_liquidity_guard(listings: &[ListingRow]) -> MarketLiquidityGuard {
    let listing_count = listings.len();
    let mut seller_counts: HashMap<String, usize> = HashMap::new();
    for r in listings {
        let key = r.seller.trim().to_ascii_lowercase();
        *seller_counts.entry(key).or_insert(0) += 1;
    }
    let unique_sellers = seller_counts.len();
    let max_by_one = seller_counts.values().copied().max().unwrap_or(0);
    let top_seller_share_pct = if listing_count > 0 {
        ((max_by_one as f64 / listing_count as f64) * 100.0).round() as u32
    } else {
        0
    };
    let low_liquidity = listing_count < 10;
    let cornered_market = listing_count >= 3 && (top_seller_share_pct >= 40 || (unique_sellers <= 2 && listing_count >= 4));
    let summary_badge = if cornered_market {
        format!("ALERTA MERCADO CONCENTRADO · {} listagens ({} vendedores, {}% top)", listing_count, unique_sellers, top_seller_share_pct)
    } else if low_liquidity {
        format!("BAIXA LIQUIDEZ (<10) · {} listagens ({} vendedores)", listing_count, unique_sellers)
    } else {
        format!("{} listagens · {} vendedores · alta liquidez", listing_count, unique_sellers)
    };
    MarketLiquidityGuard {
        listing_count,
        unique_sellers,
        top_seller_share_pct,
        low_liquidity,
        cornered_market,
        summary_badge,
    }
}

// ============================================================================
// Onda R1, R4 & S3 — Alva Gold-Tax Router, Unique Breakpoints & Cloudflare URL
// ============================================================================

#[derive(Debug, Clone)]
pub struct GoldTaxRoute {
    pub receive_currency: String,
    pub receive_units: u32,
    pub gold_per_unit: u32,
    pub total_gold: u64,
    pub high_tax_warning: bool,
    pub advice: String,
}

/// Evaluates PoE 2 Currency Exchange (Alva) per-unit Gold tax on the received ("I Want") side.
pub fn evaluate_currency_gold_tax_route(receive_currency: &str, receive_units: u32) -> GoldTaxRoute {
    let key = receive_currency.trim().to_ascii_lowercase();
    let gold_per_unit: u32 = if key.contains("mirror") {
        25_000
    } else if key.contains("lock") || key.contains("hinekora") {
        6_000
    } else if key.contains("chance")
        || key.contains("annul")
        || key.contains("artificer")
        || key.contains("gcp")
        || key.contains("perfect jeweller")
    {
        1_000
    } else if key.contains("divine") {
        800
    } else if key.contains("bauble") {
        750
    } else if key.contains("greater jeweller") {
        600
    } else if key.contains("whetstone") || key.contains("etcher") {
        500
    } else if key.contains("scrap") {
        250
    } else if key.contains("alch") || key.contains("aug") {
        200
    } else if key.contains("chaos") || key.contains("vaal") {
        160
    } else if key.contains("exalt") || key.contains("regal") {
        120
    } else if key.contains("transmut") {
        50
    } else {
        150
    };
    let total_gold = (gold_per_unit as u64) * (receive_units as u64);
    let high_tax_warning = total_gold >= 10_000;
    let advice = if high_tax_warning {
        format!(
            "ALTO GOLD TAX ({}g): prefira receber em denominações maiores (Divines 800g/un ou Locks 6.000g/un) em vez de quebrar em {}x {}.",
            total_gold, receive_units, receive_currency
        )
    } else {
        format!("Taxa eficiente ({}g total · {}g/un).", total_gold, gold_per_unit)
    };
    GoldTaxRoute {
        receive_currency: receive_currency.trim().to_string(),
        receive_units,
        gold_per_unit,
        total_gold,
        high_tax_warning,
        advice,
    }
}

/// Exponential tail pricing multiplier for top-percentile GG rolls (90%/95%/98%/99%+).
pub fn exponential_roll_tail_multiplier(roll_pct: f64) -> f64 {
    if roll_pct >= 0.99 {
        12.0
    } else if roll_pct >= 0.98 {
        5.0
    } else if roll_pct >= 0.95 {
        2.2
    } else if roll_pct >= 0.90 {
        1.3
    } else {
        1.0
    }
}

/// Flags high-value PoE 2 unique roll breakpoints (e.g. The Adorned 58%, Headhunter 3 charm slots).
pub fn evaluate_unique_roll_breakpoint(unique_name: &str, roll_val: f64) -> Option<String> {
    let low = unique_name.trim().to_ascii_lowercase();
    if low.contains("adorned") {
        if roll_val >= 58.0 {
            Some(format!("The Adorned {:.0}% >= 58% breakpoint (multiplicador premium)", roll_val))
        } else {
            Some(format!("The Adorned {:.0}% abaixo do breakpoint de 58%", roll_val))
        }
    } else if low.contains("headhunter") {
        if roll_val >= 3.0 {
            Some("Headhunter 3 Charm Slots (rolagem máxima premium)".into())
        } else {
            Some(format!("Headhunter {:.0} Charm Slot(s)", roll_val))
        }
    } else if low.contains("ingenuity") && roll_val >= 75.0 {
        Some(format!("Ingenuity {:.0}% >= 75% breakpoint (tier alto)", roll_val))
    } else {
        None
    }
}

/// Zero-WebView Cloudflare session recovery URL (opens in user's default browser).
pub fn build_cloudflare_recovery_url(league: &str) -> String {
    let encoded = league.trim().replace(' ', "%20");
    format!("https://www.pathofexile.com/trade2/search/poe2/{}", encoded)
}

#[cfg(test)]
mod onda_r_tests {
    use super::*;

    #[test]
    fn test_onda_r1_gold_tax_asymmetry() {
        let up = evaluate_currency_gold_tax_route("Divine Orb", 1);
        assert_eq!(up.total_gold, 800);
        assert!(!up.high_tax_warning);

        let down = evaluate_currency_gold_tax_route("Exalted Orb", 298);
        assert_eq!(down.total_gold, 35_760);
        assert!(down.high_tax_warning);

        let locks = evaluate_currency_gold_tax_route("Hinekora's Lock", 4);
        assert_eq!(locks.total_gold, 24_000);
    }

    #[test]
    fn test_onda_r4_breakpoints_and_tail_and_cloudflare() {
        assert!((exponential_roll_tail_multiplier(0.995) - 12.0).abs() < 0.01);
        assert!((exponential_roll_tail_multiplier(0.96) - 2.2).abs() < 0.01);
        assert!(evaluate_unique_roll_breakpoint("The Adorned", 60.0).unwrap().contains("58%"));
        assert!(evaluate_unique_roll_breakpoint("Headhunter", 3.0).unwrap().contains("3 Charm Slots"));
        assert!(build_cloudflare_recovery_url("Conquerors of Wraeclast").contains("Conquerors%20of%20Wraeclast"));
    }
}
