#![allow(dead_code)]
//! Pure-Rust Zero-Crate RFC 8032 Ed25519 Signature Verifier + FIPS 180-4 SHA-512
//! + Anti-Rollback Signed Envelope for Hot-Updatable RePoE2 Data Packs & Self-Updater.

const K512: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
    0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
    0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
    0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
    0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
    0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
    0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
    0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

pub fn sha512(data: &[u8]) -> [u8; 64] {
    let mut h: [u64; 8] = [
        0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
        0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
    ];
    let bit_len = (data.len() as u128) * 8;
    let mut padded = Vec::with_capacity(((data.len() + 17 + 127) / 128) * 128);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 128) != 112 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u64; 80];
    for chunk in padded.chunks_exact(128) {
        for i in 0..16 {
            w[i] = u64::from_be_bytes([
                chunk[i * 8], chunk[i * 8 + 1], chunk[i * 8 + 2], chunk[i * 8 + 3],
                chunk[i * 8 + 4], chunk[i * 8 + 5], chunk[i * 8 + 6], chunk[i * 8 + 7],
            ]);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K512[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 64];
    for (i, val) in h.iter().enumerate() {
        out[i * 8..(i + 1) * 8].copy_from_slice(&val.to_be_bytes());
    }
    out
}

type Fe = [i64; 16];

const FE_ZERO: Fe = [0; 16];
const FE_ONE: Fe = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const FE_D: Fe = [
    0x78a3, 0x1359, 0x4dca, 0x75eb, 0xd8ab, 0x4141, 0x0a4d, 0x0070,
    0xe898, 0x7779, 0x4079, 0x8cc7, 0xfe73, 0x2b6f, 0x6cee, 0x5203,
];
const FE_D2: Fe = [
    0xf159, 0x26b2, 0x9b94, 0xebd6, 0xb156, 0x8283, 0x149a, 0x00e0,
    0xd130, 0xeef3, 0x80f2, 0x198e, 0xfce7, 0x56df, 0xd9dc, 0x2406,
];
const FE_I: Fe = [
    0xa0b0, 0x4a0e, 0x1b27, 0xc4ee, 0xe478, 0xad2f, 0x1806, 0x2f43,
    0xd7a7, 0x3dfb, 0x0099, 0x2b4d, 0xdf0b, 0x4fc1, 0x2480, 0x2b83,
];
const BASE_X: Fe = [
    0xd51a, 0x8f25, 0x2d60, 0xc956, 0xa7b2, 0x9525, 0xc760, 0x692c,
    0xdc5c, 0xfdd6, 0xe231, 0xc0a4, 0x53fe, 0xcd6e, 0x36d3, 0x2169,
];
const BASE_Y: Fe = [
    0x6658, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
    0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666, 0x6666,
];

fn fe_car(o: &mut Fe) {
    for i in 0..16 {
        o[i] += 1 << 16;
        let c = o[i] >> 16;
        if i < 15 {
            o[i + 1] += c - 1;
        } else {
            o[0] += (c - 1) * 38;
        }
        o[i] -= c << 16;
    }
}

fn fe_add(a: &Fe, b: &Fe) -> Fe {
    let mut o = [0i64; 16];
    for i in 0..16 {
        o[i] = a[i] + b[i];
    }
    o
}

fn fe_sub(a: &Fe, b: &Fe) -> Fe {
    let mut o = [0i64; 16];
    for i in 0..16 {
        o[i] = a[i] - b[i];
    }
    o
}

fn fe_mul(a: &Fe, b: &Fe) -> Fe {
    let mut t = [0i64; 31];
    for i in 0..16 {
        for j in 0..16 {
            t[i + j] += a[i] * b[j];
        }
    }
    for i in 0..15 {
        t[i] += 38 * t[i + 16];
    }
    let mut o = [0i64; 16];
    o.copy_from_slice(&t[0..16]);
    fe_car(&mut o);
    fe_car(&mut o);
    o
}

fn fe_sq(a: &Fe) -> Fe {
    fe_mul(a, a)
}

fn fe_pow2523(z: &Fe) -> Fe {
    let mut c = *z;
    for a in (0..=250).rev() {
        c = fe_sq(&c);
        if a != 1 {
            c = fe_mul(&c, z);
        }
    }
    c
}

fn fe_inv(z: &Fe) -> Fe {
    let mut c = *z;
    for a in (0..=253).rev() {
        c = fe_sq(&c);
        if a != 2 && a != 4 {
            c = fe_mul(&c, z);
        }
    }
    c
}

/// Checks strict RFC 8032 canonical field element encoding: y < 2^255 - 19.
fn is_canonical_fe(s: &[u8; 32]) -> bool {
    const P: [u8; 32] = [
        0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
    ];
    for i in (0..32).rev() {
        let b = if i == 31 { s[i] & 0x7f } else { s[i] };
        if b < P[i] {
            return true;
        }
        if b > P[i] {
            return false;
        }
    }
    false
}

fn fe_unpack(n: &[u8; 32]) -> Fe {
    let mut o = [0i64; 16];
    for i in 0..16 {
        o[i] = (n[2 * i] as i64) + ((n[2 * i + 1] as i64) << 8);
    }
    o[15] &= 0x7fff;
    o
}

fn fe_pack(n: &Fe) -> [u8; 32] {
    let mut t = *n;
    fe_car(&mut t);
    fe_car(&mut t);
    fe_car(&mut t);
    let mut m = [0i64; 16];
    for _ in 0..2 {
        m[0] = t[0] - 0xffed;
        for i in 1..15 {
            m[i] = t[i] - 0xffff - ((m[i - 1] >> 16) & 1);
            m[i - 1] &= 0xffff;
        }
        m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
        let b = (m[15] >> 16) & 1;
        m[14] &= 0xffff;
        let mask = b - 1;
        for i in 0..16 {
            t[i] ^= mask & (t[i] ^ m[i]);
        }
    }
    let mut o = [0u8; 32];
    for i in 0..16 {
        o[2 * i] = (t[i] & 0xff) as u8;
        o[2 * i + 1] = ((t[i] >> 8) & 0xff) as u8;
    }
    o
}

fn fe_is_nonzero(a: &Fe) -> bool {
    fe_pack(a).iter().any(|&b| b != 0)
}

fn fe_par(a: &Fe) -> u8 {
    fe_pack(a)[0] & 1
}

#[derive(Clone, Copy)]
struct Point {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}

fn point_identity() -> Point {
    Point { x: FE_ZERO, y: FE_ONE, z: FE_ONE, t: FE_ZERO }
}

fn point_base() -> Point {
    Point { x: BASE_X, y: BASE_Y, z: FE_ONE, t: fe_mul(&BASE_X, &BASE_Y) }
}

fn point_add(p: &Point, q: &Point) -> Point {
    let a = fe_mul(&fe_sub(&p.y, &p.x), &fe_sub(&q.y, &q.x));
    let b = fe_mul(&fe_add(&p.y, &p.x), &fe_add(&q.y, &q.x));
    let c = fe_mul(&fe_mul(&p.t, &q.t), &FE_D2);
    let d = fe_add(&fe_mul(&p.z, &q.z), &fe_mul(&p.z, &q.z));
    let e = fe_sub(&b, &a);
    let f = fe_sub(&d, &c);
    let g = fe_add(&d, &c);
    let h = fe_add(&b, &a);
    Point {
        x: fe_mul(&e, &f),
        y: fe_mul(&g, &h),
        z: fe_mul(&f, &g),
        t: fe_mul(&e, &h),
    }
}

fn point_scalarmult(q: &Point, s: &[u8; 32]) -> Point {
    let mut r = point_identity();
    let mut base = *q;
    for byte in s.iter() {
        for bit in 0..8 {
            if ((byte >> bit) & 1) == 1 {
                r = point_add(&r, &base);
            }
            base = point_add(&base, &base);
        }
    }
    r
}

fn point_pack(p: &Point) -> [u8; 32] {
    let zi = fe_inv(&p.z);
    let tx = fe_mul(&p.x, &zi);
    let ty = fe_mul(&p.y, &zi);
    let mut r = fe_pack(&ty);
    r[31] ^= fe_par(&tx) << 7;
    r
}

fn point_unpack_neg(s: &[u8; 32]) -> Option<Point> {
    if !is_canonical_fe(s) {
        return None;
    }
    let y = fe_unpack(s);
    let mut num = fe_sq(&y);
    let den = fe_add(&fe_mul(&num, &FE_D), &FE_ONE);
    num = fe_sub(&num, &FE_ONE);
    let den2 = fe_sq(&den);
    let den4 = fe_sq(&den2);
    let den6 = fe_mul(&den4, &den2);
    let mut t = fe_mul(&den6, &num);
    t = fe_mul(&t, &den);
    let mut x = fe_pow2523(&t);
    x = fe_mul(&x, &num);
    x = fe_mul(&x, &den);
    x = fe_mul(&x, &den);
    x = fe_mul(&x, &den);

    let chk = fe_sub(&fe_mul(&fe_sq(&x), &den), &num);
    if fe_is_nonzero(&chk) {
        x = fe_mul(&x, &FE_I);
        let chk2 = fe_sub(&fe_mul(&fe_sq(&x), &den), &num);
        if fe_is_nonzero(&chk2) {
            return None;
        }
    }
    if fe_par(&x) == (s[31] >> 7) {
        x = fe_sub(&FE_ZERO, &x);
    }
    let t_coord = fe_mul(&x, &y);
    Some(Point { x, y, z: FE_ONE, t: t_coord })
}

const L: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58,
    0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

fn reduce_mod_l(r: &[u8; 64]) -> [u8; 32] {
    let mut x = [0i64; 64];
    for i in 0..64 {
        x[i] = r[i] as i64;
    }
    for i in (32..64).rev() {
        let mut carry: i64 = 0;
        for j in (i - 32)..(i - 12) {
            x[j] += carry - 16 * x[i] * (L[j - (i - 32)] as i64);
            carry = (x[j] + 128) >> 8;
            x[j] -= carry << 8;
        }
        x[i - 12] += carry;
        x[i] = 0;
    }
    let mut carry: i64 = 0;
    for j in 0..32 {
        x[j] += carry - (x[31] >> 4) * (L[j] as i64);
        carry = x[j] >> 8;
        x[j] &= 255;
    }
    for j in 0..32 {
        x[j] -= carry * (L[j] as i64);
    }
    let mut out = [0u8; 32];
    for i in 0..31 {
        x[i + 1] += x[i] >> 8;
        out[i] = (x[i] & 255) as u8;
    }
    out[31] = (x[31] & 255) as u8;
    out
}

fn scalar_lt_l(s: &[u8; 32]) -> bool {
    for i in (0..32).rev() {
        if s[i] < L[i] {
            return true;
        }
        if s[i] > L[i] {
            return false;
        }
    }
    false
}

#[inline]
fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

fn is_small_order(p: &Point) -> bool {
    let p2 = point_add(p, p);
    let p4 = point_add(&p2, &p2);
    let p8 = point_add(&p4, &p4);
    let mut id = [0u8; 32];
    id[0] = 1;
    ct_eq_32(&point_pack(&p8), &id)
}

pub fn verify_ed25519(pubkey: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
    let mut r_bytes = [0u8; 32];
    let mut s_bytes = [0u8; 32];
    r_bytes.copy_from_slice(&sig[0..32]);
    s_bytes.copy_from_slice(&sig[32..64]);
    if !scalar_lt_l(&s_bytes) {
        return false;
    }
    // Reject non-canonical, all-zero, or small-order torsion public keys and R points (strict Ed25519)
    let neg_a = match point_unpack_neg(pubkey) {
        Some(p) if !is_small_order(&p) => p,
        _ => return false,
    };
    match point_unpack_neg(&r_bytes) {
        Some(r_pt) if !is_small_order(&r_pt) => {}
        _ => return false,
    }

    let mut h_input = Vec::with_capacity(64 + msg.len());
    h_input.extend_from_slice(&r_bytes);
    h_input.extend_from_slice(pubkey);
    h_input.extend_from_slice(msg);
    let h_digest = sha512(&h_input);
    let h_scalar = reduce_mod_l(&h_digest);

    let sb = point_scalarmult(&point_base(), &s_bytes);
    let h_neg_a = point_scalarmult(&neg_a, &h_scalar);
    let r_check = point_pack(&point_add(&sb, &h_neg_a));
    ct_eq_32(&r_check, &r_bytes)
}

pub fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    let clean = hex.trim();
    if clean.len() % 2 != 0 {
        return None;
    }
    let bytes = clean.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char).to_digit(16)?;
        let lo = (bytes[i + 1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

#[derive(Debug, Clone)]
pub struct SignedEnvelope {
    pub schema_version: u32,
    pub sequence_number: u64,
    pub payload_sha256: String,
    pub signature_hex: String,
}

impl SignedEnvelope {
    pub fn canonical_message(&self) -> String {
        format!(
            "vaalsight-v1|schema={}|seq={}|sha256={}",
            self.schema_version,
            self.sequence_number,
            self.payload_sha256.trim().to_ascii_lowercase()
        )
    }

    pub fn verify_with_anti_rollback(
        &self,
        pubkey: &[u8; 32],
        payload_bytes: &[u8],
        min_sequence_number: u64,
    ) -> Result<(), String> {
        self.verify_with_anti_rollback_and_expiry(pubkey, payload_bytes, min_sequence_number, None, 0)
    }

    /// Verifies Ed25519 signature + SHA-256 + anti-rollback floor + optional signed anti-freeze expiry timestamp.
    pub fn verify_with_anti_rollback_and_expiry(
        &self,
        pubkey: &[u8; 32],
        payload_bytes: &[u8],
        min_sequence_number: u64,
        expires_unix_ts: Option<u64>,
        now_unix_ts: u64,
    ) -> Result<(), String> {
        if let Some(exp) = expires_unix_ts {
            if exp == 0 {
                return Err("Anti-freeze rejected: invalid zero expiry timestamp".into());
            }
            if now_unix_ts > exp {
                return Err(format!(
                    "Anti-freeze rejected: signed pack expired at {} (now={})",
                    exp, now_unix_ts
                ));
            }
        }
        if self.sequence_number < min_sequence_number {
            return Err(format!(
                "Anti-rollback rejected: envelope seq {} < local floor {}",
                self.sequence_number, min_sequence_number
            ));
        }
        let actual_sha = crate::updater::sha256_hex(payload_bytes);
        if !crate::updater::ct_eq_ascii(&actual_sha, self.payload_sha256.trim()) {
            return Err("Payload SHA-256 mismatch".into());
        }
        let sig_vec = decode_hex(&self.signature_hex).ok_or_else(|| "Invalid signature hex".to_string())?;
        if sig_vec.len() != 64 {
            return Err("Ed25519 signature must be 64 bytes".into());
        }
        let mut sig = [0u8; 64];
        sig.copy_from_slice(&sig_vec);
        let msg = match expires_unix_ts {
            Some(exp) => format!("{}|exp={}", self.canonical_message(), exp),
            None => self.canonical_message(),
        };
        if !verify_ed25519(pubkey, msg.as_bytes(), &sig) {
            return Err("Ed25519 cryptographic signature verification failed".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rfc8032_ed25519_vector_1_empty_message() {
        let pk_hex = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
        let sig_hex = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
                       5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";
        let pk_v = decode_hex(pk_hex).unwrap();
        let sig_v = decode_hex(sig_hex).unwrap();
        let mut pk = [0u8; 32];
        let mut sig = [0u8; 64];
        pk.copy_from_slice(&pk_v);
        sig.copy_from_slice(&sig_v);
        assert!(verify_ed25519(&pk, b"", &sig));
        assert!(!verify_ed25519(&pk, b"tampered", &sig));
    }

    #[test]
    fn test_rfc8032_ed25519_vector_2_one_byte_0x72() {
        let pk_hex = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";
        let sig_hex = "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
                       085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00";
        let pk_v = decode_hex(pk_hex).unwrap();
        let sig_v = decode_hex(sig_hex).unwrap();
        let mut pk = [0u8; 32];
        let mut sig = [0u8; 64];
        pk.copy_from_slice(&pk_v);
        sig.copy_from_slice(&sig_v);
        assert!(verify_ed25519(&pk, &[0x72], &sig));
        let mut bad_sig = sig;
        bad_sig[63] = 0xFF;
        assert!(!verify_ed25519(&pk, &[0x72], &bad_sig));
    }

    #[test]
    fn test_non_canonical_field_element_rejected() {
        let mut p_bytes = [0xffu8; 32];
        p_bytes[0] = 0xed;
        p_bytes[31] = 0x7f;
        assert!(point_unpack_neg(&p_bytes).is_none());
        let mut above_p = [0xffu8; 32];
        above_p[31] = 0x7f;
        assert!(point_unpack_neg(&above_p).is_none());
    }

    #[test]
    fn test_anti_rollback_and_zero_expiry_rejection() {
        let env = SignedEnvelope {
            schema_version: 1,
            sequence_number: 4,
            payload_sha256: crate::updater::sha256_hex(b"{}"),
            signature_hex: "00".repeat(64),
        };
        let pk = [0u8; 32];
        let err = env.verify_with_anti_rollback(&pk, b"{}", 5).unwrap_err();
        assert!(err.contains("Anti-rollback"));

        let err_exp = env
            .verify_with_anti_rollback_and_expiry(&pk, b"{}", 1, Some(0), 1798650000)
            .unwrap_err();
        assert!(err_exp.contains("Anti-freeze"));
    }
}
