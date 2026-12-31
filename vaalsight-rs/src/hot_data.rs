#![allow(dead_code)]
//! Hot-Updatable External RePoE2 Data Pack Loader with Mandatory SHA-256 Verification.
//! Allows instant patch-day updates to affix tiers, ilvl breakpoints, and Rune/Soul Core
//! tables without rebuilding VaalSight.exe — while cryptographically rejecting tampered files.

use crate::json_mini::{parse_json, JVal};
use crate::updater::sha256_hex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq)]
pub struct HotTierBracket {
    pub tier: u8,
    pub min_val: f64,
    pub max_val: f64,
    pub min_ilvl: u32,
}

#[derive(Debug, Clone)]
pub struct HotAffixRule {
    pub family: String,
    pub kind: String,
    pub needles: Vec<String>,
    pub tiers: Vec<HotTierBracket>,
}

#[derive(Debug, Clone)]
pub struct HotRuneEntry {
    pub name: String,
    pub weapon_effect: String,
    pub armour_effect: String,
}

#[derive(Debug, Clone)]
pub struct HotDataPack {
    pub schema_version: String,
    pub patch_version: String,
    pub sha256: String,
    pub affix_rules: Vec<HotAffixRule>,
    pub runes: Vec<HotRuneEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotDataError {
    Io(String),
    ChecksumFormat(String),
    ChecksumMismatch { expected: String, actual: String },
    SignatureRejected(String),
    ParseError(String),
}

static ACTIVE_HOT_PACK: OnceLock<Option<HotDataPack>> = OnceLock::new();

impl HotDataPack {
    /// Verifies raw JSON bytes against an expected SHA-256 hex digest before parsing.
    pub fn from_verified_bytes(json_bytes: &[u8], expected_sha256: &str) -> Result<Self, HotDataError> {
        let clean_expected = expected_sha256
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if clean_expected.len() != 64 || !clean_expected.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(HotDataError::ChecksumFormat(
                "expected 64-char hex SHA-256 digest".into(),
            ));
        }

        let actual = sha256_hex(json_bytes);
        if actual != clean_expected {
            return Err(HotDataError::ChecksumMismatch {
                expected: clean_expected,
                actual,
            });
        }

        let text = std::str::from_utf8(json_bytes)
            .map_err(|e| HotDataError::ParseError(format!("invalid UTF-8: {}", e)))?;
        let root = parse_json(text);
        if !matches!(root, JVal::Obj(_)) {
            return Err(HotDataError::ParseError("malformed JSON root".into()));
        }

        let schema_version = root
            .get_str("schema_version")
            .unwrap_or("1.0")
            .to_string();
        let patch_version = root
            .get_str("patch_version")
            .unwrap_or("1.0.1")
            .to_string();

        let mut affix_rules = Vec::new();
        if let Some(JVal::Arr(arr)) = root.get("affix_rules") {
            for item in arr {
                if let Some(rule) = parse_affix_rule(item) {
                    affix_rules.push(rule);
                }
            }
        }

        let mut runes = Vec::new();
        if let Some(JVal::Arr(arr)) = root.get("runes") {
            for item in arr {
                let name = item.get_str("name").unwrap_or("").trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let weapon_effect = item.get_str("weapon_effect").unwrap_or("").to_string();
                let armour_effect = item.get_str("armour_effect").unwrap_or("").to_string();
                runes.push(HotRuneEntry {
                    name,
                    weapon_effect,
                    armour_effect,
                });
            }
        }

        Ok(Self {
            schema_version,
            patch_version,
            sha256: actual,
            affix_rules,
            runes,
        })
    }

    /// Loads `json_path` and verifies it against `sha_path` (which contains `<hex>  <filename>`).
    pub fn load_verified(json_path: &Path, sha_path: &Path) -> Result<Self, HotDataError> {
        let json_bytes = std::fs::read(json_path)
            .map_err(|e| HotDataError::Io(format!("read {}: {}", json_path.display(), e)))?;
        let sha_text = std::fs::read_to_string(sha_path)
            .map_err(|e| HotDataError::Io(format!("read {}: {}", sha_path.display(), e)))?;
        Self::from_verified_bytes(&json_bytes, &sha_text)
    }

    /// Verifies raw JSON bytes against an RFC 8032 Ed25519 SignedEnvelope + anti-rollback floor.
    pub fn from_signed_envelope(
        json_bytes: &[u8],
        envelope: &crate::crypto_ed25519::SignedEnvelope,
        pubkey: &[u8; 32],
        min_sequence_number: u64,
    ) -> Result<Self, HotDataError> {
        envelope
            .verify_with_anti_rollback(pubkey, json_bytes, min_sequence_number)
            .map_err(HotDataError::SignatureRejected)?;
        Self::from_verified_bytes(json_bytes, &envelope.payload_sha256)
    }

    /// Parses a detached `.sig.json` SignedEnvelope file and verifies it alongside `json_bytes`.
    pub fn verify_detached_sig_json(
        json_bytes: &[u8],
        sig_json: &str,
        pubkey: &[u8; 32],
        min_sequence_number: u64,
    ) -> Result<Self, HotDataError> {
        Self::verify_detached_sig_json_with_expiry(json_bytes, sig_json, pubkey, min_sequence_number, 0)
    }

    /// Verifies detached `.sig.json` with Ed25519 + anti-rollback + anti-freeze signed expiration (`expires_unix_ts`).
    pub fn verify_detached_sig_json_with_expiry(
        json_bytes: &[u8],
        sig_json: &str,
        pubkey: &[u8; 32],
        min_sequence_number: u64,
        now_unix_ts: u64,
    ) -> Result<Self, HotDataError> {
        let v = parse_json(sig_json);
        let expires = v.get_u64("expires_unix_ts").filter(|&ts| ts > 0);
        let env = crate::crypto_ed25519::SignedEnvelope {
            schema_version: v.get_u64("schema_version").unwrap_or(1) as u32,
            sequence_number: v.get_u64("sequence_number").unwrap_or(0),
            payload_sha256: v.get_str("payload_sha256").unwrap_or("").to_string(),
            signature_hex: v.get_str("signature_hex").unwrap_or("").to_string(),
        };
        env.verify_with_anti_rollback_and_expiry(pubkey, json_bytes, min_sequence_number, expires, now_unix_ts)
            .map_err(HotDataError::SignatureRejected)?;
        Self::from_verified_bytes(json_bytes, &env.payload_sha256)
    }

    /// Looks up a hot-patched affix override matching a lowercased mod line.
    pub fn match_affix_override(&self, mod_lower: &str, value: f64) -> Option<(String, String, u8, u8, u32, u8)> {
        for rule in &self.affix_rules {
            if rule.needles.iter().any(|n| mod_lower.contains(n.as_str())) {
                let max_tiers = rule.tiers.len().max(1) as u8;
                for br in &rule.tiers {
                    if value >= br.min_val && value <= br.max_val {
                        let span = (br.max_val - br.min_val).max(0.001);
                        let perf = (((value - br.min_val) / span) * 100.0).clamp(0.0, 100.0).round() as u8;
                        return Some((
                            rule.family.clone(),
                            rule.kind.clone(),
                            br.tier,
                            max_tiers,
                            br.min_ilvl,
                            perf,
                        ));
                    }
                }
                if let Some(last) = rule.tiers.last() {
                    return Some((
                        rule.family.clone(),
                        rule.kind.clone(),
                        last.tier,
                        max_tiers,
                        last.min_ilvl,
                        50,
                    ));
                }
            }
        }
        None
    }

    /// Normalizes a RePoE2-style `mods.min.json` payload into a deterministic `HotDataPack`
    /// ready for SHA-256 hashing and Ed25519 signing (Onda D RePoE2 pipeline).
    pub fn from_repoe2_mods_json(mods_json: &str, patch_version: &str) -> Result<Self, HotDataError> {
        let root = parse_json(mods_json);
        let entries = match root {
            JVal::Obj(map) => map,
            _ => return Err(HotDataError::ParseError("RePoE2 mods root must be a JSON object".into())),
        };

        let mut by_family: std::collections::BTreeMap<String, (String, Vec<String>, Vec<HotTierBracket>)> =
            std::collections::BTreeMap::new();
        for (_mod_id, val) in entries {
            let gen = val.get_str("generation_type").unwrap_or("").to_ascii_lowercase();
            let kind = if gen == "prefix" {
                "Prefix"
            } else if gen == "suffix" {
                "Suffix"
            } else {
                continue;
            };
            let min_ilvl = val.get_u64("required_level").unwrap_or(1) as u32;
            let family = val
                .get_str_vec("groups")
                .into_iter()
                .next()
                .or_else(|| val.get_str("name").map(String::from))
                .unwrap_or_default();
            if family.is_empty() {
                continue;
            }
            let stats = match val.get("stats") {
                Some(JVal::Arr(arr)) => arr,
                _ => continue,
            };
            let Some(first_stat) = stats.first() else {
                continue;
            };
            let stat_id = first_stat.get_str("id").unwrap_or("").trim();
            let min_val = first_stat.get_f64("min").unwrap_or(0.0);
            let max_val = first_stat.get_f64("max").unwrap_or(min_val);
            if stat_id.is_empty() || (min_val == 0.0 && max_val == 0.0) {
                continue;
            }
            let needle = stat_id.replace('_', " ").to_ascii_lowercase();
            let entry = by_family
                .entry(family)
                .or_insert_with(|| (kind.to_string(), vec![needle.clone()], Vec::new()));
            if !entry.1.contains(&needle) {
                entry.1.push(needle);
            }
            entry.2.push(HotTierBracket {
                tier: 1,
                min_val,
                max_val,
                min_ilvl,
            });
        }

        let mut affix_rules = Vec::new();
        for (family, (kind, needles, mut tiers)) in by_family {
            tiers.sort_by(|a, b| {
                b.max_val
                    .partial_cmp(&a.max_val)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.min_ilvl.cmp(&a.min_ilvl))
            });
            for (idx, t) in tiers.iter_mut().enumerate() {
                t.tier = (idx + 1).min(255) as u8;
            }
            affix_rules.push(HotAffixRule {
                family,
                kind,
                needles,
                tiers,
            });
        }

        let mut pack = Self {
            schema_version: "1.0".to_string(),
            patch_version: patch_version.to_string(),
            sha256: String::new(),
            affix_rules,
            runes: Vec::new(),
        };
        let canon = pack.to_canonical_json();
        pack.sha256 = sha256_hex(canon.as_bytes());
        Ok(pack)
    }

    /// Serializes this `HotDataPack` into deterministic JSON suitable for SHA-256 + Ed25519 signing.
    pub fn to_canonical_json(&self) -> String {
        let rules_json: Vec<JVal> = self
            .affix_rules
            .iter()
            .map(|r| {
                JVal::obj(vec![
                    ("family", JVal::str_v(&r.family)),
                    ("kind", JVal::str_v(&r.kind)),
                    ("needles", JVal::arr(r.needles.iter().map(JVal::str_v).collect())),
                    (
                        "tiers",
                        JVal::arr(
                            r.tiers
                                .iter()
                                .map(|t| {
                                    JVal::obj(vec![
                                        ("tier", JVal::uint(t.tier as u64)),
                                        ("min_val", JVal::num(t.min_val)),
                                        ("max_val", JVal::num(t.max_val)),
                                        ("min_ilvl", JVal::uint(t.min_ilvl as u64)),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ])
            })
            .collect();
        let runes_json: Vec<JVal> = self
            .runes
            .iter()
            .map(|r| {
                JVal::obj(vec![
                    ("name", JVal::str_v(&r.name)),
                    ("weapon_effect", JVal::str_v(&r.weapon_effect)),
                    ("armour_effect", JVal::str_v(&r.armour_effect)),
                ])
            })
            .collect();
        JVal::obj(vec![
            ("schema_version", JVal::str_v(&self.schema_version)),
            ("patch_version", JVal::str_v(&self.patch_version)),
            ("affix_rules", JVal::arr(rules_json)),
            ("runes", JVal::arr(runes_json)),
        ])
        .to_json()
    }
}

fn parse_affix_rule(item: &JVal) -> Option<HotAffixRule> {
    let family = item.get_str("family")?.trim().to_string();
    let kind = item.get_str("kind").unwrap_or("Prefix").trim().to_string();
    let needles: Vec<String> = item
        .get_str_vec("needles")
        .into_iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    if needles.is_empty() {
        return None;
    }
    let mut tiers = Vec::new();
    let tier_items = match item.get("tiers") {
        Some(JVal::Arr(arr)) => arr,
        _ => return None,
    };
    for t in tier_items {
        let tier = t.get_f64("tier").unwrap_or(1.0) as u8;
        let min_val = t.get_f64("min_val").unwrap_or(0.0);
        let max_val = t.get_f64("max_val").unwrap_or(min_val);
        let min_ilvl = t.get_f64("min_ilvl").unwrap_or(1.0) as u32;
        tiers.push(HotTierBracket {
            tier,
            min_val,
            max_val,
            min_ilvl,
        });
    }
    if tiers.is_empty() {
        return None;
    }
    Some(HotAffixRule {
        family,
        kind,
        needles,
        tiers,
    })
}

/// Discovers candidate paths for an external verified RePoE2 hot-data pack.
pub fn discover_hot_pack_paths() -> Vec<(PathBuf, PathBuf)> {
    let mut out = Vec::new();
    if let Ok(env_p) = std::env::var("VAALSIGHT_DATA_PACK") {
        let jp = PathBuf::from(env_p);
        let sp = PathBuf::from(format!("{}.sha256", jp.display()));
        out.push((jp, sp));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(local).join("VaalSight").join("data");
        out.push((base.join("repoe2-data.json"), base.join("repoe2-data.json.sha256")));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local_data = dir.join("data");
            out.push((
                local_data.join("repoe2-data.json"),
                local_data.join("repoe2-data.json.sha256"),
            ));
        }
    }
    let cwd_data = PathBuf::from("data");
    out.push((
        cwd_data.join("repoe2-data.json"),
        cwd_data.join("repoe2-data.json.sha256"),
    ));
    out
}

/// Lazily loads and caches the verified external hot-data pack (if present and valid).
/// If a detached `.sig.json` exists, verification fails closed: `VAALSIGHT_ED25519_PUBKEY`
/// MUST be configured and Ed25519 + anti-rollback + signed expiration MUST pass.
pub fn active_hot_pack() -> Option<&'static HotDataPack> {
    ACTIVE_HOT_PACK
        .get_or_init(|| {
            let env_pk = std::env::var("VAALSIGHT_ED25519_PUBKEY")
                .ok()
                .and_then(|h| crate::crypto_ed25519::decode_hex(&h))
                .filter(|v| v.len() == 32)
                .map(|v| {
                    let mut arr = [0u8; 32];
                    arr.copy_from_slice(&v);
                    arr
                });
            let now_unix_ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            for (jp, sp) in discover_hot_pack_paths() {
                if jp.exists() && sp.exists() {
                    let sig_path = PathBuf::from(format!("{}.sig.json", jp.display()));
                    if sig_path.exists() {
                        // Fail closed when a detached signature file is present: never fall back to SHA-256-only.
                        let Some(pk) = env_pk else {
                            continue;
                        };
                        let (Ok(bytes), Ok(sig_txt)) = (std::fs::read(&jp), std::fs::read_to_string(&sig_path)) else {
                            continue;
                        };
                        if let Ok(pack) = HotDataPack::verify_detached_sig_json_with_expiry(
                            &bytes,
                            &sig_txt,
                            &pk,
                            1,
                            now_unix_ts,
                        ) {
                            return Some(pack);
                        }
                        continue;
                    }
                    if let Ok(pack) = HotDataPack::load_verified(&jp, &sp) {
                        return Some(pack);
                    }
                }
            }
            None
        })
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_PACK: &str = r#"{
      "schema_version": "1.0",
      "patch_version": "1.0.2-hotfix",
      "affix_rules": [
        {
          "family": "Maximum Life",
          "kind": "Prefix",
          "needles": ["to maximum life", "de vida máxima"],
          "tiers": [
            {"tier": 1, "min_val": 140, "max_val": 160, "min_ilvl": 84},
            {"tier": 2, "min_val": 115, "max_val": 139, "min_ilvl": 76}
          ]
        }
      ],
      "runes": [
        {
          "name": "Soul Core of Zalatl",
          "weapon_effect": "Recover 2% of Mana on Kill",
          "armour_effect": "2% increased maximum Mana"
        }
      ]
    }"#;

    #[test]
    fn test_hot_data_pack_sha256_verified_load_and_override() {
        let digest = sha256_hex(SAMPLE_PACK.as_bytes());
        let pack = HotDataPack::from_verified_bytes(SAMPLE_PACK.as_bytes(), &digest)
            .expect("valid pack must load");
        assert_eq!(pack.patch_version, "1.0.2-hotfix");
        assert_eq!(pack.affix_rules.len(), 1);
        assert_eq!(pack.runes.len(), 1);
        let hit = pack
            .match_affix_override("+150 to maximum life", 150.0)
            .expect("override should match");
        assert_eq!(hit.2, 1); // T1
        assert_eq!(hit.4, 84); // ilvl 84
        assert_eq!(hit.5, 50); // 50% roll perfection
    }

    #[test]
    fn test_heldout_hot_data_pack_rejects_tampered_sha256() {
        let digest = sha256_hex(SAMPLE_PACK.as_bytes());
        let tampered = SAMPLE_PACK.replace("160", "999");
        let err = HotDataPack::from_verified_bytes(tampered.as_bytes(), &digest)
            .expect_err("tampered pack must be rejected");
        assert!(matches!(err, HotDataError::ChecksumMismatch { .. }));
    }

    #[test]
    fn test_hot_data_enforces_ed25519_signed_envelope_and_anti_rollback() {
        let digest = sha256_hex(SAMPLE_PACK.as_bytes());
        let sig_json = format!(
            r#"{{"schema_version":1,"sequence_number":3,"payload_sha256":"{}","signature_hex":"{}"}}"#,
            digest,
            "00".repeat(64)
        );
        let pk = [0u8; 32];
        let err_rb = HotDataPack::verify_detached_sig_json(SAMPLE_PACK.as_bytes(), &sig_json, &pk, 5)
            .expect_err("rollback seq must be rejected");
        assert!(matches!(err_rb, HotDataError::SignatureRejected(_)));

        let err_sig = HotDataPack::verify_detached_sig_json(SAMPLE_PACK.as_bytes(), &sig_json, &pk, 1)
            .expect_err("forged Ed25519 signature must be rejected");
        assert!(matches!(err_sig, HotDataError::SignatureRejected(_)));
    }

    #[test]
    fn test_repoe2_mods_json_normalization_and_canonical_roundtrip() {
        let repoe2 = r#"{
            "IncreasedLife1": {
                "generation_type": "prefix",
                "groups": ["IncreasedLife"],
                "required_level": 44,
                "stats": [{"id": "base_maximum_life", "min": 60, "max": 79}]
            },
            "IncreasedLife2": {
                "generation_type": "prefix",
                "groups": ["IncreasedLife"],
                "required_level": 82,
                "stats": [{"id": "base_maximum_life", "min": 130, "max": 149}]
            },
            "FireResist1": {
                "generation_type": "suffix",
                "groups": ["FireResistance"],
                "required_level": 75,
                "stats": [{"id": "base_fire_damage_resistance_%", "min": 42, "max": 45}]
            }
        }"#;
        let pack = HotDataPack::from_repoe2_mods_json(repoe2, "1.0.2").expect("repoe2 parse must succeed");
        assert_eq!(pack.affix_rules.len(), 2);
        let life_rule = pack.affix_rules.iter().find(|r| r.family == "IncreasedLife").unwrap();
        assert_eq!(life_rule.tiers.len(), 2);
        assert_eq!(life_rule.tiers[0].tier, 1);
        assert_eq!(life_rule.tiers[0].min_ilvl, 82);
        assert_eq!(life_rule.tiers[1].tier, 2);

        let canon = pack.to_canonical_json();
        let reloaded = HotDataPack::from_verified_bytes(canon.as_bytes(), &pack.sha256)
            .expect("canonical roundtrip must verify SHA-256");
        assert_eq!(reloaded.affix_rules.len(), 2);
    }

    #[test]
    fn test_hot_data_anti_freeze_rejects_expired_signed_pack() {
        let digest = sha256_hex(SAMPLE_PACK.as_bytes());
        let sig_json = format!(
            "{{\"schema_version\":1,\"sequence_number\":10,\"expires_unix_ts\":1700000000,\"payload_sha256\":\"{}\",\"signature_hex\":\"{}\"}}",
            digest,
            "00".repeat(64)
        );
        let pk = [0u8; 32];
        let err = HotDataPack::verify_detached_sig_json_with_expiry(
            SAMPLE_PACK.as_bytes(),
            &sig_json,
            &pk,
            1,
            1800000000,
        )
        .expect_err("expired pack must trigger anti-freeze rejection");
        match err {
            HotDataError::SignatureRejected(msg) => assert!(msg.contains("Anti-freeze rejected"), "got: {}", msg),
            other => panic!("expected SignatureRejected, got {:?}", other),
        }
    }
}
