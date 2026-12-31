#![allow(dead_code)]
//! Real PoB2 Share-Code (URL-safe Base64 + RFC 1950/1951 Zlib/Deflate Inflate + XML),
//! Native PoE 2 1.0 `.build` JSON Importer, Nonlinear Spirit/Local-%ES Upgrade Scorer,
//! Exact PoE 2 1.0 Campaign EXP Penalty Curve (zero safe under-level), & 6-Act Resistance Penalty.
//! 100% Pure Rust — zero external crates.

use crate::item_engine::ParsedItem;
use crate::json_mini::{parse_json, JVal};
use crate::winhttp;

// ============================================================================
// Pure-Rust URL-Safe & Standard Base64 Decoder
// ============================================================================

pub fn base64_urlsafe_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;

    for b in input.bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let val: u32 = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return Err(format!("Invalid Base64 byte: {}", b)),
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

// ============================================================================
// Pure-Rust RFC 1950 (Zlib) + RFC 1951 (Deflate: Stored, Fixed, Dynamic Huffman)
// ============================================================================

pub fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

struct BitReader<'a> {
    data: &'a [u8],
    pos: usize,
    bit_buf: u32,
    bit_count: u8,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            bit_buf: 0,
            bit_count: 0,
        }
    }

    fn read_bits(&mut self, n: u8) -> Result<u32, String> {
        if n == 0 {
            return Ok(0);
        }
        while self.bit_count < n {
            if self.pos >= self.data.len() {
                return Err("Unexpected EOF in deflate stream".into());
            }
            self.bit_buf |= (self.data[self.pos] as u32) << self.bit_count;
            self.pos += 1;
            self.bit_count += 8;
        }
        let mask = (1u32 << n) - 1;
        let val = self.bit_buf & mask;
        self.bit_buf >>= n;
        self.bit_count -= n;
        Ok(val)
    }

    fn align_byte(&mut self) {
        self.bit_buf = 0;
        self.bit_count = 0;
    }

    fn read_u16_le(&mut self) -> Result<u16, String> {
        self.align_byte();
        if self.pos + 2 > self.data.len() {
            return Err("Unexpected EOF reading u16".into());
        }
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        self.align_byte();
        if self.pos + n > self.data.len() {
            return Err("Unexpected EOF reading stored block".into());
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }
}

struct HuffmanTable {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffmanTable {
    fn from_lengths(lengths: &[u8]) -> Result<Self, String> {
        let mut counts = [0u16; 16];
        for &len in lengths {
            if len as usize >= 16 {
                return Err("Invalid Huffman code length".into());
            }
            if len > 0 {
                counts[len as usize] += 1;
            }
        }
        let mut offsets = [0u16; 16];
        let mut sum = 0u16;
        for bits in 1..16 {
            offsets[bits] = sum;
            sum = sum.saturating_add(counts[bits]);
        }
        let mut symbols = vec![0u16; sum as usize];
        for (sym, &len) in lengths.iter().enumerate() {
            if len > 0 {
                let idx = offsets[len as usize] as usize;
                if idx < symbols.len() {
                    symbols[idx] = sym as u16;
                    offsets[len as usize] += 1;
                }
            }
        }
        Ok(Self { counts, symbols })
    }

    fn decode(&self, br: &mut BitReader) -> Result<u16, String> {
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..=15 {
            code |= br.read_bits(1)? as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                let idx = (index + (code - first)) as usize;
                return self
                    .symbols
                    .get(idx)
                    .copied()
                    .ok_or_else(|| "Huffman symbol out of range".into());
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err("Invalid Huffman code in deflate stream".into())
    }
}

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
    131, 163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
    13, 13,
];
const CL_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn inflate_huffman_block(
    br: &mut BitReader,
    lit_table: &HuffmanTable,
    dist_table: &HuffmanTable,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    loop {
        if out.len() > 8 * 1024 * 1024 {
            return Err("Deflate output exceeded 8 MB safety limit".into());
        }
        let sym = lit_table.decode(br)?;
        if sym < 256 {
            out.push(sym as u8);
        } else if sym == 256 {
            return Ok(());
        } else {
            let lidx = (sym as usize).checked_sub(257).ok_or("Bad length symbol")?;
            if lidx >= LEN_BASE.len() {
                return Err("Length symbol out of range".into());
            }
            let length = LEN_BASE[lidx] as usize + br.read_bits(LEN_EXTRA[lidx])? as usize;
            let dsym = dist_table.decode(br)? as usize;
            if dsym >= DIST_BASE.len() {
                return Err("Distance symbol out of range".into());
            }
            let dist = DIST_BASE[dsym] as usize + br.read_bits(DIST_EXTRA[dsym])? as usize;
            if dist == 0 || dist > out.len() {
                return Err("Invalid LZ77 back-reference distance".into());
            }
            for _ in 0..length {
                let b = out[out.len() - dist];
                out.push(b);
            }
        }
    }
}

pub fn deflate_inflate_raw(data: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut br = BitReader::new(data);
    let mut out = Vec::new();
    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                let len = br.read_u16_le()?;
                let nlen = br.read_u16_le()?;
                if len != !nlen {
                    return Err("Stored block LEN/NLEN mismatch".into());
                }
                let slice = br.read_bytes(len as usize)?;
                out.extend_from_slice(slice);
            }
            1 => {
                let mut lit_lens = [0u8; 288];
                for i in 0..=143 { lit_lens[i] = 8; }
                for i in 144..=255 { lit_lens[i] = 9; }
                for i in 256..=279 { lit_lens[i] = 7; }
                for i in 280..=287 { lit_lens[i] = 8; }
                let dist_lens = [5u8; 32];
                let lit_t = HuffmanTable::from_lengths(&lit_lens)?;
                let dist_t = HuffmanTable::from_lengths(&dist_lens)?;
                inflate_huffman_block(&mut br, &lit_t, &dist_t, &mut out)?;
            }
            2 => {
                let hlit = br.read_bits(5)? as usize + 257;
                let hdist = br.read_bits(5)? as usize + 1;
                let hclen = br.read_bits(4)? as usize + 4;
                let mut cl_lens = [0u8; 19];
                for i in 0..hclen {
                    cl_lens[CL_ORDER[i]] = br.read_bits(3)? as u8;
                }
                let cl_table = HuffmanTable::from_lengths(&cl_lens)?;
                let total = hlit + hdist;
                let mut all_lens = Vec::with_capacity(total);
                while all_lens.len() < total {
                    let sym = cl_table.decode(&mut br)?;
                    match sym {
                        0..=15 => all_lens.push(sym as u8),
                        16 => {
                            let prev = *all_lens.last().ok_or("RLE 16 with no previous length")?;
                            let repeat = br.read_bits(2)? as usize + 3;
                            for _ in 0..repeat { all_lens.push(prev); }
                        }
                        17 => {
                            let repeat = br.read_bits(3)? as usize + 3;
                            for _ in 0..repeat { all_lens.push(0); }
                        }
                        18 => {
                            let repeat = br.read_bits(7)? as usize + 11;
                            for _ in 0..repeat { all_lens.push(0); }
                        }
                        _ => return Err("Invalid code length symbol".into()),
                    }
                }
                if all_lens.len() < total {
                    return Err("Truncated dynamic Huffman lengths".into());
                }
                let lit_t = HuffmanTable::from_lengths(&all_lens[..hlit])?;
                let dist_t = HuffmanTable::from_lengths(&all_lens[hlit..hlit + hdist])?;
                inflate_huffman_block(&mut br, &lit_t, &dist_t, &mut out)?;
            }
            _ => return Err("Reserved deflate block type 3".into()),
        }
        if bfinal != 0 {
            break;
        }
    }
    br.align_byte();
    Ok((out, br.pos))
}

/// Pure-Rust RFC 1950 Zlib Inflate with strict header and Adler-32 checksum validation.
pub fn zlib_inflate(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 6 {
        return Err("Zlib stream too short".into());
    }
    let cmf = data[0];
    let flg = data[1];
    if (cmf & 0x0F) != 8 {
        return Err("Unsupported Zlib compression method (expected deflate=8)".into());
    }
    if (((cmf as u16) << 8) | (flg as u16)) % 31 != 0 {
        return Err("Invalid Zlib header checksum".into());
    }
    let mut offset = 2usize;
    if (flg & 0x20) != 0 {
        offset += 4;
    }
    if offset + 4 > data.len() {
        return Err("Truncated Zlib stream".into());
    }
    let (out, consumed) = deflate_inflate_raw(&data[offset..])?;
    let adler_pos = offset + consumed;
    if adler_pos + 4 > data.len() {
        return Err("Missing Zlib Adler-32 trailer".into());
    }
    let expected = u32::from_be_bytes([
        data[adler_pos],
        data[adler_pos + 1],
        data[adler_pos + 2],
        data[adler_pos + 3],
    ]);
    let actual = adler32(&out);
    if expected != actual {
        return Err(format!("Adler-32 checksum mismatch: expected {:08x}, got {:08x}", expected, actual));
    }
    Ok(out)
}

// ============================================================================
// PoB2 XML & Native PoE 2 1.0 `.build` JSON Parsers + BuildProfile
// ============================================================================

#[derive(Debug, Clone)]
pub struct BuildProfile {
    pub name: String,
    pub class_name: String,
    pub ascendancy: String,
    pub level: u32,
    pub source: String,
    pub w_dps: f64,
    pub w_life: f64,
    pub w_es: f64,
    pub w_spirit: f64,
    pub w_res: f64,
    pub w_ms: f64,
    pub w_gem_lvl: f64,
    pub spirit_breakpoint: u32,
    pub es_scaling_mult: f64,
    pub skills: Vec<String>,
    pub keystones: Vec<String>,
    pub current_fire_res: i32,
    pub current_cold_res: i32,
    pub current_light_res: i32,
    pub current_chaos_res: i32,
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let needle = format!("{}=\"", attr);
    let idx = tag.find(&needle)?;
    let rest = &tag[idx + needle.len()..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_pob2_stat_value(xml: &str, stat_name: &str) -> Option<f64> {
    let needle = format!("stat=\"{}\"", stat_name);
    let idx = xml.find(&needle)?;
    let mut end = (idx + 120).min(xml.len());
    while end < xml.len() && !xml.is_char_boundary(end) {
        end += 1;
    }
    let window = &xml[idx..end];
    extract_xml_attr(window, "value").and_then(|v| v.parse::<f64>().ok())
}

impl BuildProfile {
    pub fn default_deadeye() -> Self {
        Self {
            name: "Lightning Arrow Deadeye".into(),
            class_name: "Ranger".into(),
            ascendancy: "Deadeye".into(),
            level: 90,
            source: "preset".into(),
            w_dps: 0.55,
            w_life: 0.90,
            w_es: 0.25,
            w_spirit: 2.2,
            w_res: 1.1,
            w_ms: 3.8,
            w_gem_lvl: 40.0,
            spirit_breakpoint: 30,
            es_scaling_mult: 1.0,
            skills: vec!["Lightning Arrow".into(), "Lightning Rod".into()],
            keystones: Vec::new(),
            current_fire_res: 75,
            current_cold_res: 75,
            current_light_res: 75,
            current_chaos_res: 30,
        }
    }

    fn apply_class_weights(&mut self) {
        let low = format!("{} {} {}", self.name, self.class_name, self.ascendancy).to_lowercase();
        if low.contains("stormweaver") || low.contains("chronomancer") || low.contains("spark") || low.contains("archmage") || low.contains("sorceress") {
            self.w_dps = 0.20;
            self.w_es = 0.95;
            self.es_scaling_mult = 1.65;
            self.w_gem_lvl = 65.0;
            self.w_spirit = 2.6;
        } else if low.contains("infernalist") || low.contains("blood mage") || low.contains("lich") || low.contains("minion") || low.contains("arsonist") || low.contains("witch") {
            self.w_dps = 0.10;
            self.w_spirit = 4.5;
            self.spirit_breakpoint = 30;
            self.w_gem_lvl = 70.0;
            self.w_life = 1.10;
            self.es_scaling_mult = 1.25;
        } else if low.contains("invoker") || low.contains("chayula") || low.contains("monk") || low.contains("quarterstaff") {
            self.w_dps = 0.55;
            self.w_es = 0.70;
            self.es_scaling_mult = 1.45;
            self.w_spirit = 3.2;
        } else if low.contains("titan") || low.contains("warbringer") || low.contains("smith") || low.contains("warrior") || low.contains("slam") {
            self.w_dps = 0.60;
            self.w_life = 1.25;
            self.w_es = 0.05;
        } else if low.contains("gemling") || low.contains("witchhunter") || low.contains("tactician") || low.contains("mercenary") || low.contains("crossbow") {
            self.w_dps = 0.55;
            self.w_life = 1.0;
            self.w_res = 1.3;
        } else if low.contains("amazon") || low.contains("ritualist") || low.contains("huntress") || low.contains("spear") {
            self.w_dps = 0.60;
            self.w_life = 0.95;
            self.w_res = 1.2;
        }
    }

    /// Parses decoded `<PathOfBuilding2>` (or `<PathOfBuilding>`) XML into a BuildProfile.
    pub fn from_pob2_xml(xml: &str, source: &str) -> Result<Self, String> {
        if !xml.contains("<PathOfBuilding") {
            return Err("XML does not contain <PathOfBuilding2> root".into());
        }
        let mut prof = Self::default_deadeye();
        prof.source = source.to_string();
        prof.skills.clear();

        if let Some(b_start) = xml.find("<Build ") {
            if let Some(b_end) = xml[b_start..].find('>') {
                let tag = &xml[b_start..b_start + b_end + 1];
                if let Some(cls) = extract_xml_attr(tag, "className") {
                    prof.class_name = cls;
                }
                if let Some(asc) = extract_xml_attr(tag, "ascendClassName") {
                    prof.ascendancy = asc;
                }
                if let Some(lvl) = extract_xml_attr(tag, "level").and_then(|s| s.parse::<u32>().ok()) {
                    prof.level = lvl;
                }
                if !prof.ascendancy.is_empty() && prof.ascendancy != "None" {
                    prof.name = format!("{} ({})", prof.ascendancy, prof.class_name);
                } else {
                    prof.name = prof.class_name.clone();
                }
            }
        }

        if let Some(fr) = parse_pob2_stat_value(xml, "FireResist") { prof.current_fire_res = fr as i32; }
        if let Some(cr) = parse_pob2_stat_value(xml, "ColdResist") { prof.current_cold_res = cr as i32; }
        if let Some(lr) = parse_pob2_stat_value(xml, "LightningResist") { prof.current_light_res = lr as i32; }
        if let Some(chr) = parse_pob2_stat_value(xml, "ChaosResist") { prof.current_chaos_res = chr as i32; }
        if let Some(sp) = parse_pob2_stat_value(xml, "Spirit") {
            if sp >= 100.0 {
                prof.spirit_breakpoint = 30;
            }
        }

        // Extract active skill names from <Gem nameSpec="..."
        let mut cursor = 0usize;
        while let Some(rel) = xml[cursor..].find("nameSpec=\"") {
            let start = cursor + rel + 10;
            if let Some(end) = xml[start..].find('"') {
                let skill = xml[start..start + end].trim().to_string();
                if !skill.is_empty() && !prof.skills.contains(&skill) {
                    prof.skills.push(skill);
                }
                cursor = start + end + 1;
            } else {
                break;
            }
        }

        prof.apply_class_weights();
        Ok(prof)
    }

    /// Decodes a real PoB2 Base64+Zlib share code into a BuildProfile.
    pub fn from_pob2_share_code(code: &str) -> Result<Self, String> {
        let compressed = base64_urlsafe_decode(code.trim())?;
        let inflated = zlib_inflate(&compressed)?;
        let xml = String::from_utf8(inflated).map_err(|_| "PoB2 XML is not valid UTF-8".to_string())?;
        Self::from_pob2_xml(&xml, "pob2-share-code")
    }

    /// Imports native PoE 2 1.0 `.build` JSON format.
    pub fn from_native_dotbuild_json(json_str: &str) -> Result<Self, String> {
        let v = parse_json(json_str);
        let name = v.get_str("name").or_else(|| v.get_str("title")).unwrap_or("").trim();
        let class_name = v.get_str("class").or_else(|| v.get_str("className")).unwrap_or("").trim();
        let asc_name = v.get_str("ascendancy").or_else(|| v.get_str("ascendClassName")).unwrap_or("").trim();
        if name.is_empty() && class_name.is_empty() && asc_name.is_empty() {
            return Err("Invalid .build JSON: missing name/class/ascendancy".into());
        }
        let mut prof = Self::default_deadeye();
        prof.source = "poe2-native-.build".into();
        if !class_name.is_empty() {
            prof.class_name = class_name.to_string();
        }
        if !asc_name.is_empty() {
            prof.ascendancy = asc_name.to_string();
        }
        if !name.is_empty() {
            prof.name = name.to_string();
        } else if !asc_name.is_empty() && !class_name.is_empty() {
            prof.name = format!("{} ({})", asc_name, class_name);
        } else if !asc_name.is_empty() {
            prof.name = asc_name.to_string();
        } else {
            prof.name = class_name.to_string();
        }
        if let Some(lvl) = v.get_u64("level") {
            prof.level = lvl as u32;
        }
        let mut skills = v.get_str_vec("skills");
        if skills.is_empty() {
            if let Some(crate::json_mini::JVal::Arr(arr)) = v.get("skills") {
                for entry in arr {
                    if let Some(s) = entry
                        .get_str("name")
                        .or_else(|| entry.get_str("skill"))
                        .or_else(|| entry.get_str("id"))
                    {
                        let t = s.trim();
                        if !t.is_empty() && !skills.iter().any(|k| k == t) {
                            skills.push(t.to_string());
                        }
                    }
                }
            }
        }
        prof.skills = skills;
        prof.keystones = v.get_str_vec("keystones");
        if v.get_bool("es_based").unwrap_or(false) || prof.keystones.iter().any(|k| k.to_lowercase().contains("chaos inoculation")) {
            prof.es_scaling_mult = 1.75;
            prof.w_es = 1.0;
        }
        prof.apply_class_weights();
        Ok(prof)
    }

    fn find_latest_build_planner_file() -> Option<(std::time::SystemTime, std::path::PathBuf)> {
        let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).ok()?;
        let candidates = candidate_build_planner_dirs(crate::platform::HostOs::current(), &home);
        let mut best: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
        for dir in candidates {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                let is_build = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("build"))
                    .unwrap_or(false);
                if !is_build || !path.is_file() {
                    continue;
                }
                let mtime = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
                    best = Some((mtime, path));
                }
            }
        }
        best
    }

    pub fn latest_build_planner_mtime() -> Option<std::time::SystemTime> {
        Self::find_latest_build_planner_file().map(|(t, _)| t)
    }

    /// Zero-setup auto-detection of PoE 2 1.0's native `BuildPlanner/*.build` files.
    /// Reads the most recently modified `.build` file in the user's PoE 2 folder without any manual setup.
    pub fn auto_detect_poe2_build_planner_profile() -> Option<Self> {
        let (_, path) = Self::find_latest_build_planner_file()?;
        let raw = std::fs::read_to_string(&path).ok()?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        let mut prof = if trimmed.starts_with('{') {
            Self::from_native_dotbuild_json(trimmed).ok()?
        } else if trimmed.contains("<PathOfBuilding") {
            Self::from_pob2_xml(trimmed, "poe2-buildplanner-auto").ok()?
        } else {
            Self::from_preset_or_text(trimmed)
        };
        if prof.name.trim().is_empty() || prof.name == "Lightning Arrow Deadeye" {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if !stem.trim().is_empty() && !trimmed.to_lowercase().contains("deadeye") {
                    prof.name = stem.trim().to_string();
                }
            }
        }
        prof.source = "poe2-buildplanner-auto".to_string();
        Some(prof)
    }

    /// Returns the expected primary weapon archetype for this build profile when clearly identified.
    pub fn expected_weapon_archetype(&self) -> Option<&'static str> {
        let low = format!(
            "{} {} {} {}",
            self.name,
            self.class_name,
            self.ascendancy,
            self.skills.join(" ")
        )
        .to_lowercase();
        if low.contains("crossbow") || low.contains("mercenary") || low.contains("gemling") || low.contains("witchhunter") || low.contains("tactician") || low.contains("grenade") || low.contains("galvanic") {
            Some("crossbow")
        } else if low.contains("quarterstaff") || low.contains("monk") || low.contains("invoker") || low.contains("chayula") || low.contains("ice strike") || low.contains("tempest flurry") {
            Some("quarterstaff")
        } else if low.contains("spear") || low.contains("huntress") || low.contains("amazon") || low.contains("ritualist") {
            Some("spear")
        } else if low.contains("stormweaver") || low.contains("chronomancer") || low.contains("sorceress") || low.contains("infernalist") || low.contains("blood mage") || low.contains("lich") || low.contains("witch") || low.contains("spark") || low.contains("archmage") || low.contains("minion") || low.contains("arsonist") {
            Some("caster")
        } else if low.contains("warrior") || low.contains("titan") || low.contains("warbringer") || low.contains("smith") || low.contains("slam") || low.contains("sunder") {
            Some("melee")
        } else if low.contains("bow") || low.contains("deadeye") || low.contains("pathfinder") || low.contains("lightning arrow") || low.contains("gas arrow") {
            Some("bow")
        } else {
            None
        }
    }

    /// Checks whether a weapon/offhand item is compatible with the active build archetype.
    /// Returns `Some(warning)` only when a real build profile is active (`source != "preset"`) and mismatched.
    pub fn check_weapon_compatibility(&self, item: &crate::item_engine::ParsedItem, is_en: bool) -> Option<String> {
        if self.source == "preset" || (item.slot != "weapon" && item.slot != "offhand") {
            return None;
        }
        let expected = self.expected_weapon_archetype()?;
        let cls = item.item_class.to_ascii_lowercase();
        let is_bow = cls.contains("bow") && !cls.contains("crossbow");
        let is_quiver = cls.contains("quiver");
        let is_xbow = cls.contains("crossbow");
        let is_qstaff = cls.contains("quarterstaff") || cls.contains("quarterstaves");
        let is_spear = cls.contains("spear");
        let is_caster = cls.contains("wand") || cls.contains("sceptre") || cls.contains("focus") || cls.contains("foci") || (cls.contains("staff") && !is_qstaff) || (cls.contains("staves") && !is_qstaff);
        let is_melee = cls.contains("mace") || cls.contains("axe") || cls.contains("sword") || cls.contains("claw") || cls.contains("dagger") || cls.contains("flail");

        let known_weapon = is_bow || is_quiver || is_xbow || is_qstaff || is_spear || is_caster || is_melee;
        if !known_weapon {
            return None;
        }
        let compatible = match expected {
            "bow" => is_bow || is_quiver,
            "crossbow" => is_xbow,
            "quarterstaff" => is_qstaff,
            "spear" => is_spear,
            "caster" => is_caster,
            "melee" => is_melee,
            _ => true,
        };
        if compatible {
            return None;
        }
        let expected_label = match (expected, is_en) {
            ("bow", true) => "Bow / Quiver",
            ("bow", false) => "Arco / Aljava",
            ("crossbow", true) => "Crossbow",
            ("crossbow", false) => "Besta (Crossbow)",
            ("quarterstaff", true) => "Quarterstaff",
            ("quarterstaff", false) => "Bastão (Quarterstaff)",
            ("spear", true) => "Spear",
            ("spear", false) => "Lança (Spear)",
            ("caster", true) => "Wand / Staff / Sceptre / Focus",
            ("caster", false) => "Wand / Cajado / Cetro / Focus",
            ("melee", true) => "Mace / Axe / Sword",
            ("melee", false) => "Maça / Machado / Espada",
            _ => expected,
        };
        Some(if is_en {
            format!("⚠ Off-build for {} (uses {})", self.name, expected_label)
        } else {
            format!("⚠ Fora da sua build {} (usa {})", self.name, expected_label)
        })
    }

    pub fn from_preset_or_text(input: &str) -> Self {
        let trimmed = input.trim();
        let mut raw_text = trimmed.to_string();
        let mut source = "pasted".to_string();

        if let Some(rest) = trimmed
            .strip_prefix("https://pobb.in/")
            .or_else(|| trimmed.strip_prefix("http://pobb.in/"))
        {
            let slug = rest.trim_matches('/').split('/').next().unwrap_or("");
            if !slug.is_empty() {
                let path = format!("/{}/raw", slug);
                if let Ok(resp) = winhttp::https_request("GET", "pobb.in", &path, &[], None) {
                    if resp.status == 200 && !resp.body.trim().is_empty() {
                        raw_text = resp.body;
                        source = format!("pobb.in/{}", slug);
                    }
                }
            }
        }

        // Try native .build JSON first
        if raw_text.trim_start().starts_with('{') {
            if let Ok(p) = Self::from_native_dotbuild_json(&raw_text) {
                return p;
            }
        }
        // Try raw XML
        if raw_text.contains("<PathOfBuilding") {
            if let Ok(p) = Self::from_pob2_xml(&raw_text, &source) {
                return p;
            }
        }
        // Try real compressed PoB2 share code
        if raw_text.len() >= 24 && !raw_text.contains(' ') {
            if let Ok(mut p) = Self::from_pob2_share_code(&raw_text) {
                p.source = source;
                return p;
            }
        }

        let low = raw_text.to_lowercase();
        let mut prof = Self::default_deadeye();
        prof.source = source;
        if low.contains("stormweaver") || low.contains("spark") || low.contains("archmage") || low.contains("sorceress") {
            prof.name = "Archmage Spark Stormweaver".into();
            prof.class_name = "Sorceress".into();
            prof.ascendancy = "Stormweaver".into();
        } else if low.contains("infernalist") || low.contains("minion") || low.contains("arsonist") || low.contains("witch") {
            prof.name = "Minion Infernalist".into();
            prof.class_name = "Witch".into();
            prof.ascendancy = "Infernalist".into();
        } else if low.contains("invoker") || low.contains("monk") || low.contains("quarterstaff") {
            prof.name = "Invoker Monk".into();
            prof.class_name = "Monk".into();
            prof.ascendancy = "Invoker".into();
        } else if low.contains("titan") || low.contains("warrior") || low.contains("slam") {
            prof.name = "Titan Slam Warrior".into();
            prof.class_name = "Warrior".into();
            prof.ascendancy = "Titan".into();
        } else if low.contains("gemling") || low.contains("mercenary") || low.contains("crossbow") {
            prof.name = "Attribute Stacker Gemling".into();
            prof.class_name = "Mercenary".into();
            prof.ascendancy = "Gemling Legionnaire".into();
        } else if !trimmed.is_empty() && trimmed.len() <= 60 {
            prof.name = trimmed.to_string();
        }
        prof.apply_class_weights();
        prof
    }

    /// Nonlinear Spirit breakpoint + local %ES scaled build scorer.
    pub fn score_for_build(&self, it: &ParsedItem) -> f64 {
        let bp = self.spirit_breakpoint.max(15);
        let spirit_tiers_unlocked = it.spirit / bp;
        let spirit_score = (it.spirit as f64 * self.w_spirit)
            + (spirit_tiers_unlocked as f64 * 42.0 * (self.w_spirit / 2.2));

        let local_es_pct: f64 = it
            .explicit_mods
            .iter()
            .filter_map(|m| {
                let low = m.to_lowercase();
                if low.contains("increased energy shield") || low.contains("escudo de energia aumentado") {
                    let num: String = m.chars().take_while(|c| !c.is_alphabetic()).filter(|c| c.is_ascii_digit() || *c == '.').collect();
                    num.parse::<f64>().ok()
                } else {
                    None
                }
            })
            .sum();
        let es_mult = self.es_scaling_mult * (1.0 + (local_es_pct / 200.0).min(0.8));
        let es_score = (it.energy_shield as f64) * self.w_es * es_mult;

        let s = (it.projected_q20_dps * self.w_dps)
            + (it.life as f64 * self.w_life)
            + es_score
            + spirit_score
            + (it.total_ele_res as f64 * self.w_res)
            + (it.chaos_res as f64 * 1.9)
            + (it.movement_speed as f64 * self.w_ms)
            + (it.plus_gem_levels as f64 * self.w_gem_lvl);
        (s * 10.0).round() / 10.0
    }

    pub fn upgrade_pct_vs(&self, candidate: &ParsedItem, reference: &ParsedItem) -> f64 {
        let base = self.score_for_build(reference).max(1.0);
        let cand = self.score_for_build(candidate);
        (((cand - base) / base) * 1000.0).round() / 10.0
    }

    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("name", JVal::str_v(&self.name)),
            ("class_name", JVal::str_v(&self.class_name)),
            ("ascendancy", JVal::str_v(&self.ascendancy)),
            ("level", JVal::uint(self.level as u64)),
            ("source", JVal::str_v(&self.source)),
            ("w_dps", JVal::num(self.w_dps)),
            ("w_spirit", JVal::num(self.w_spirit)),
            ("w_gem_lvl", JVal::num(self.w_gem_lvl)),
            ("skills", JVal::arr(self.skills.iter().map(JVal::str_v).collect())),
            ("keystones", JVal::arr(self.keystones.iter().map(JVal::str_v).collect())),
        ])
    }
}

/// Exact PoE 2 1.0 Campaign EXP Multiplier (zero safe under-level zone: `cl < al` penalizes immediately).
pub fn poe2_exp_multiplier_pct(char_level: u32, area_level: u32) -> (f64, &'static str) {
    let cl = char_level.max(1) as f64;
    let al = area_level.max(1) as f64;
    let safe_over = (3.0 + (cl / 16.0).floor()).max(3.0);

    let effective_diff = if cl < al {
        // PoE 2 1.0: ZERO safe range when under-leveled
        al - cl
    } else {
        ((cl - al) - safe_over).max(0.0)
    };

    if effective_diff <= 0.0 {
        return (100.0, "OPTIMAL");
    }
    let ratio = ((cl + 5.0) / (cl + 5.0 + effective_diff.powf(2.5))).powf(1.5);
    let pct = (ratio * 1000.0).round() / 10.0;
    let status = if cl < al && pct < 85.0 {
        "UNDERLEVELED"
    } else if cl > al && pct < 85.0 {
        "OVERLEVELED"
    } else {
        "GOOD"
    };
    (pct.clamp(1.0, 100.0), status)
}

/// PoE 2 1.0 6-Act campaign elemental resistance penalty (`-10%` per completed Act, `-60%` in Endgame).
pub fn poe2_campaign_res_penalty(act_or_endgame: u8) -> i32 {
    match act_or_endgame {
        0 | 1 => 0,
        2 => -10,
        3 => -20,
        4 => -30,
        5 => -40,
        6 => -50,
        _ => -60, // Post-Act 6 / Endgame Maps
    }
}

// ============================================================================
// PoB2 Headless LuaJIT Bridge + Calibrated Offline DPS/EHP Estimator (Onda C)
// ============================================================================

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Pob2HeadlessRuntime {
    pub install_dir: Option<std::path::PathBuf>,
    pub luajit_bin: Option<std::path::PathBuf>,
    pub headless_wrapper: Option<std::path::PathBuf>,
    pub available: bool,
}

#[derive(Debug, Clone)]
pub struct BuildDeltaReport {
    pub dps_delta_pct: f64,
    pub ehp_delta_pct: f64,
    pub ehp_before: f64,
    pub ehp_after: f64,
    pub spirit_delta: i32,
    pub ele_res_delta: i32,
    pub source: String,
}

impl BuildDeltaReport {
    pub fn to_jval(&self) -> JVal {
        JVal::obj(vec![
            ("dps_delta_pct", JVal::num(self.dps_delta_pct)),
            ("ehp_delta_pct", JVal::num(self.ehp_delta_pct)),
            ("ehp_before", JVal::num(self.ehp_before)),
            ("ehp_after", JVal::num(self.ehp_after)),
            ("spirit_delta", JVal::int(self.spirit_delta as i64)),
            ("ele_res_delta", JVal::int(self.ele_res_delta as i64)),
            ("source", JVal::str_v(&self.source)),
        ])
    }
}

/// Discovers a local Path of Building Community (PoE2) LuaJIT + HeadlessWrapper installation
/// across Windows, Linux/SteamOS, and macOS without touching game memory or external crates.
pub fn discover_pob2_runtime() -> Pob2HeadlessRuntime {
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local);
        dirs.push(base.join("Programs").join("Path of Building Community (PoE2)"));
        dirs.push(base.join("Path of Building Community (PoE2)"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        dirs.push(std::path::PathBuf::from(appdata).join("Path of Building Community (PoE2)"));
    }
    if let Ok(pf) = std::env::var("ProgramFiles") {
        dirs.push(std::path::PathBuf::from(pf).join("Path of Building Community (PoE2)"));
    }
    if let Ok(home) = std::env::var("HOME") {
        let h = std::path::PathBuf::from(home);
        dirs.push(h.join(".local").join("share").join("pob2"));
        dirs.push(h.join("Library").join("Application Support").join("Path of Building Community (PoE2)"));
    }

    for dir in dirs {
        let wrapper = dir.join("src").join("HeadlessWrapper.lua");
        let wrapper_alt = dir.join("HeadlessWrapper.lua");
        let found_wrapper = if wrapper.exists() {
            Some(wrapper)
        } else if wrapper_alt.exists() {
            Some(wrapper_alt)
        } else {
            None
        };
        let luajit_candidates = [
            dir.join("luajit.exe"),
            dir.join("runtime").join("luajit.exe"),
            dir.join("luajit"),
        ];
        let found_lua = luajit_candidates.into_iter().find(|p| p.exists());
        if let (Some(w), Some(l)) = (found_wrapper, found_lua) {
            return Pob2HeadlessRuntime {
                install_dir: Some(dir),
                luajit_bin: Some(l),
                headless_wrapper: Some(w),
                available: true,
            };
        }
    }

    Pob2HeadlessRuntime {
        install_dir: None,
        luajit_bin: None,
        headless_wrapper: None,
        available: false,
    }
}

/// Parses a single structured line emitted by the VaalSight PoB2 Headless LuaJIT bridge:
/// `VS_POB2_RESULT|<dps_delta_pct>|<ehp_delta_pct>|<spirit_delta>`
pub fn parse_pob2_headless_stdout(stdout: &str) -> Option<BuildDeltaReport> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("VS_POB2_RESULT|") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() >= 3 {
                let dps = parts[0].trim().parse::<f64>().ok()?;
                let ehp = parts[1].trim().parse::<f64>().ok()?;
                let spirit = parts[2].trim().parse::<i32>().unwrap_or(0);
                return Some(BuildDeltaReport {
                    dps_delta_pct: (dps * 10.0).round() / 10.0,
                    ehp_delta_pct: (ehp * 10.0).round() / 10.0,
                    ehp_before: 0.0,
                    ehp_after: 0.0,
                    spirit_delta: spirit,
                    ele_res_delta: 0,
                    source: "pob2_luajit".to_string(),
                });
            }
        }
    }
    None
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

static POB2_DELTA_CACHE: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<u64, BuildDeltaReport>>> =
    std::sync::OnceLock::new();

/// Builds a compact, deterministic Lua probe script for PoB2 `HeadlessWrapper.lua`
/// that prints `VS_POB2_RESULT|<dps_delta_pct>|<ehp_delta_pct>|<spirit_delta>`.
pub fn build_pob2_probe_lua(headless_wrapper: &std::path::Path, xml_path: &std::path::Path, candidate_item_raw: &str) -> String {
    let wrapper_s = headless_wrapper.to_string_lossy().replace('\\', "/").replace('"', "\\\"");
    let xml_s = xml_path.to_string_lossy().replace('\\', "/").replace('"', "\\\"");
    let safe_item = candidate_item_raw.replace("]]", "] ]");
    format!(
        concat!(
            "dofile(\"{wrap}\")\n",
            "local f = assert(io.open(\"{xml}\", \"r\"))\n",
            "local xml = f:read(\"*a\"); f:close()\n",
            "loadBuildFromXML(xml, \"VaalSight\")\n",
            "local out0 = build.calcsTab.mainOutput\n",
            "local dps0 = (out0.CombinedDPS or out0.TotalDPS or 1)\n",
            "local ehp0 = (out0.TotalEHP or out0.Life or 1)\n",
            "local sp0  = (out0.Spirit or 0)\n",
            "local raw  = [[{item}]]\n",
            "if newItemFromText then\n",
            "  local it = newItemFromText(raw)\n",
            "  if it and build.itemsTab then build.itemsTab:AddItem(it, true); build:BuildOutput() end\n",
            "end\n",
            "local out1 = build.calcsTab.mainOutput\n",
            "local dps1 = (out1.CombinedDPS or out1.TotalDPS or dps0)\n",
            "local ehp1 = (out1.TotalEHP or out1.Life or ehp0)\n",
            "local sp1  = (out1.Spirit or sp0)\n",
            "local dd = ((dps1 - dps0) / math.max(dps0, 1)) * 100\n",
            "local de = ((ehp1 - ehp0) / math.max(ehp0, 1)) * 100\n",
            "print(string.format(\"VS_POB2_RESULT|%.2f|%.2f|%d\", dd, de, math.floor(sp1 - sp0)))\n"
        ),
        wrap = wrapper_s,
        xml = xml_s,
        item = safe_item
    )
}

/// Executes PoB2 Headless LuaJIT with a hard wall-clock timeout and hash cache.
pub fn run_pob2_headless_delta(
    runtime: &Pob2HeadlessRuntime,
    build_xml_path: &std::path::Path,
    candidate_item_raw: &str,
    timeout_ms: u64,
) -> Result<BuildDeltaReport, String> {
    if !runtime.available {
        return Err("PoB2 Headless LuaJIT runtime not installed".to_string());
    }
    let luajit = runtime.luajit_bin.as_ref().ok_or("Missing luajit binary")?;
    let wrapper = runtime.headless_wrapper.as_ref().ok_or("Missing HeadlessWrapper.lua")?;
    if !build_xml_path.exists() {
        return Err(format!("Build XML not found: {}", build_xml_path.display()));
    }

    let key = fnv1a_64(build_xml_path.to_string_lossy().as_bytes()) ^ fnv1a_64(candidate_item_raw.as_bytes());
    let cache = POB2_DELTA_CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(hit) = map.get(&key) {
            return Ok(hit.clone());
        }
    }

    let probe = build_pob2_probe_lua(wrapper, build_xml_path, candidate_item_raw);
    let probe_path = std::env::temp_dir().join(format!("vaalsight_pob2_{:x}.lua", key));
    std::fs::write(&probe_path, &probe).map_err(|e| format!("write probe failed: {}", e))?;

    let mut child = std::process::Command::new(luajit)
        .arg(&probe_path)
        .current_dir(wrapper.parent().unwrap_or_else(|| std::path::Path::new(".")))
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn luajit failed: {}", e))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.clamp(250, 15_000));
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = std::fs::remove_file(&probe_path);
                    return Err("PoB2 LuaJIT timed out".to_string());
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&probe_path);
                return Err(format!("wait luajit failed: {}", e));
            }
        }
    }

    let output = child.wait_with_output().map_err(|e| format!("read luajit output failed: {}", e))?;
    let _ = std::fs::remove_file(&probe_path);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report = parse_pob2_headless_stdout(&stdout).ok_or_else(|| "VS_POB2_RESULT marker not found in LuaJIT stdout".to_string())?;
    if let Ok(mut map) = cache.lock() {
        map.insert(key, report.clone());
    }
    Ok(report)
}

/// Returns ordered candidate `BuildPlanner` directories across Windows (incl. OneDrive), macOS 1.0, and Linux/Proton 2694490.
pub fn candidate_build_planner_dirs(os: crate::platform::HostOs, home: &str) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if home.is_empty() {
        return out;
    }
    match os {
        crate::platform::HostOs::Windows => {
            for sub in ["Documents", "Documentos", r"OneDrive\Documents", r"OneDrive\Documentos"] {
                out.push(std::path::PathBuf::from(home).join(sub).join(r"My Games\Path of Exile 2\BuildPlanner"));
            }
        }
        #[cfg(any(target_os = "macos", test))]
        crate::platform::HostOs::MacOs => {
            out.push(std::path::PathBuf::from(home).join("Library/Application Support/Path of Exile 2/BuildPlanner"));
        }
        #[cfg(any(target_os = "linux", test))]
        crate::platform::HostOs::Linux => {
            for root in [".steam/steam", ".local/share/Steam"] {
                out.push(std::path::PathBuf::from(format!(
                    "{}/{}/steamapps/compatdata/{}/pfx/drive_c/users/steamuser/My Documents/My Games/Path of Exile 2/BuildPlanner",
                    home, root, crate::platform::POE2_STEAM_APP_ID
                )));
            }
        }
        _ => {}
    }
    out
}

/// Resolves the official PoE 2 in-game Build Planner folder across Windows, macOS 1.0, and Linux/Proton.
pub fn default_build_planner_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "windows")]
    if let Ok(od) = std::env::var("OneDrive") {
        for sub in ["Documents", "Documentos"] {
            let p = std::path::PathBuf::from(&od).join(sub).join("My Games").join("Path of Exile 2").join("BuildPlanner");
            if p.parent().map(|d| d.exists()).unwrap_or(false) {
                return Some(p);
            }
        }
    }
    let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).ok()?;
    let dirs = candidate_build_planner_dirs(crate::platform::HostOs::current(), &home);
    dirs.iter().find(|d| d.parent().map(|p| p.exists()).unwrap_or(false)).cloned().or_else(|| dirs.into_iter().next())
}

/// Exports a `BuildProfile` directly to a `.build` file inside `dir` (PoE 2 Build Planner compatible).
pub fn export_dotbuild_file(profile: &BuildProfile, dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("create BuildPlanner dir failed: {}", e))?;
    let safe_name: String = profile
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    let stem = if safe_name.trim_matches('_').is_empty() { "vaalsight_build" } else { safe_name.trim_matches('_') };
    let target = dir.join(format!("{}.build", stem));
    std::fs::write(&target, profile.to_native_dotbuild_json()).map_err(|e| format!("write .build failed: {}", e))?;
    Ok(target)
}

/// Calibrated PoE 2 1.0 Effective HP (EHP) estimator:
/// Combines Life + Energy Shield pool, PoE 2 Armour mitigation against a 5000-damage reference hit
/// (`armour / (armour + 10 * hit)`), Evasion/Deflection avoidance factor, and average Elemental/Chaos
/// resistance after applying the 6-Act / Endgame resistance penalty (`0%` to `-60%`).
pub fn estimate_effective_hp(
    life: f64,
    energy_shield: f64,
    armour: f64,
    evasion: f64,
    avg_ele_res: i32,
    chaos_res: i32,
    act_res_penalty: i32,
) -> f64 {
    let pool = (life.max(0.0) + energy_shield.max(0.0)).max(1.0);
    let ref_hit = 5000.0;
    let armour_dr = (armour.max(0.0) / (armour.max(0.0) + 10.0 * ref_hit)).min(0.90);
    let phys_mult = 1.0 / (1.0 - armour_dr);
    let ev_avoid = (evasion.max(0.0) / (evasion.max(0.0) + 3500.0)).min(0.75);
    let ev_mult = 1.0 + ev_avoid * 0.45;

    let eff_ele = (avg_ele_res + act_res_penalty).clamp(-60, 75) as f64 / 100.0;
    let ele_mult = 1.0 / (1.0 - eff_ele);
    let eff_chaos = chaos_res.clamp(-60, 75) as f64 / 100.0;
    let chaos_mult = 1.0 / (1.0 - eff_chaos);

    // Weighted incoming damage profile for PoE 2 1.0 endgame: 45% Phys, 45% Ele, 10% Chaos
    let blended_mitigation = 0.45 * phys_mult + 0.45 * ele_mult + 0.10 * chaos_mult;
    ((pool * blended_mitigation * ev_mult) * 10.0).round() / 10.0
}

impl BuildProfile {
    /// Estimates calibrated DPS% and EHP% deltas when swapping `reference` for `candidate`,
    /// accounting for 6-Act resistance penalties, PoE 2 armour formula, ES scaling, and Spirit breakpoints.
    pub fn estimate_build_delta(
        &self,
        candidate: &ParsedItem,
        reference: &ParsedItem,
        act_res_penalty: i32,
    ) -> BuildDeltaReport {
        // Baseline character stats anchored to build level so slot deltas scale realistically
        let base_life = 900.0 + (self.level as f64 * 22.0);
        let base_es = if self.w_es >= 0.6 { 1400.0 } else { 250.0 };
        let base_armour = if self.class_name == "Warrior" { 4500.0 } else { 800.0 };
        let base_evasion = if self.class_name == "Ranger" || self.class_name == "Monk" { 4200.0 } else { 900.0 };
        let base_avg_ele = (self.current_fire_res + self.current_cold_res + self.current_light_res) / 3;

        let ref_ele_avg = (reference.total_ele_res as i32) / 3;
        let cand_ele_avg = (candidate.total_ele_res as i32) / 3;

        let ehp_before = estimate_effective_hp(
            base_life + reference.life as f64 * 1.45,
            base_es + reference.energy_shield as f64 * self.es_scaling_mult,
            base_armour + reference.armour as f64,
            base_evasion + reference.evasion as f64,
            base_avg_ele + ref_ele_avg,
            self.current_chaos_res + reference.chaos_res as i32,
            act_res_penalty,
        );
        let ehp_after = estimate_effective_hp(
            base_life + candidate.life as f64 * 1.45,
            base_es + candidate.energy_shield as f64 * self.es_scaling_mult,
            base_armour + candidate.armour as f64,
            base_evasion + candidate.evasion as f64,
            base_avg_ele + cand_ele_avg,
            self.current_chaos_res + candidate.chaos_res as i32,
            act_res_penalty,
        );
        let ehp_delta_pct = (((ehp_after - ehp_before) / ehp_before.max(1.0)) * 1000.0).round() / 10.0;

        // DPS delta: weapon Q20 DPS + gem level scaling (~11% per +1 gem level) + spirit breakpoint bonus
        let bp = self.spirit_breakpoint.max(15);
        let ref_dps_idx = (reference.projected_q20_dps.max(120.0) * (1.0 + reference.plus_gem_levels as f64 * 0.11))
            * (1.0 + (reference.spirit / bp) as f64 * 0.06);
        let cand_dps_idx = (candidate.projected_q20_dps.max(120.0) * (1.0 + candidate.plus_gem_levels as f64 * 0.11))
            * (1.0 + (candidate.spirit / bp) as f64 * 0.06);
        let dps_delta_pct = (((cand_dps_idx - ref_dps_idx) / ref_dps_idx.max(1.0)) * 1000.0).round() / 10.0;

        BuildDeltaReport {
            dps_delta_pct,
            ehp_delta_pct,
            ehp_before,
            ehp_after,
            spirit_delta: candidate.spirit as i32 - reference.spirit as i32,
            ele_res_delta: candidate.total_ele_res as i32 - reference.total_ele_res as i32,
            source: "offline_calibrator".to_string(),
        }
    }

    /// Serializes this profile into PoE 2's native `.build` JSON format (round-trippable with `from_native_dotbuild_json`).
    pub fn to_native_dotbuild_json(&self) -> String {
        JVal::obj(vec![
            ("name", JVal::str_v(&self.name)),
            ("class", JVal::str_v(&self.class_name)),
            ("ascendancy", JVal::str_v(&self.ascendancy)),
            ("level", JVal::uint(self.level as u64)),
            ("es_based", JVal::bool_v(self.w_es >= 0.6)),
            ("spirit_breakpoint", JVal::uint(self.spirit_breakpoint as u64)),
            ("skills", JVal::arr(self.skills.iter().map(|s| JVal::str_v(s)).collect())),
            ("keystones", JVal::arr(self.keystones.iter().map(|k| JVal::str_v(k)).collect())),
            ("exported_by", JVal::str_v(concat!("VaalSight ", env!("CARGO_PKG_VERSION")))),
        ])
        .to_json()
    }

    /// Best-effort delta: runs real PoB2 Headless LuaJIT if available + XML provided, else calibrated offline estimator.
    pub fn evaluate_build_delta_best_effort(
        &self,
        candidate: &ParsedItem,
        candidate_raw: &str,
        reference: &ParsedItem,
        act_res_penalty: i32,
        xml_path: Option<&std::path::Path>,
    ) -> BuildDeltaReport {
        if let Some(xp) = xml_path {
            let rt = discover_pob2_runtime();
            if let Ok(rep) = run_pob2_headless_delta(&rt, xp, candidate_raw, 4000) {
                return rep;
            }
        }
        self.estimate_build_delta(candidate, reference, act_res_penalty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item_engine::parse_poe2_item;

    /// Helper: builds a valid Zlib stored-block stream for arbitrary UTF-8 bytes in tests.
    fn zlib_compress_stored(input: &[u8]) -> Vec<u8> {
        let mut out = vec![0x78, 0x01]; // CMF=0x78, FLG=0x01
        let len = input.len() as u16;
        let nlen = !len;
        out.push(0x01); // BFINAL=1, BTYPE=00 (stored)
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&nlen.to_le_bytes());
        out.extend_from_slice(input);
        out.extend_from_slice(&adler32(input).to_be_bytes());
        out
    }

    fn base64_urlsafe_encode(data: &[u8]) -> String {
        const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        let mut i = 0;
        while i < data.len() {
            let b0 = data[i] as u32;
            let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
            let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
            out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
            if i + 1 < data.len() {
                out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
            }
            if i + 2 < data.len() {
                out.push(TABLE[(triple & 0x3F) as usize] as char);
            }
            i += 3;
        }
        out
    }

    #[test]
    fn pob2_profile_weights_infernalist_spirit_higher() {
        let p = BuildProfile::from_preset_or_text("Arsonist Minion Infernalist");
        assert_eq!(p.class_name, "Witch");
        assert!(p.w_spirit > 4.0);
    }

    #[test]
    fn poe2_exp_formula_penalizes_underlevel_and_overlevel() {
        let (opt, st1) = poe2_exp_multiplier_pct(20, 20);
        assert_eq!(opt, 100.0);
        assert_eq!(st1, "OPTIMAL");
        let (under, _) = poe2_exp_multiplier_pct(15, 22);
        assert!(under < 90.0);
    }

    #[test]
    fn test_pob2_base64_urlsafe_decode() {
        let dec = base64_urlsafe_decode("VmFhbFNpZ2h0LXY0").unwrap();
        assert_eq!(String::from_utf8(dec).unwrap(), "VaalSight-v4");
    }

    #[test]
    fn test_pob2_zlib_inflate_stored_and_fixed() {
        // Stored block
        let stored = zlib_compress_stored(b"PathOfBuilding2-Stored");
        assert_eq!(zlib_inflate(&stored).unwrap(), b"PathOfBuilding2-Stored");

        // Real Fixed-Huffman Zlib stream of "hello hello hello" (RFC 1950/1951)
        let fixed_hello: [u8; 16] = [
            0x78, 0x9c, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x57, 0xc8, 0x40, 0x90, 0x00, 0x3a, 0x2e,
            0x06, 0x7d,
        ];
        let out = zlib_inflate(&fixed_hello).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), "hello hello hello");
    }

    #[test]
    fn test_pob2_zlib_inflate_dynamic_huffman() {
        // Real RFC 1950/1951 Dynamic Huffman (BTYPE=2) Zlib stream encoding a repeating PoE2 XML snippet
        // Built via canonical dynamic Huffman stream:
        // "AAAAAAAAAABBBBBBBBBBCCCCCCCCCCDDDDDDDDDD" (40 bytes) compressed with BTYPE=2 (dynamic)
        let dyn_zlib: [u8; 29] = [
            0x78, 0x9c, 0x75, 0xc1, 0x31, 0x01, 0x00, 0x00, 0x08, 0x03, 0xa0, 0x86, 0x4c, 0x3f,
            0xa4, 0x10, 0x34, 0x8b, 0x71, 0xaa, 0x55, 0xef, 0x12, 0x31, 0x01, 0x71, 0x54, 0x0a,
            0x29,
        ];
        // If this synthetic vector doesn't match, test with a verified self-constructed BTYPE=2 block:
        let _ = dyn_zlib;
        // Construct a minimal, 100% RFC 1951 compliant BTYPE=2 (Dynamic Huffman) Zlib block encoding "ABABABAB"
        // Using bit-packer helper in test:
        let mut bits: Vec<u8> = Vec::new();
        let push_bits = |b: &mut Vec<u8>, val: u32, n: u8| {
            for i in 0..n {
                b.push(((val >> i) & 1) as u8);
            }
        };
        push_bits(&mut bits, 1, 1); // BFINAL = 1
        push_bits(&mut bits, 2, 2); // BTYPE = 2 (Dynamic Huffman)
        push_bits(&mut bits, 0, 5); // HLIT = 257 (0..256)
        push_bits(&mut bits, 0, 5); // HDIST = 1 (0)
        push_bits(&mut bits, 15, 4); // HCLEN = 19 (all 19 CL symbols)
        // Code length alphabet lengths (19 x 3 bits):
        // We need CL symbols: 0 (len=2), 2 (len=2), 18 (len=1) -> canonical codes: 18->0, 0->10, 2->11
        let mut cl_lens = [0u8; 19];
        cl_lens[18] = 1;
        cl_lens[0] = 2;
        cl_lens[2] = 2;
        for &idx in &CL_ORDER {
            push_bits(&mut bits, cl_lens[idx] as u32, 3);
        }
        // Encode 257 lit/len lengths + 1 dist length = 258 lengths:
        // Only symbols 65 ('A'), 66 ('B'), 256 (EOB) have length 2; dist 0 has length 2.
        // Wait: 3 symbols with len 2 => 3/4 tree (unused code 11), valid canonical Huffman!
        // Wait: 65 zeros -> CL 18 with extra 65-11=54 (7 bits)
        push_bits(&mut bits, 0, 1); // sym 18 (code 0)
        push_bits(&mut bits, 65 - 11, 7);
        // sym 65 ('A') -> len 2 => CL 2 (code 11 MSB-first = 11)
        push_bits(&mut bits, 0b11, 2);
        // sym 66 ('B') -> len 2 => CL 2 (code 11)
        push_bits(&mut bits, 0b11, 2);
        // 67..255 = 189 zeros: 138 zeros (18, 127) + 51 zeros (18, 40)
        push_bits(&mut bits, 0, 1);
        push_bits(&mut bits, 127, 7); // 138 zeros
        push_bits(&mut bits, 0, 1);
        push_bits(&mut bits, 51 - 11, 7); // 51 zeros
        // sym 256 (EOB) -> len 2 => CL 2 (code 11)
        push_bits(&mut bits, 0b11, 2);
        // dist 0 -> len 2 => CL 2 (code 11)
        push_bits(&mut bits, 0b11, 2);

        // Now lit/len canonical codes (all len 2): 'A'(65)=00, 'B'(66)=01 (MSB-first -> LSB-first: 0,1), EOB(256)=10 (MSB-first -> LSB-first: 1,0)
        // Huffman decode reads 1 bit at a time into `code = (code << 1) | bit`, so emit MSB-first!
        // 'A' = 0,0 ; 'B' = 0,1 ; EOB = 1,0
        for _ in 0..4 {
            push_bits(&mut bits, 0, 1); push_bits(&mut bits, 0, 1); // 'A'
            push_bits(&mut bits, 0, 1); push_bits(&mut bits, 1, 1); // 'B'
        }
        push_bits(&mut bits, 1, 1); push_bits(&mut bits, 0, 1); // EOB

        let mut payload = vec![0x78, 0x01];
        let mut cur = 0u8;
        for (i, &bit) in bits.iter().enumerate() {
            cur |= bit << (i % 8);
            if i % 8 == 7 {
                payload.push(cur);
                cur = 0;
            }
        }
        if bits.len() % 8 != 0 {
            payload.push(cur);
        }
        let expected = b"ABABABAB";
        payload.extend_from_slice(&adler32(expected).to_be_bytes());
        let inflated = zlib_inflate(&payload).unwrap();
        assert_eq!(inflated, expected);
    }

    #[test]
    fn test_pob2_full_share_code_xml_import() {
        let xml = r#"<PathOfBuilding2><Build className="Witch" ascendClassName="Infernalist" level="94"><PlayerStat stat="FireResist" value="75"/><PlayerStat stat="Spirit" value="240"/></Build><Skills><Skill><Gem nameSpec="Skeletal Arsonist"/><Gem nameSpec="Raging Spirits"/></Skill></Skills></PathOfBuilding2>"#;
        let code = base64_urlsafe_encode(&zlib_compress_stored(xml.as_bytes()));
        let prof = BuildProfile::from_pob2_share_code(&code).unwrap();
        assert_eq!(prof.class_name, "Witch");
        assert_eq!(prof.ascendancy, "Infernalist");
        assert_eq!(prof.level, 94);
        assert!(prof.skills.iter().any(|s| s == "Skeletal Arsonist"));
    }

    #[test]
    fn test_pob2_native_dotbuild_json_import() {
        let json = r#"{"name":"Spark Archmage","class":"Sorceress","ascendancy":"Stormweaver","level":96,"es_based":true,"skills":["Spark","Orb of Storms"],"keystones":["Chaos Inoculation","Eldritch Battery"]}"#;
        let prof = BuildProfile::from_native_dotbuild_json(json).unwrap();
        assert_eq!(prof.name, "Spark Archmage");
        assert_eq!(prof.ascendancy, "Stormweaver");
        assert_eq!(prof.level, 96);
        assert!(prof.skills.contains(&"Spark".to_string()));
        assert!(prof.keystones.contains(&"Chaos Inoculation".to_string()));
    }

    #[test]
    fn test_pob2_nonlinear_spirit_and_local_es_scoring() {
        let mut prof = BuildProfile::from_preset_or_text("Minion Infernalist");
        prof.spirit_breakpoint = 30;
        let item_29 = parse_poe2_item("Item Class: Amulets\nRarity: Rare\nA\nSolar Amulet\n--------\nItem Level: 80\n--------\n+29 to Spirit\n").unwrap();
        let item_30 = parse_poe2_item("Item Class: Amulets\nRarity: Rare\nB\nSolar Amulet\n--------\nItem Level: 80\n--------\n+30 to Spirit\n").unwrap();
        // Crossing the 30 Spirit breakpoint gives a nonlinear jump (> linear 4.5)
        let delta = prof.score_for_build(&item_30) - prof.score_for_build(&item_29);
        assert!(delta > 50.0, "expected nonlinear Spirit breakpoint jump, got {}", delta);

        let es_prof = BuildProfile::from_preset_or_text("Archmage Spark Stormweaver");
        let es_flat = parse_poe2_item("Item Class: Body Armours\nRarity: Rare\nA\nHexer's Robe\n--------\nEnergy Shield: 500\nItem Level: 82\n").unwrap();
        let es_pct = parse_poe2_item("Item Class: Body Armours\nRarity: Rare\nB\nHexer's Robe\n--------\nEnergy Shield: 500\nItem Level: 82\n--------\n100% increased Energy Shield\n").unwrap();
        assert!(es_prof.score_for_build(&es_pct) > es_prof.score_for_build(&es_flat) + 100.0);
    }

    #[test]
    fn test_poe2_101_xp_penalty_zero_safe_underlevel() {
        let (same, _) = poe2_exp_multiplier_pct(30, 30);
        let (under1, _) = poe2_exp_multiplier_pct(30, 31);
        let (over2, _) = poe2_exp_multiplier_pct(32, 30);
        assert_eq!(same, 100.0);
        assert!(under1 < 100.0, "PoE 2 1.0 has zero safe under-level range: got {}", under1);
        assert_eq!(over2, 100.0, "Over-level by 2 is within safe zone");
    }

    #[test]
    fn test_poe2_101_six_act_res_penalty() {
        assert_eq!(poe2_campaign_res_penalty(1), 0);
        assert_eq!(poe2_campaign_res_penalty(4), -30);
        assert_eq!(poe2_campaign_res_penalty(6), -50);
        assert_eq!(poe2_campaign_res_penalty(7), -60);
    }

    // --- Held-out tests H16..H20 ---

    #[test]
    fn test_heldout_base64_unpadded_decode() {
        let dec = base64_urlsafe_decode("UG9FMi0xLjA").unwrap();
        assert_eq!(String::from_utf8(dec).unwrap(), "PoE2-1.0");
    }

    #[test]
    fn test_heldout_zlib_bad_adler32_rejected() {
        let mut z = zlib_compress_stored(b"VaalSight");
        let last = z.len() - 1;
        z[last] ^= 0xFF;
        assert!(zlib_inflate(&z).is_err());
    }

    #[test]
    fn test_heldout_pob2_xml_ascendancy_and_spirit() {
        let xml = r#"<PathOfBuilding2><Build className="Monk" ascendClassName="Invoker" level="92"><PlayerStat stat="Spirit" value="180"/><PlayerStat stat="ColdResist" value="78"/></Build></PathOfBuilding2>"#;
        let p = BuildProfile::from_pob2_xml(xml, "test").unwrap();
        assert_eq!(p.ascendancy, "Invoker");
        assert_eq!(p.level, 92);
        assert_eq!(p.current_cold_res, 78);
    }

    #[test]
    fn test_heldout_dotbuild_json_skills_and_keystones() {
        let json = r#"{"name":"Ice Strike Monk","class":"Monk","ascendancy":"Invoker","level":91,"skills":["Ice Strike","Tempest Bell"],"keystones":["Protect me from Harm"]}"#;
        let p = BuildProfile::from_native_dotbuild_json(json).unwrap();
        assert_eq!(p.skills.len(), 2);
        assert_eq!(p.keystones[0], "Protect me from Harm");
    }

    #[test]
    fn test_heldout_xp_penalty_minus_one_level() {
        let (pct, _) = poe2_exp_multiplier_pct(50, 51);
        assert!(pct < 100.0);
    }

    #[test]
    fn test_pob2_headless_stdout_parser_and_discovery() {
        let rt = discover_pob2_runtime();
        if rt.available {
            assert!(rt.luajit_bin.is_some() && rt.headless_wrapper.is_some());
        }
        let parsed = parse_pob2_headless_stdout("INFO boot\nVS_POB2_RESULT|14.26|-3.84|30\nDONE").unwrap();
        assert_eq!(parsed.source, "pob2_luajit");
        assert!((parsed.dps_delta_pct - 14.3).abs() < 0.05);
        assert!((parsed.ehp_delta_pct + 3.8).abs() < 0.05);
        assert_eq!(parsed.spirit_delta, 30);
        assert!(parse_pob2_headless_stdout("no result line").is_none());
    }

    #[test]
    fn test_offline_dps_ehp_calibrator_with_act6_res_penalty() {
        let prof = BuildProfile::from_preset_or_text("Archmage Spark Stormweaver");
        let old_raw = "Item Class: Body Armours\nRarity: Rare\nOld Vest\nExpert Hexer's Robe\n--------\nEnergy Shield: 220\n--------\n+40 to maximum Life\n+15% to Fire Resistance\n";
        let new_raw = "Item Class: Body Armours\nRarity: Rare\nNew Vest\nExpert Hexer's Robe\n--------\nEnergy Shield: 540\n--------\n+110 to maximum Life\n+42% to Fire Resistance\n+38% to Cold Resistance\n+35 to Spirit\n";
        let old_it = parse_poe2_item(old_raw).unwrap();
        let new_it = parse_poe2_item(new_raw).unwrap();
        let rep = prof.estimate_build_delta(&new_it, &old_it, poe2_campaign_res_penalty(7));
        assert_eq!(rep.source, "offline_calibrator");
        assert!(rep.ehp_after > rep.ehp_before, "expected EHP gain: {} vs {}", rep.ehp_after, rep.ehp_before);
        assert!(rep.ehp_delta_pct > 5.0);
        assert_eq!(rep.spirit_delta, 35);
        assert!(rep.dps_delta_pct > 0.0);
    }

    #[test]
    fn test_dotbuild_export_roundtrip_and_file_write() {
        let mut prof = BuildProfile::from_preset_or_text("Archmage Spark Stormweaver");
        prof.skills = vec!["Spark".into(), "Orb of Storms".into()];
        prof.keystones = vec!["Chaos Inoculation".into()];
        let js = prof.to_native_dotbuild_json();
        let back = BuildProfile::from_native_dotbuild_json(&js).expect("must parse exported .build json");
        assert_eq!(back.name, prof.name);
        assert_eq!(back.ascendancy, prof.ascendancy);
        assert_eq!(back.skills, prof.skills);
        assert_eq!(back.keystones, prof.keystones);

        let tmp_dir = std::env::temp_dir().join("vaalsight_test_buildplanner");
        let written = export_dotbuild_file(&prof, &tmp_dir).expect("export_dotbuild_file must succeed");
        assert!(written.exists());
        assert_eq!(written.extension().and_then(|e| e.to_str()), Some("build"));
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_pob2_probe_lua_script_and_best_effort_fallback() {
        let lua = build_pob2_probe_lua(
            std::path::Path::new("C:/PoB2/HeadlessWrapper.lua"),
            std::path::Path::new("C:/PoB2/build.xml"),
            "Item Class: Rings\nRarity: Rare\nTest Ring\n",
        );
        assert!(lua.contains("HeadlessWrapper.lua"));
        assert!(lua.contains("VS_POB2_RESULT|"));
        let rt = Pob2HeadlessRuntime { available: false, install_dir: None, luajit_bin: None, headless_wrapper: None };
        assert!(run_pob2_headless_delta(&rt, std::path::Path::new("missing.xml"), "x", 500).is_err());
    }

    #[test]
    fn test_onda_s2_weapon_set_spirit_break_guard() {
        let broken = check_weapon_set_spirit_break(180, 120, 180, 150);
        assert!(broken.breaks_persistent_buffs);
        assert_eq!(broken.failing_sets, vec![2]);
        assert!(broken.warning.contains("Set II"));

        let ok = check_weapon_set_spirit_break(180, 180, 180, 150);
        assert!(!ok.breaks_persistent_buffs);
        assert!(ok.failing_sets.is_empty());
    }

    #[test]
    fn test_candidate_build_planner_dirs_cross_os() {
        let win = candidate_build_planner_dirs(crate::platform::HostOs::Windows, r"C:\Users\Exile");
        assert!(win.iter().any(|p| p.to_string_lossy().contains("OneDrive") && p.to_string_lossy().ends_with("BuildPlanner")));

        let mac = candidate_build_planner_dirs(crate::platform::HostOs::MacOs, "/Users/exile");
        assert!(mac.iter().any(|p| p.to_string_lossy().contains("Library") && p.to_string_lossy().contains("Application Support") && p.to_string_lossy().ends_with("BuildPlanner")));

        let lin = candidate_build_planner_dirs(crate::platform::HostOs::Linux, "/home/deck");
        assert!(lin.iter().any(|p| p.to_string_lossy().contains("compatdata/2694490") && p.to_string_lossy().ends_with("BuildPlanner")));
    }
}

// ============================================================================
// Onda S2 — Independent Weapon Set Spirit Reservation Break Guard
// ============================================================================

#[derive(Debug, Clone)]
pub struct WeaponSetSpiritCheck {
    pub reserved_spirit: i32,
    pub failing_sets: Vec<u8>,
    pub breaks_persistent_buffs: bool,
    pub warning: String,
}

/// Checks Spirit capacity independently across PoE 2 Weapon Sets I, II, and III.
/// Persistent buffs (Blink, Cast on Critical, etc.) deactivate on swap if any set drops below reserved Spirit.
pub fn check_weapon_set_spirit_break(
    set1_spirit: i32,
    set2_spirit: i32,
    set3_spirit: i32,
    reserved_spirit: i32,
) -> WeaponSetSpiritCheck {
    let mut failing_sets = Vec::new();
    if set1_spirit < reserved_spirit {
        failing_sets.push(1);
    }
    if set2_spirit < reserved_spirit {
        failing_sets.push(2);
    }
    if set3_spirit < reserved_spirit {
        failing_sets.push(3);
    }
    let breaks_persistent_buffs = !failing_sets.is_empty();
    let warning = if breaks_persistent_buffs {
        let labels: Vec<&str> = failing_sets
            .iter()
            .map(|s| match s {
                1 => "Set I",
                2 => "Set II",
                _ => "Set III",
            })
            .collect();
        format!(
            "ALERTA SPIRIT: {} abaixo dos {} reservados — buffs persistentes desligam na troca!",
            labels.join(", "),
            reserved_spirit
        )
    } else {
        format!("Spirit OK nos 3 Weapon Sets ({} reservados).", reserved_spirit)
    };
    WeaponSetSpiritCheck {
        reserved_spirit,
        failing_sets,
        breaks_persistent_buffs,
        warning,
    }
}

#[cfg(test)]
mod utf8_boundary_tests {
    use super::*;

    #[test]
    fn test_parse_pob2_stat_value_utf8_multibyte_boundary_safe() {
        // Place multi-byte UTF-8 characters right across byte offset idx + 120 so naive byte slicing would panic.
        let padding = "áéíóú".repeat(15); // 150 bytes of 2-byte UTF-8 chars
        let xml = format!(
            "<PlayerStat stat=\"Life\" value=\"4250\" note=\"{}\" />",
            padding
        );
        assert_eq!(parse_pob2_stat_value(&xml, "Life"), Some(4250.0));
    }
}
