#![allow(dead_code)]
//! Opt-In Read-Only Companion Mode for Console (PS5 / Xbox Series X|S) & Cloud Gaming (GeForce NOW).
//! Zero browser/WebView used by the desktop overlay itself; exposes an optional pure-Rust
//! `std::net::TcpListener` LAN HTTP helper ONLY when explicitly launched with `--companion --serve`,
//! featuring pure-Rust QR Code (Version 3-L, 29x29, Reed-Solomon GF(256)) and live SSE (`/api/events`).

use crate::economy;
use crate::item_engine;
use crate::json_mini::{parse_json, JVal};
use crate::state::AppState;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Mutex, OnceLock};

pub const DEFAULT_COMPANION_ADDR: &str = "127.0.0.1:47820";
pub const DEFAULT_COMPANION_LAN_ADDR: &str = "0.0.0.0:47820";

#[derive(Debug, Clone)]
pub struct CompanionEvent {
    pub id: u64,
    pub event_type: String,
    pub data_json: String,
}

static COMPANION_EVENTS: OnceLock<Mutex<Vec<CompanionEvent>>> = OnceLock::new();

pub fn publish_companion_event(event_type: &str, data_json: &str) -> u64 {
    let store = COMPANION_EVENTS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = store.lock() {
        let next_id = list.last().map(|e| e.id + 1).unwrap_or(1);
        list.push(CompanionEvent {
            id: next_id,
            event_type: event_type.to_string(),
            data_json: data_json.to_string(),
        });
        if list.len() > 64 {
            let drain_n = list.len() - 64;
            list.drain(0..drain_n);
        }
        return next_id;
    }
    0
}

pub fn format_sse_event(id: u64, event_type: &str, data_json: &str) -> String {
    let clean_ev: String = event_type
        .chars()
        .filter(|&c| c != '\n' && c != '\r' && c != '\0')
        .collect();
    let clean = data_json.replace('\n', " ").replace('\r', "");
    format!("id: {}\nevent: {}\ndata: {}\n\n", id, clean_ev, clean)
}

// ── Pure-Rust QR Code Encoder (Version 3-L, 29x29, up to 53 UTF-8 bytes) ──

fn gf256_mul(mut a: u8, mut b: u8) -> u8 {
    let mut res = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            res ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D; // x^8 + x^4 + x^3 + x^2 + 1
        }
        b >>= 1;
    }
    res
}

fn rs_remainder(data: &[u8], ec_len: usize) -> Vec<u8> {
    let mut gen = vec![1u8];
    let mut alpha = 1u8;
    for _ in 0..ec_len {
        let mut next = vec![0u8; gen.len() + 1];
        for (i, &g) in gen.iter().enumerate() {
            next[i] ^= g;
            next[i + 1] ^= gf256_mul(g, alpha);
        }
        gen = next;
        alpha = gf256_mul(alpha, 2);
    }
    let mut rem = vec![0u8; ec_len];
    for &b in data {
        let factor = b ^ rem[0];
        rem.remove(0);
        rem.push(0);
        for i in 0..ec_len {
            rem[i] ^= gf256_mul(gen[i + 1], factor);
        }
    }
    rem
}

/// Encodes `text` (up to 53 bytes) into a standard scannable QR Version 3-L (29x29) boolean matrix.
pub fn encode_qr_matrix(text: &str) -> Vec<Vec<bool>> {
    const SIZE: usize = 29;
    const DATA_CAP: usize = 55; // Version 3-L: 55 data codewords, 15 EC codewords
    const EC_LEN: usize = 15;

    let bytes = text.as_bytes();
    let payload_len = bytes.len().min(53);

    let mut bits: Vec<bool> = Vec::with_capacity(DATA_CAP * 8);
    let push_bits = |v: &mut Vec<bool>, val: u32, count: usize| {
        for i in (0..count).rev() {
            v.push(((val >> i) & 1) != 0);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload_len as u32, 8);
    for &b in &bytes[..payload_len] {
        push_bits(&mut bits, b as u32, 8);
    }
    for _ in 0..4 {
        if bits.len() < DATA_CAP * 8 {
            bits.push(false);
        }
    }
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut codewords = Vec::with_capacity(DATA_CAP + EC_LEN);
    for chunk in bits.chunks(8) {
        let mut cw = 0u8;
        for &bit in chunk {
            cw = (cw << 1) | if bit { 1 } else { 0 };
        }
        codewords.push(cw);
    }
    let pad_cycle = [0xECu8, 0x11u8];
    let mut pi = 0usize;
    while codewords.len() < DATA_CAP {
        codewords.push(pad_cycle[pi % 2]);
        pi += 1;
    }
    let ec = rs_remainder(&codewords, EC_LEN);
    codewords.extend_from_slice(&ec);

    let mut mat = vec![vec![false; SIZE]; SIZE];
    let mut reserved = vec![vec![false; SIZE]; SIZE];

    let mut set_fn = |r: usize, c: usize, dark: bool| {
        mat[r][c] = dark;
        reserved[r][c] = true;
    };

    // 3 Finder patterns + separators
    for &(fr, fc) in &[(0usize, 0usize), (0, SIZE - 7), (SIZE - 7, 0)] {
        for dr in 0..7 {
            for dc in 0..7 {
                let dark = dr == 0 || dr == 6 || dc == 0 || dc == 6 || (dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4);
                set_fn(fr + dr, fc + dc, dark);
            }
        }
        for i in 0..8 {
            let sr = if fr == 0 { 7 } else { fr - 1 };
            let sc = if fc == 0 { 7 } else { fc - 1 };
            if fc + i < SIZE {
                set_fn(sr, fc + i, false);
            }
            if fr + i < SIZE {
                set_fn(fr + i, sc, false);
            }
        }
    }

    // Version 3 alignment pattern centered at (22, 22)
    for dr in 0..5 {
        for dc in 0..5 {
            let dark = dr == 0 || dr == 4 || dc == 0 || dc == 4 || (dr == 2 && dc == 2);
            set_fn(20 + dr, 20 + dc, dark);
        }
    }

    // Timing patterns
    drop(set_fn);
    for i in 8..(SIZE - 8) {
        if !reserved[6][i] {
            mat[6][i] = i % 2 == 0;
            reserved[6][i] = true;
        }
        if !reserved[i][6] {
            mat[i][6] = i % 2 == 0;
            reserved[i][6] = true;
        }
    }

    // Dark module + reserve format info strips
    mat[SIZE - 8][8] = true;
    reserved[SIZE - 8][8] = true;
    for i in 0..9 {
        if !reserved[8][i] {
            reserved[8][i] = true;
        }
        if !reserved[i][8] {
            reserved[i][8] = true;
        }
    }
    for i in 0..8 {
        reserved[8][SIZE - 1 - i] = true;
        reserved[SIZE - 1 - i][8] = true;
    }

    // Place data + EC bits in standard zig-zag with Mask 0 ((r + c) % 2 == 0)
    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut col = (SIZE as i32) - 1;
    let mut upward = true;
    while col > 0 {
        if col == 6 {
            col -= 1;
        }
        for step in 0..SIZE {
            let r = if upward { SIZE - 1 - step } else { step };
            for dx in 0..2 {
                let c = (col - dx) as usize;
                if !reserved[r][c] {
                    let raw_bit = if bit_idx < total_bits {
                        ((codewords[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0
                    } else {
                        false
                    };
                    bit_idx += 1;
                    let masked = if (r + c) % 2 == 0 { !raw_bit } else { raw_bit };
                    mat[r][c] = masked;
                }
            }
        }
        upward = !upward;
        col -= 2;
    }

    // Format info for EC Level L (01) + Mask 0 (000) => 15-bit BCH + XOR 0x5412 = 0x77C4
    let fmt: u16 = 0x77C4;
    let fmt_bit = |i: usize| -> bool { ((fmt >> (14 - i)) & 1) != 0 };
    let coords_a = [
        (8, 0), (8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 7), (8, 8),
        (7, 8), (5, 8), (4, 8), (3, 8), (2, 8), (1, 8), (0, 8),
    ];
    let coords_b = [
        (SIZE - 1, 8), (SIZE - 2, 8), (SIZE - 3, 8), (SIZE - 4, 8), (SIZE - 5, 8), (SIZE - 6, 8), (SIZE - 7, 8),
        (8, SIZE - 8), (8, SIZE - 7), (8, SIZE - 6), (8, SIZE - 5), (8, SIZE - 4), (8, SIZE - 3), (8, SIZE - 2), (8, SIZE - 1),
    ];
    for i in 0..15 {
        let b = fmt_bit(i);
        mat[coords_a[i].0][coords_a[i].1] = b;
        mat[coords_b[i].0][coords_b[i].1] = b;
    }

    mat
}

/// Renders a compact terminal ASCII QR code using half-block Unicode characters.
pub fn render_qr_ascii(text: &str) -> String {
    let mat = encode_qr_matrix(text);
    let n = mat.len();
    let pad = 2usize;
    let full = n + pad * 2;
    let is_dark = |r: usize, c: usize| -> bool {
        if r < pad || c < pad || r >= pad + n || c >= pad + n {
            false
        } else {
            mat[r - pad][c - pad]
        }
    };
    let mut out = String::new();
    let mut r = 0usize;
    while r < full {
        for c in 0..full {
            let top = is_dark(r, c);
            let bot = if r + 1 < full { is_dark(r + 1, c) } else { false };
            out.push(match (top, bot) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push('\n');
        r += 2;
    }
    out
}

/// Renders a crisp standalone SVG QR code for pairing Console / Mobile devices on LAN.
pub fn render_qr_svg(text: &str) -> String {
    let mat = encode_qr_matrix(text);
    let n = mat.len();
    let quiet = 2usize;
    let vb = n + quiet * 2;
    let ns = ["http", "://www.w3.org/2000/svg"].concat();
    let mut svg = format!(
        "<svg xmlns=\"{1}\" viewBox=\"0 0 {0} {0}\" width=\"180\" height=\"180\" shape-rendering=\"crispEdges\"><rect width=\"{0}\" height=\"{0}\" fill=\"#f3e8d2\"/><path fill=\"#0c0a09\" d=\"",
        vb, ns
    );
    for (r, row) in mat.iter().enumerate() {
        for (c, &dark) in row.iter().enumerate() {
            if dark {
                svg.push_str(&format!("M{} {}h1v1h-1z", c + quiet, r + quiet));
            }
        }
    }
    svg.push_str("\"/></svg>");
    svg
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn build_companion_status_json(league: &str, version: &str, os_label: &str) -> String {
    JVal::obj(vec![
        ("app", JVal::str_v("VaalSight")),
        ("version", JVal::str_v(version)),
        ("league", JVal::str_v(league)),
        ("host_os", JVal::str_v(os_label)),
        ("tos_compliant", JVal::bool_v(true)),
        ("read_only", JVal::bool_v(true)),
        ("zero_game_inputs", JVal::bool_v(true)),
        ("sse_enabled", JVal::bool_v(true)),
        ("ggg_disclaimer", JVal::str_v("This product isn't affiliated with or endorsed by Grinding Gear Games in any way.")),
    ])
    .to_json()
}

pub fn serve_single_request(addr: &str, status_json: &str) -> Result<(), String> {
    let listener = TcpListener::bind(addr).map_err(|e| format!("bind failed: {}", e))?;
    if let Ok((mut stream, _)) = listener.accept() {
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
        let mut req = [0u8; 1024];
        let _ = stream.read(&mut req);
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nX-Content-Type-Options: nosniff\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status_json.len(),
            status_json
        );
        let _ = stream.write_all(resp.as_bytes());
    }
    Ok(())
}

/// Minimal mobile-first Dark Fantasy companion page served ONLY when `--companion --serve` is active
/// so PS5 / Xbox / GeForce NOW players can check pasted/OCR'd items & Ange scam guards from their phone
/// with live SSE updates (`/api/events`) and LAN QR pairing (`/api/qr.svg`).
pub fn build_companion_mobile_html(league: &str, version: &str) -> String {
    let ver_safe = escape_html(version);
    let lg_safe = escape_html(league);
    format!(
        r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>VaalSight Companion · PoE 2</title><style>body{{background:#0c0a09;color:#e7dcc6;font-family:Georgia,serif;margin:0;padding:16px}}h1{{color:#d4af63;font-size:1.3rem;margin:0 0 8px}}p,label{{font-family:system-ui,sans-serif;font-size:.9rem;color:#c2b59b}}.card{{background:#161311;border:1px solid #6b5431;border-radius:6px;padding:12px;margin:12px 0}}textarea,input,button{{width:100%;box-sizing:border-box;background:#0e0c0a;color:#f3e8d2;border:1px solid #8a6d3b;border-radius:4px;padding:8px;margin-top:6px;font-family:system-ui,sans-serif}}button{{background:#3b2b16;color:#f3d285;font-weight:700;cursor:pointer}}pre{{white-space:pre-wrap;font-size:.82rem;color:#e7dcc6;background:#0a0908;padding:8px;border-radius:4px;overflow-x:auto}}.badge{{display:inline-block;padding:2px 8px;border-radius:4px;background:#263222;color:#9de08f;font-family:system-ui,sans-serif;font-size:.78rem}}.disc{{font-size:.75rem;color:#8e816b;margin-top:16px}}</style></head><body><h1>VaalSight Companion v{ver}</h1><p>Liga: <strong>{lg}</strong> · <span id="sse" class="badge">SSE Conectando...</span></p><div class="card"><label>Colar texto / OCR do item (PoE 2):</label><textarea id="it" rows="6" placeholder="Item Class: Bows&#10;Rarity: Rare..."></textarea><button onclick="chk()">Analisar Item (Sanctified / Exceptional / Tiers)</button><pre id="out">Aguardando item...</pre></div><div class="card"><label>Checar Golpe Merchant Tab (Ange / Gold-Tax):</label><input id="pr" placeholder="Preço anunciado (ex: 1)"><input id="cu" placeholder="Moeda (divine / exalted)" value="divine"><input id="md" placeholder="Mediana em Exalted (ex: 15)"><button onclick="ange()">Verificar Oferta</button><pre id="aout">Aguardando valores...</pre></div><div class="card"><label>Parear outro celular na LAN:</label><div style="margin-top:8px"><img src="/api/qr.svg" alt="QR LAN" width="140" height="140"></div></div><p class="disc">This product isn't affiliated with or endorsed by Grinding Gear Games in any way. Sync filtros de console via FilterBlade Account Sync.</p><script>const es=new EventSource('/api/events');es.onopen=()=>{{document.getElementById('sse').textContent='SSE Ao Vivo';}};es.addEventListener('item',e=>{{document.getElementById('out').textContent=e.data;}});es.addEventListener('merchant',e=>{{document.getElementById('aout').textContent=e.data;}});async function chk(){{const r=await fetch('/api/item-check',{{method:'POST',body:document.getElementById('it').value}});document.getElementById('out').textContent=JSON.stringify(await r.json(),null,2)}}async function ange(){{const r=await fetch('/api/merchant-check',{{method:'POST',body:JSON.stringify({{price:parseFloat(document.getElementById('pr').value||'0'),currency:document.getElementById('cu').value,median_ex:parseFloat(document.getElementById('md').value||'0')}})}});document.getElementById('aout').textContent=JSON.stringify(await r.json(),null,2)}}</script></body></html>"#,
        ver = ver_safe,
        lg = lg_safe
    )
}

/// Pure, unit-testable HTTP router for the Companion LAN server.
/// Returns `(status_line, content_type, body)`.
pub fn route_companion_http(
    method: &str,
    path: &str,
    body: &str,
    league: &str,
    version: &str,
    os_label: &str,
    div_in_ex: f64,
) -> (&'static str, &'static str, String) {
    match (method, path) {
        ("GET", "/") | ("GET", "/index.html") => (
            "200 OK",
            "text/html; charset=utf-8",
            build_companion_mobile_html(league, version),
        ),
        ("GET", "/api/health") => (
            "200 OK",
            "application/json; charset=utf-8",
            r#"{"ok":true,"app":"VaalSight","read_only":true}"#.to_string(),
        ),
        ("GET", "/api/status") => (
            "200 OK",
            "application/json; charset=utf-8",
            build_companion_status_json(league, version, os_label),
        ),
        ("GET", "/api/qr.svg") => (
            "200 OK",
            "image/svg+xml; charset=utf-8",
            render_qr_svg(&format!("http://{}", DEFAULT_COMPANION_ADDR)),
        ),
        ("GET", "/api/economy") => {
            let js = JVal::obj(vec![
                ("league", JVal::str_v(league)),
                ("div_in_ex", JVal::num((div_in_ex * 10.0).round() / 10.0)),
                ("read_only", JVal::bool_v(true)),
            ])
            .to_json();
            ("200 OK", "application/json; charset=utf-8", js)
        }
        ("POST", "/api/item-check") => {
            if let Some(dec) = item_engine::evaluate_item(body, &HashMap::new(), None, league, "pt", None) {
                let (l1, l2, l3, _) = dec.hud_lines_with_mode("pt", false);
                let js = JVal::obj(vec![
                    ("ok", JVal::bool_v(true)),
                    ("verdict", JVal::str_v(&dec.verdict)),
                    ("is_sanctified", JVal::bool_v(dec.item.is_sanctified)),
                    ("is_exceptional", JVal::bool_v(dec.item.is_exceptional)),
                    ("title", JVal::str_v(&l1)),
                    ("summary", JVal::str_v(&l2)),
                    ("warning", JVal::str_v(&l3)),
                ])
                .to_json();
                publish_companion_event("item", &js);
                ("200 OK", "application/json; charset=utf-8", js)
            } else {
                (
                    "400 Bad Request",
                    "application/json; charset=utf-8",
                    r#"{"ok":false,"error":"Texto não reconhecido como item do Path of Exile 2."}"#.to_string(),
                )
            }
        }
        ("POST", "/api/merchant-check") => {
            let v = parse_json(body);
            let price = v.get_f64("price").unwrap_or(0.0);
            let currency = v.get_str("currency").unwrap_or("exalted");
            let median_ex = v.get_f64("median_ex").unwrap_or(0.0);
            let audit = economy::evaluate_merchant_listing(price, currency, median_ex, div_in_ex.max(1.0), 82);
            let sev_str = match audit.severity {
                economy::MerchantScamSeverity::Safe => "SAFE",
                economy::MerchantScamSeverity::Caution => "CAUTION",
                economy::MerchantScamSeverity::ScamAlert => "SCAM_ALERT",
            };
            let js = JVal::obj(vec![
                ("ok", JVal::bool_v(true)),
                ("severity", JVal::str_v(sev_str)),
                ("listed_ex_equiv", JVal::num(audit.listed_ex_equiv)),
                ("ratio_vs_median", JVal::num(audit.ratio_vs_median)),
                ("estimated_gold_fee", JVal::uint(audit.estimated_gold_fee)),
                ("gold_tax_arbitrage", JVal::bool_v(audit.gold_tax_arbitrage)),
                (
                    "warning",
                    match audit.warning {
                        Some(w) => JVal::str_v(&w),
                        None => JVal::Null,
                    },
                ),
            ])
            .to_json();
            publish_companion_event("merchant", &js);
            ("200 OK", "application/json; charset=utf-8", js)
        }
        _ => (
            "404 Not Found",
            "application/json; charset=utf-8",
            r#"{"ok":false,"error":"Endpoint not found"}"#.to_string(),
        ),
    }
}

const MAX_SSE_CLIENTS: usize = 16;
static ACTIVE_SSE_CLIENTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct SseSlotGuard;
impl Drop for SseSlotGuard {
    fn drop(&mut self) {
        ACTIVE_SSE_CLIENTS.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

fn try_acquire_sse_slot() -> Option<SseSlotGuard> {
    let prev = ACTIVE_SSE_CLIENTS.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    if prev >= MAX_SSE_CLIENTS {
        ACTIVE_SSE_CLIENTS.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        None
    } else {
        Some(SseSlotGuard)
    }
}

fn serve_sse_stream(mut stream: TcpStream, status_json: String, _guard: SseSlotGuard) {
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nCache-Control: no-cache\r\nX-Content-Type-Options: nosniff\r\nConnection: keep-alive\r\n\r\n";
    if stream.write_all(header.as_bytes()).is_err() {
        return;
    }
    let init = format_sse_event(0, "status", &status_json);
    if stream.write_all(init.as_bytes()).is_err() {
        return;
    }
    let _ = stream.flush();

    let mut last_seen = 0u64;
    let store = COMPANION_EVENTS.get_or_init(|| Mutex::new(Vec::new()));
    for _tick in 0..600 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let pending: Vec<CompanionEvent> = store
            .lock()
            .map(|l| l.iter().filter(|e| e.id > last_seen).cloned().collect())
            .unwrap_or_default();
        for ev in pending {
            last_seen = ev.id;
            let frame = format_sse_event(ev.id, &ev.event_type, &ev.data_json);
            if stream.write_all(frame.as_bytes()).is_err() {
                return;
            }
            let _ = stream.flush();
        }
    }
}

const MAX_COMPANION_HEADER_BYTES: usize = 8 * 1024;
const MAX_COMPANION_BODY_BYTES: usize = 64 * 1024;
const MAX_HTTP_WORKERS: usize = 16;
static ACTIVE_HTTP_WORKERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct HttpWorkerGuard;
impl Drop for HttpWorkerGuard {
    fn drop(&mut self) {
        ACTIVE_HTTP_WORKERS.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

fn try_acquire_http_worker() -> Option<HttpWorkerGuard> {
    let prev = ACTIVE_HTTP_WORKERS.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    if prev >= MAX_HTTP_WORKERS {
        ACTIVE_HTTP_WORKERS.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        None
    } else {
        Some(HttpWorkerGuard)
    }
}

/// Validates HTTP `Host` header against loopback or RFC1918 private LAN addresses to prevent DNS rebinding.
fn is_allowed_host_header(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    if h.is_empty() {
        return false;
    }
    let bare = if let Some(rest) = h.strip_prefix('[') {
        match rest.split_once(']') {
            Some((v6, _)) => v6,
            None => return false,
        }
    } else {
        h.split(':').next().unwrap_or("")
    };
    if bare == "localhost" || bare == "127.0.0.1" || bare == "::1" {
        return true;
    }
    let octets: Vec<u8> = bare.split('.').filter_map(|p| p.parse::<u8>().ok()).collect();
    if octets.len() == 4 {
        return octets[0] == 10
            || (octets[0] == 192 && octets[1] == 168)
            || (octets[0] == 172 && (16..=31).contains(&octets[1]));
    }
    false
}

/// Validates `Origin` and `Sec-Fetch-Site` on state-mutating POST requests to block cross-site CSRF.
fn is_allowed_post_origin(origin: Option<&str>, sec_fetch_site: Option<&str>) -> bool {
    if let Some(site) = sec_fetch_site {
        if site.trim().eq_ignore_ascii_case("cross-site") {
            return false;
        }
    }
    if let Some(orig) = origin {
        let trimmed = orig.trim();
        let after_scheme = trimmed
            .strip_prefix("http://")
            .or_else(|| trimmed.strip_prefix("https://"))
            .unwrap_or("");
        let host_port = after_scheme.split('/').next().unwrap_or("");
        return is_allowed_host_header(host_port);
    }
    true
}

fn read_http_request(stream: &mut TcpStream) -> Result<String, &'static str> {
    let mut raw: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    let mut header_end: Option<usize> = None;
    let mut content_len: usize = 0;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                        let hend = pos + 4;
                        header_end = Some(hend);
                        let hdr_str = String::from_utf8_lossy(&raw[..hend]);
                        for line in hdr_str.lines().skip(1) {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.trim().eq_ignore_ascii_case("content-length") {
                                    content_len = v.trim().parse::<usize>().unwrap_or(0);
                                }
                            }
                        }
                        if content_len > MAX_COMPANION_BODY_BYTES {
                            return Err("413 Payload Too Large");
                        }
                    } else if raw.len() > MAX_COMPANION_HEADER_BYTES {
                        return Err("431 Request Header Fields Too Large");
                    }
                }
                if let Some(hend) = header_end {
                    if raw.len() >= hend + content_len {
                        raw.truncate(hend + content_len);
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    if raw.is_empty() {
        return Err("400 Bad Request");
    }
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

fn handle_stream(mut stream: TcpStream, bind_url: &str, league: &str, version: &str, os_label: &str, div_in_ex: f64) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
    let req = match read_http_request(&mut stream) {
        Ok(r) => r,
        Err(status) => {
            let resp = format!("HTTP/1.1 {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", status);
            let _ = stream.write_all(resp.as_bytes());
            return;
        }
    };
    let (head, body) = req.split_once("\r\n\r\n").unwrap_or((req.as_str(), ""));
    let mut lines = head.lines();
    let first = lines.next().unwrap_or("GET / HTTP/1.1");
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/");

    let mut host_hdr: Option<&str> = None;
    let mut origin_hdr: Option<&str> = None;
    let mut fetch_site_hdr: Option<&str> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kt = k.trim();
            let vt = v.trim();
            if kt.eq_ignore_ascii_case("host") {
                host_hdr = Some(vt);
            } else if kt.eq_ignore_ascii_case("origin") {
                origin_hdr = Some(vt);
            } else if kt.eq_ignore_ascii_case("sec-fetch-site") {
                fetch_site_hdr = Some(vt);
            }
        }
    }

    if let Some(h) = host_hdr {
        if !is_allowed_host_header(h) {
            let resp = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(resp.as_bytes());
            return;
        }
    }
    if method == "POST" && !is_allowed_post_origin(origin_hdr, fetch_site_hdr) {
        let resp = "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    if method == "GET" && path == "/api/events" {
        if let Some(guard) = try_acquire_sse_slot() {
            let status = build_companion_status_json(league, version, os_label);
            std::thread::spawn(move || serve_sse_stream(stream, status, guard));
        } else {
            let busy = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = stream.write_all(busy.as_bytes());
        }
        return;
    }

    if method == "GET" && path == "/api/qr.svg" {
        let svg = render_qr_svg(bind_url);
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/svg+xml; charset=utf-8\r\nX-Content-Type-Options: nosniff\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            svg.len(),
            svg
        );
        let _ = stream.write_all(resp.as_bytes());
        return;
    }

    let (status, ctype, resp_body) =
        route_companion_http(method, path, body, league, version, os_label, div_in_ex);
    let csp = if ctype.starts_with("text/html") {
        "Content-Security-Policy: default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'\r\n"
    } else {
        ""
    };
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        ctype,
        csp,
        resp_body.len(),
        resp_body
    );
    let _ = stream.write_all(resp.as_bytes());
}

/// Runs a persistent pure-Rust HTTP + SSE server for Console (PS5/Xbox) and GeForce NOW players.
/// Defaults to loopback (`127.0.0.1:47820`); pass `0.0.0.0:47820` explicitly for LAN pairing.
pub fn run_companion_lan_server(bind_addr: &str, version: &str, os_label: &str) -> Result<(), String> {
    let st = AppState::new(0);
    let listener = TcpListener::bind(bind_addr).map_err(|e| format!("LAN bind {} failed: {}", bind_addr, e))?;
    let url = format!("http://{}", bind_addr);
    println!("VAALSIGHT_COMPANION_LAN_READY {}", url);
    println!("{}", render_qr_ascii(&url));
    for incoming in listener.incoming() {
        if let Ok(mut stream) = incoming {
            if let Some(_worker_guard) = try_acquire_http_worker() {
                let u = url.clone();
                let lg = st.league.clone();
                let ver = version.to_string();
                let osl = os_label.to_string();
                let div = st.economy.div_in_ex;
                std::thread::spawn(move || {
                    let _guard = _worker_guard;
                    handle_stream(stream, &u, &lg, &ver, &osl, div);
                });
            } else {
                let busy = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                let _ = stream.write_all(busy.as_bytes());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_companion_status_json_fields() {
        let js = build_companion_status_json("Standard", "5.0.0", "linux");
        assert!(js.contains("\"app\":\"VaalSight\""));
        assert!(js.contains("\"tos_compliant\":true"));
        assert!(js.contains("\"sse_enabled\":true"));
        assert!(js.contains("Grinding Gear Games"));
    }

    #[test]
    fn test_companion_lan_http_routes_all_endpoints() {
        let (st_home, ct_home, html) = route_companion_http("GET", "/", "", "Standard", "5.0.0", "linux", 120.0);
        assert_eq!(st_home, "200 OK");
        assert!(ct_home.contains("text/html"));
        assert!(html.contains("VaalSight Companion"));
        assert!(html.contains("EventSource('/api/events')"));

        let (st_status, _, sjson) = route_companion_http("GET", "/api/status", "", "Standard", "5.0.0", "macos", 120.0);
        assert_eq!(st_status, "200 OK");
        assert!(sjson.contains("\"host_os\":\"macos\""));

        let (st_econ, _, ejson) = route_companion_http("GET", "/api/economy", "", "Standard", "5.0.0", "windows", 135.5);
        assert_eq!(st_econ, "200 OK");
        assert!(ejson.contains("135.5"));

        let raw_item = "Item Class: Amulets\nRarity: Unique\nAstramentis\nStellar Amulet\n--------\nItem Level: 82\n--------\nSanctified\n";
        let (st_item, _, ijson) = route_companion_http("POST", "/api/item-check", raw_item, "Standard", "5.0.0", "linux", 120.0);
        assert_eq!(st_item, "200 OK");
        assert!(ijson.contains("\"is_sanctified\":true"));

        let (st_scam, _, mjson) = route_companion_http(
            "POST",
            "/api/merchant-check",
            r#"{"price":1.0,"currency":"divine","median_ex":15.0}"#,
            "Standard",
            "5.0.0",
            "linux",
            120.0,
        );
        assert_eq!(st_scam, "200 OK");
        assert!(mjson.contains("SCAM_ALERT"));

        let (st_404, _, _) = route_companion_http("GET", "/nonexistent", "", "Standard", "5.0.0", "linux", 120.0);
        assert_eq!(st_404, "404 Not Found");
    }

    #[test]
    fn test_qr_code_matrix_ascii_and_svg_generation() {
        let addr = format!("http://{}", DEFAULT_COMPANION_ADDR);
        let mat = encode_qr_matrix(&addr);
        assert_eq!(mat.len(), 29);
        assert_eq!(mat[0].len(), 29);
        assert!(mat[0][0]);
        assert!(!mat[1][1]);
        assert!(mat[2][2]);

        let ascii = render_qr_ascii(&addr);
        assert!(ascii.contains('█') || ascii.contains('▀') || ascii.contains('▄'));

        let (st_qr, ct_qr, svg) = route_companion_http("GET", "/api/qr.svg", "", "Standard", "5.0.0", "linux", 120.0);
        assert_eq!(st_qr, "200 OK");
        assert!(ct_qr.contains("image/svg+xml"));
        assert!(svg.starts_with("<svg") && svg.contains("viewBox=\"0 0 33 33\""));
    }

    #[test]
    fn test_companion_sse_event_formatting_and_publish() {
        let id = publish_companion_event("item", "{\"ok\":true}");
        assert!(id >= 1);
        let frame = format_sse_event(id, "item", "{\"ok\":true}");
        assert!(frame.starts_with(&format!("id: {}\nevent: item\ndata: ", id)));
        assert!(frame.ends_with("\n\n"));
    }

    #[test]
    fn test_companion_host_and_origin_guards_block_dns_rebinding_and_csrf() {
        assert!(is_allowed_host_header("127.0.0.1:47820"));
        assert!(is_allowed_host_header("localhost:47820"));
        assert!(is_allowed_host_header("[::1]:47820"));
        assert!(is_allowed_host_header("192.168.1.42:47820"));
        assert!(is_allowed_host_header("10.0.0.5:47820"));
        assert!(is_allowed_host_header("172.16.0.10:47820"));
        assert!(!is_allowed_host_header("evil.example:47820"));
        assert!(!is_allowed_host_header("rebind.attacker.net"));
        assert!(!is_allowed_host_header("172.32.0.1:47820"));

        assert!(is_allowed_post_origin(Some("http://127.0.0.1:47820"), Some("same-origin")));
        assert!(is_allowed_post_origin(None, None));
        assert!(!is_allowed_post_origin(Some("https://evil.example"), Some("same-origin")));
        assert!(!is_allowed_post_origin(Some("http://127.0.0.1:47820"), Some("cross-site")));
    }

    #[test]
    fn test_sse_event_type_strips_newlines_and_health_endpoint() {
        let frame = format_sse_event(7, "item\r\ndata: spoofed", "{\"ok\":true}");
        assert!(!frame.contains("event: item\n"));
        assert!(frame.starts_with("id: 7\nevent: itemdata: spoofed\ndata: "));
        let (st, _, body) = route_companion_http("GET", "/api/health", "", "Standard", "1.0.0", "linux", 120.0);
        assert_eq!(st, "200 OK");
        assert!(body.contains("\"read_only\":true"));
    }
}
