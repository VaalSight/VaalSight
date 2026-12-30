#![allow(dead_code)]
//! Zero-dependency RFC-8259 JSON parser, serializer, and ergonomic builder.

#[derive(Debug, Clone, PartialEq)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(Vec<(String, JVal)>),
}

impl JVal {
    pub fn obj(entries: Vec<(&str, JVal)>) -> Self {
        JVal::Obj(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
    }

    pub fn obj_owned(entries: Vec<(String, JVal)>) -> Self {
        JVal::Obj(entries)
    }

    pub fn arr(items: Vec<JVal>) -> Self {
        JVal::Arr(items)
    }

    pub fn str_v(s: impl Into<String>) -> Self {
        JVal::Str(s.into())
    }

    pub fn num(n: f64) -> Self {
        if n.is_finite() {
            JVal::Num(n)
        } else {
            JVal::Num(0.0)
        }
    }

    pub fn int(n: i64) -> Self {
        JVal::Num(n as f64)
    }

    pub fn uint(n: u64) -> Self {
        JVal::Num(n as f64)
    }

    pub fn bool_v(b: bool) -> Self {
        JVal::Bool(b)
    }

    pub fn get(&self, key: &str) -> Option<&JVal> {
        match self {
            JVal::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(JVal::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        match self.get(key) {
            Some(JVal::Num(n)) => Some(*n),
            Some(JVal::Str(s)) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    pub fn get_u64(&self, key: &str) -> Option<u64> {
        self.get_f64(key).map(|n| n.max(0.0) as u64)
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        match self.get(key) {
            Some(JVal::Bool(b)) => Some(*b),
            _ => None,
        }
    }

    pub fn get_str_vec(&self, key: &str) -> Vec<String> {
        match self.get(key) {
            Some(JVal::Arr(items)) => items
                .iter()
                .filter_map(|v| match v {
                    JVal::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(256);
        self.write_json(&mut out);
        out
    }

    fn write_json(&self, out: &mut String) {
        match self {
            JVal::Null => out.push_str("null"),
            JVal::Bool(true) => out.push_str("true"),
            JVal::Bool(false) => out.push_str("false"),
            JVal::Num(n) => {
                if !n.is_finite() {
                    out.push('0');
                } else if (n.fract() == 0.0) && (*n >= -9_007_199_254_740_992.0) && (*n <= 9_007_199_254_740_992.0) {
                    out.push_str(&format!("{}", *n as i64));
                } else {
                    out.push_str(&format!("{}", n));
                }
            }
            JVal::Str(s) => write_escaped_str(s, out),
            JVal::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_json(out);
                }
                out.push(']');
            }
            JVal::Obj(entries) => {
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_escaped_str(k, out);
                    out.push(':');
                    v.write_json(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_escaped_str(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

const MAX_JSON_DEPTH: usize = 64;
const MAX_JSON_BYTES: usize = 2 * 1024 * 1024;

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
            depth: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Option<JVal> {
        self.skip_ws();
        match self.peek()? {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => self.parse_str().map(JVal::Str),
            b't' => self.expect_lit(b"true").map(|_| JVal::Bool(true)),
            b'f' => self.expect_lit(b"false").map(|_| JVal::Bool(false)),
            b'n' => self.expect_lit(b"null").map(|_| JVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            _ => None,
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Option<()> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Some(())
        } else {
            None
        }
    }

    fn parse_str(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{08}'),
                    b'f' => out.push('\u{0C}'),
                    b'u' => {
                        if self.pos + 4 <= self.bytes.len() {
                            let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).ok()?;
                            self.pos += 4;
                            if let Ok(code) = u32::from_str_radix(hex, 16) {
                                if let Some(c) = char::from_u32(code) {
                                    out.push(c);
                                }
                            }
                        }
                    }
                    _ => out.push(esc as char),
                }
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.pos..]).ok()?;
                let ch = rest.chars().next()?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        None
    }

    fn parse_num(&mut self) -> Option<JVal> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        s.parse::<f64>().ok().map(JVal::num)
    }

    fn parse_arr(&mut self) -> Option<JVal> {
        if self.depth >= MAX_JSON_DEPTH {
            return None;
        }
        self.depth += 1;
        self.pos += 1; // '['
        let mut items = Vec::new();
        let res = loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                break Some(JVal::Arr(items));
            }
            let Some(v) = self.parse_value() else {
                break None;
            };
            items.push(v);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break Some(JVal::Arr(items));
                }
                _ => break None,
            }
        };
        self.depth -= 1;
        res
    }

    fn parse_obj(&mut self) -> Option<JVal> {
        if self.depth >= MAX_JSON_DEPTH {
            return None;
        }
        self.depth += 1;
        self.pos += 1; // '{'
        let mut entries = Vec::new();
        let res = loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                break Some(JVal::Obj(entries));
            }
            let Some(key) = self.parse_str() else {
                break None;
            };
            self.skip_ws();
            if self.peek() != Some(b':') {
                break None;
            }
            self.pos += 1;
            let Some(val) = self.parse_value() else {
                break None;
            };
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break Some(JVal::Obj(entries));
                }
                _ => break None,
            }
        };
        self.depth -= 1;
        res
    }
}

pub fn parse_json(input: &str) -> JVal {
    if input.len() > MAX_JSON_BYTES {
        return JVal::Obj(Vec::new());
    }
    Parser::new(input)
        .parse_value()
        .unwrap_or_else(|| JVal::Obj(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_unicode_and_escapes() {
        let v = JVal::obj(vec![
            ("title", JVal::str_v("VaalSight — PoE 2 \"1.0\"\nLinha 2")),
            ("ok", JVal::bool_v(true)),
            ("score", JVal::num(99.5)),
            ("arr", JVal::arr(vec![JVal::int(1), JVal::str_v("▲ BRICK")])),
        ]);
        let s = v.to_json();
        let parsed = parse_json(&s);
        assert_eq!(parsed.get_str("title"), Some("VaalSight — PoE 2 \"1.0\"\nLinha 2"));
        assert_eq!(parsed.get_bool("ok"), Some(true));
        assert_eq!(parsed.get_f64("score"), Some(99.5));
    }

    #[test]
    fn json_edge_cases_nested_negative_and_malformed_fallback() {
        let raw = r#"{"neg":-42.5,"nested":{"ok":false,"arr":[1,2,3]},"empty":[]}"#;
        let parsed = parse_json(raw);
        assert_eq!(parsed.get_f64("neg"), Some(-42.5));
        assert_eq!(parsed.get("nested").and_then(|n| n.get_bool("ok")), Some(false));
        assert!(matches!(
            parsed.get("nested").and_then(|n| n.get("arr")),
            Some(JVal::Arr(v)) if v.len() == 3
        ));
        let broken = parse_json("{not valid json!!!");
        assert!(matches!(broken, JVal::Obj(_)));
    }

    #[test]
    fn redteam_adversarial_fuzz_stack_overflow_unicode_xss_and_dos() {
        // 1. Deeply nested JSON stack overflow bomb (50,000 nested brackets)
        let deep_arr = "[".repeat(50_000) + &"]".repeat(50_000);
        let res_arr = parse_json(&deep_arr);
        assert!(matches!(res_arr, JVal::Obj(v) if v.is_empty()));

        let deep_obj = "{\"a\":".repeat(500) + "1" + &"}".repeat(500);
        let res_obj = parse_json(&deep_obj);
        assert!(matches!(res_obj, JVal::Obj(v) if v.is_empty()));

        // 2. Non-finite float (Inf) & oversized JSON (> 2 MB)
        let inf_val = parse_json(r#"{"x": 1e999}"#);
        assert_eq!(inf_val.get_f64("x"), Some(0.0));
        let huge_json = format!(r#"{{"s":"{}"}}"#, "A".repeat(2 * 1024 * 1024 + 64));
        assert!(matches!(parse_json(&huge_json), JVal::Obj(v) if v.is_empty()));

        // 3. Turkish Unicode 'İ' byte-length expansion panic test in PoE 2 item parser
        let unicode_attack = "Item Class: Bows\nRarity: Rare\nEvil Bow\nWarmonger Bow\n--------\n{ İİİİİİİİ Tier: 1 }\n+120 to maximum Life\n";
        let parsed = crate::item_engine::parse_poe2_item(unicode_attack);
        assert!(parsed.is_some());

        // 4. Oversized clipboard DoS (> 64 KB) rejected in O(1)
        let huge_clip = format!("Item Class: Bows\nRarity: Rare\n{}", "X".repeat(70_000));
        assert!(crate::item_engine::parse_poe2_item(&huge_clip).is_none());

        // 5. Companion HTML XSS & JSON injection neutralization
        let xss_league = r#"<script>alert("xss")</script>"#;
        let html = crate::companion::build_companion_mobile_html(xss_league, "1.0.0<img/src=x>");
        assert!(!html.contains("<script>alert("));
        assert!(html.contains("&lt;script&gt;"));
        let status_json = crate::companion::build_companion_status_json(xss_league, "1.0.0", "windows");
        let parsed_status = parse_json(&status_json);
        assert_eq!(parsed_status.get_str("league"), Some(xss_league));
    }
}
