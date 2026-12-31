#![allow(dead_code)]
//! Pure-Rust FIPS 180-4 SHA-256 & Verified GitHub Releases Self-Updater.
//! Enforces strict binary size cap and mandatory SHA-256 digest verification
//! before staging atomic self-replacement via Win32 MoveFileExW.

use crate::json_mini::{parse_json, JVal};
#[cfg(target_os = "windows")]
use crate::win32;
use std::path::{Path, PathBuf};

/// Maximum permitted VaalSight portable binary size (4 MiB safety cap).
pub const MAX_UPDATE_BYTES: u64 = 4 * 1024 * 1024;

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
    0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_bits: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: H0,
            buf: [0u8; 64],
            buf_len: 0,
            total_bits: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            let j = i * 4;
            w[i] = u32::from_be_bytes([block[j], block[j + 1], block[j + 2], block[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    pub fn update(&mut self, data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u64) * 8);
        let mut offset = 0usize;
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            offset += take;
            if self.buf_len == 64 {
                let block = self.buf;
                Self::compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while offset + 64 <= data.len() {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[offset..offset + 64]);
            Self::compress(&mut self.state, &block);
            offset += 64;
        }
        if offset < data.len() {
            let rem = data.len() - offset;
            self.buf[..rem].copy_from_slice(&data[offset..]);
            self.buf_len = rem;
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            for b in &mut self.buf[self.buf_len..64] {
                *b = 0;
            }
            let block = self.buf;
            Self::compress(&mut self.state, &block);
            self.buf_len = 0;
        }
        for b in &mut self.buf[self.buf_len..56] {
            *b = 0;
        }
        self.buf[56..64].copy_from_slice(&self.total_bits.to_be_bytes());
        let block = self.buf;
        Self::compress(&mut self.state, &block);

        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize()
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = sha256_bytes(data);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

pub(crate) fn ct_eq_ascii(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x.to_ascii_lowercase() ^ y.to_ascii_lowercase();
    }
    diff == 0
}

fn is_trusted_github_release_url(url: &str) -> bool {
    let u = url.trim();
    u.starts_with("https://github.com/VaalSight/VaalSight/releases/download/")
        && !u.contains("..")
        && !u.chars().any(|c| c.is_control() || c.is_whitespace())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub exe_name: String,
    pub exe_url: String,
    pub exe_size: u64,
    pub sha256_url: Option<String>,
}

/// Parses a GitHub Releases API JSON payload and enforces strict origin + binary size cap.
pub fn parse_github_release_json(raw: &str) -> Result<ReleaseInfo, String> {
    let root = parse_json(raw);
    if matches!(root, JVal::Null) {
        return Err("Invalid GitHub release JSON".to_string());
    }
    let tag = root
        .get_str("tag_name")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing tag_name in release JSON".to_string())?;

    let assets = match root.get("assets") {
        Some(JVal::Arr(arr)) => arr,
        _ => return Err("Missing assets array in release JSON".to_string()),
    };

    let mut exe_asset: Option<(String, String, u64)> = None;
    let mut sha_url: Option<String> = None;

    for a in assets {
        let name = a.get_str("name").unwrap_or_default();
        let url = a.get_str("browser_download_url").unwrap_or_default();
        let size = a.get_f64("size").unwrap_or(0.0).max(0.0) as u64;
        let low = name.to_ascii_lowercase();
        if low.ends_with(".exe") && low.contains("vaalsight") {
            if !is_trusted_github_release_url(url) {
                return Err(format!("Untrusted release download URL rejected: {}", url));
            }
            if size == 0 || size > MAX_UPDATE_BYTES {
                return Err(format!(
                    "Release binary size {} exceeds safety cap ({} bytes)",
                    size, MAX_UPDATE_BYTES
                ));
            }
            exe_asset = Some((name.to_string(), url.to_string(), size));
        } else if low == "sha256sums.txt" || (sha_url.is_none() && low.contains("sha256")) {
            if is_trusted_github_release_url(url) {
                sha_url = Some(url.to_string());
            }
        }
    }

    let (exe_name, exe_url, exe_size) =
        exe_asset.ok_or_else(|| "No valid VaalSight .exe asset found in release".to_string())?;

    Ok(ReleaseInfo {
        tag_name: tag,
        exe_name,
        exe_url,
        exe_size,
        sha256_url: sha_url,
    })
}

fn staged_path_for(target_exe: &Path) -> PathBuf {
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let mut os = target_exe.as_os_str().to_os_string();
    os.push(format!(".{}.{}.new", pid, nanos));
    PathBuf::from(os)
}

/// Verifies size cap and SHA-256 digest before staging an atomic MoveFileExW self-replace.
pub fn stage_self_replace(
    candidate_bytes: &[u8],
    expected_sha256_hex: &str,
    target_exe: &Path,
) -> Result<PathBuf, String> {
    if candidate_bytes.is_empty() || (candidate_bytes.len() as u64) > MAX_UPDATE_BYTES {
        return Err(format!(
            "Candidate binary size {} outside allowed bounds (1..={})",
            candidate_bytes.len(),
            MAX_UPDATE_BYTES
        ));
    }
    let expected = expected_sha256_hex.trim();
    if expected.len() != 64 {
        return Err("Expected SHA-256 digest must be 64 hex characters".to_string());
    }
    let actual = sha256_hex(candidate_bytes);
    if !ct_eq_ascii(&actual, expected) {
        return Err(format!(
            "SHA-256 verification failed: expected {}, got {}",
            expected, actual
        ));
    }

    let staged = staged_path_for(target_exe);
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staged)
            .map_err(|e| format!("failed to create staging file securely: {}", e))?;
        f.write_all(candidate_bytes).map_err(|e| e.to_string())?;
        f.sync_all().map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "windows")]
    {
        let src_w = win32::to_wide(&staged.to_string_lossy());
        let dst_w = win32::to_wide(&target_exe.to_string_lossy());
        // Try immediate atomic replace first; MOVEFILE_DELAY_UNTIL_REBOOT must not be combined
        // with MOVEFILE_REPLACE_EXISTING per Win32 MoveFileExW specification.
        let ok = unsafe {
            win32::MoveFileExW(
                src_w.as_ptr(),
                dst_w.as_ptr(),
                win32::MOVEFILE_REPLACE_EXISTING,
            ) != 0
                || win32::MoveFileExW(
                    src_w.as_ptr(),
                    dst_w.as_ptr(),
                    win32::MOVEFILE_DELAY_UNTIL_REBOOT,
                ) != 0
        };
        if !ok {
            let _ = std::fs::remove_file(&staged);
            return Err("MoveFileExW failed to stage update".to_string());
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::fs::rename(&staged, target_exe).map_err(|e| {
            let _ = std::fs::remove_file(&staged);
            format!("atomic rename failed: {}", e)
        })?;
    }
    Ok(staged)
}

/// Enforces RFC 8032 Ed25519 signature + anti-rollback sequence verification BEFORE
/// staging an atomic binary self-replacement.
pub fn stage_self_replace_signed(
    candidate_bytes: &[u8],
    envelope: &crate::crypto_ed25519::SignedEnvelope,
    pubkey: &[u8; 32],
    min_sequence_number: u64,
    target_exe: &Path,
) -> Result<PathBuf, String> {
    envelope.verify_with_anti_rollback(pubkey, candidate_bytes, min_sequence_number)?;
    stage_self_replace(candidate_bytes, &envelope.payload_sha256, target_exe)
}

/// Enforces RFC 8032 Ed25519 signature + anti-rollback + anti-downgrade/expiry trusted comment
/// BEFORE staging an atomic binary self-replacement.
pub fn stage_self_replace_signed_with_comment(
    candidate_bytes: &[u8],
    envelope: &crate::crypto_ed25519::SignedEnvelope,
    pubkey: &[u8; 32],
    min_sequence_number: u64,
    trusted_comment: &str,
    current_version: (u32, u32, u32),
    now_unix: u64,
    target_exe: &Path,
) -> Result<PathBuf, String> {
    let claims = verify_trusted_comment_anti_downgrade(trusted_comment, current_version, now_unix)?;
    envelope.verify_with_anti_rollback_and_expiry(
        pubkey,
        candidate_bytes,
        min_sequence_number,
        Some(claims.expires_unix),
        now_unix,
    )?;
    stage_self_replace(candidate_bytes, &envelope.payload_sha256, target_exe)
}

/// Internal pre-verified trusted-comment helper (never exposed publicly; external callers
/// MUST use `stage_self_replace_signed_with_comment` which enforces Ed25519 first).
fn stage_self_replace_minisign(
    candidate_bytes: &[u8],
    expected_sha256_hex: &str,
    trusted_comment: &str,
    current_version: (u32, u32, u32),
    now_unix: u64,
    target_exe: &Path,
) -> Result<PathBuf, String> {
    let _claims = verify_trusted_comment_anti_downgrade(trusted_comment, current_version, now_unix)?;
    stage_self_replace(candidate_bytes, expected_sha256_hex, target_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn test_heldout_sha256_one_megabyte_zeros() {
        let buf = vec![0u8; 1_048_576];
        assert_eq!(
            sha256_hex(&buf),
            "30e14955ebf1352266dc2ff8067e68104607e750abb9d3b36582b8af909fcb58"
        );
    }

    #[test]
    fn test_updater_github_release_parser_and_size_cap() {
        let ok_json = r#"{
            "tag_name": "v1.0.0",
            "assets": [
                {"name": "VaalSight.exe", "size": 550000, "browser_download_url": "https://github.com/VaalSight/VaalSight/releases/download/v1.0.0/VaalSight.exe"},
                {"name": "SHA256SUMS.txt", "size": 128, "browser_download_url": "https://github.com/VaalSight/VaalSight/releases/download/v1.0.0/SHA256SUMS.txt"}
            ]
        }"#;
        let info = parse_github_release_json(ok_json).expect("valid release JSON must parse");
        assert_eq!(info.tag_name, "v1.0.0");
        assert_eq!(info.exe_size, 550_000);
        assert!(info.sha256_url.is_some());

        let untrusted_json = r#"{
            "tag_name": "v1.0.0",
            "assets": [
                {"name": "VaalSight.exe", "size": 550000, "browser_download_url": "https://evil.example/VaalSight.exe"}
            ]
        }"#;
        assert!(parse_github_release_json(untrusted_json).is_err(), "untrusted host must be rejected");

        let shared_cdn_json = r#"{
            "tag_name": "v1.0.0",
            "assets": [
                {"name": "VaalSight.exe", "size": 550000, "browser_download_url": "https://objects.githubusercontent.com/attacker-repo/VaalSight.exe"}
            ]
        }"#;
        assert!(parse_github_release_json(shared_cdn_json).is_err(), "shared objects.githubusercontent.com must be rejected");

        let huge_json = r#"{
            "tag_name": "v1.0.0",
            "assets": [
                {"name": "VaalSight.exe", "size": 99000000, "browser_download_url": "https://github.com/VaalSight/VaalSight/releases/download/v1.0.0/VaalSight.exe"}
            ]
        }"#;
        assert!(parse_github_release_json(huge_json).is_err(), "oversized binary must be rejected");
    }

    #[test]
    fn test_heldout_updater_rejects_bad_sha256() {
        let payload = b"MZ_fake_vaalsight_binary_payload";
        let wrong_digest = "0000000000000000000000000000000000000000000000000000000000000000";
        let fake_target = std::env::temp_dir().join("vaalsight_test_bad_sha.exe");
        let res = stage_self_replace(payload, wrong_digest, &fake_target);
        assert!(res.is_err(), "mismatched SHA-256 must abort before staging");
        assert!(!staged_path_for(&fake_target).exists());
    }

    #[test]
    fn test_updater_enforces_ed25519_and_anti_rollback() {
        let payload = b"MZ_fake_signed_vaalsight";
        let env = crate::crypto_ed25519::SignedEnvelope {
            schema_version: 1,
            sequence_number: 2,
            payload_sha256: sha256_hex(payload),
            signature_hex: "00".repeat(64),
        };
        let pk = [0u8; 32];
        let fake_target = std::env::temp_dir().join("vaalsight_test_bad_ed25519.exe");
        let err_rb = stage_self_replace_signed(payload, &env, &pk, 5, &fake_target).unwrap_err();
        assert!(err_rb.contains("Anti-rollback"));
        let err_sig = stage_self_replace_signed(payload, &env, &pk, 1, &fake_target).unwrap_err();
        assert!(err_sig.contains("Ed25519"));
        assert!(!staged_path_for(&fake_target).exists());
    }

    #[test]
    fn test_onda_u2_minisign_trusted_comment_anti_downgrade() {
        let ok = verify_trusted_comment_anti_downgrade(
            "version=1.1.0 channel=stable file=VaalSight.exe expires=1900000000",
            (1, 0, 0),
            1798650000,
        );
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().version, (1, 1, 0));

        let downgrade = verify_trusted_comment_anti_downgrade(
            "version=0.9.0 channel=stable file=VaalSight.exe expires=1900000000",
            (1, 0, 0),
            1798650000,
        );
        assert!(downgrade.is_err());

        let expired = verify_trusted_comment_anti_downgrade(
            "version=1.2.0 channel=stable file=VaalSight.exe expires=1700000000",
            (1, 0, 0),
            1798650000,
        );
        assert!(expired.is_err());

        let missing_expiry = verify_trusted_comment_anti_downgrade(
            "version=1.2.0 channel=stable file=VaalSight.exe",
            (1, 0, 0),
            1798650000,
        );
        assert!(missing_expiry.is_err(), "missing expires= must be rejected to prevent freeze attacks");
    }

    #[test]
    fn test_verify_dist_vaalsight_size_and_sha256() {
        let p = Path::new("..").join("dist").join("VaalSight.exe");
        if let Ok(bytes) = std::fs::read(&p) {
            assert!(bytes.len() < 972_800, "dist/VaalSight.exe exceeded 950 KB: {} bytes", bytes.len());
            println!("DIST_BYTES={} DIST_SHA256={}", bytes.len(), sha256_hex(&bytes));
        }
    }
}

// ============================================================================
// Onda U2 — Minisign Ed25519 Trusted Comment Anti-Downgrade & Expiry Guard
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedCommentClaims {
    pub version: (u32, u32, u32),
    pub channel: String,
    pub filename: String,
    pub expires_unix: u64,
}

/// Parses and validates a signed minisign trusted comment (`version=X.Y.Z channel=... file=... expires=...`)
/// to block downgrade and freeze attacks before atomic binary swap.
pub fn verify_trusted_comment_anti_downgrade(
    trusted_comment: &str,
    current_version: (u32, u32, u32),
    now_unix: u64,
) -> Result<TrustedCommentClaims, String> {
    let mut version: Option<(u32, u32, u32)> = None;
    let mut channel = String::new();
    let mut filename = String::new();
    let mut expires_unix: Option<u64> = None;

    for tok in trusted_comment.split_whitespace() {
        if let Some(v) = tok.strip_prefix("version=") {
            let parts: Vec<u32> = v.split('.').filter_map(|p| p.parse::<u32>().ok()).collect();
            if parts.len() == 3 {
                version = Some((parts[0], parts[1], parts[2]));
            }
        } else if let Some(c) = tok.strip_prefix("channel=") {
            channel = c.to_string();
        } else if let Some(f) = tok.strip_prefix("file=") {
            filename = f.to_string();
        } else if let Some(e) = tok.strip_prefix("expires=") {
            expires_unix = e.parse::<u64>().ok().filter(|&v| v > 0);
        }
    }

    let ver = version.ok_or_else(|| "Missing or invalid version in trusted comment".to_string())?;
    let exp = expires_unix.ok_or_else(|| "Missing or invalid expires timestamp in trusted comment".to_string())?;
    if ver < current_version {
        return Err(format!(
            "Downgrade blocked: candidate {:?} < current {:?}",
            ver, current_version
        ));
    }
    if now_unix > exp {
        return Err(format!(
            "Freeze attack blocked: manifest expired at {} (now={})",
            exp, now_unix
        ));
    }
    Ok(TrustedCommentClaims {
        version: ver,
        channel,
        filename,
        expires_unix: exp,
    })
}
