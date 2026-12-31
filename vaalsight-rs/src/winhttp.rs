//! Zero-dependency native Windows TLS 1.3 HTTPS client via built-in winhttp.dll.
//! Supports GET/POST JSON, custom headers (POESESSID, User-Agent), response status codes,
//! X-Rate-Limit header extraction, and safe timeouts without external crates.
#![allow(non_snake_case, non_camel_case_types, dead_code)]

#[cfg(target_os = "windows")]
use crate::win32;
#[cfg(target_os = "windows")]
use std::ffi::c_void;
#[cfg(target_os = "windows")]
use std::ptr::{null, null_mut};

#[cfg(target_os = "windows")]
type HINTERNET = *mut c_void;
#[cfg(target_os = "windows")]
type DWORD = u32;
#[cfg(target_os = "windows")]
type BOOL = i32;

#[cfg(target_os = "windows")]
const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: DWORD = 0;
#[cfg(target_os = "windows")]
const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: DWORD = 4;
#[cfg(target_os = "windows")]
const WINHTTP_FLAG_SECURE: DWORD = 0x0080_0000;
#[cfg(target_os = "windows")]
const WINHTTP_ADDREQ_FLAG_ADD: DWORD = 0x2000_0000;
#[cfg(target_os = "windows")]
const WINHTTP_ADDREQ_FLAG_REPLACE: DWORD = 0x8000_0000;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_STATUS_CODE: DWORD = 19;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_CUSTOM: DWORD = 65535;
#[cfg(target_os = "windows")]
const WINHTTP_QUERY_FLAG_NUMBER: DWORD = 0x2000_0000;

#[cfg(target_os = "windows")]
#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        pszAgentW: *const u16,
        dwAccessType: DWORD,
        pszProxyW: *const u16,
        pszProxyBypassW: *const u16,
        dwFlags: DWORD,
    ) -> HINTERNET;
    fn WinHttpSetTimeouts(
        hInternet: HINTERNET,
        nResolveTimeout: i32,
        nConnectTimeout: i32,
        nSendTimeout: i32,
        nReceiveTimeout: i32,
    ) -> BOOL;
    fn WinHttpConnect(
        hSession: HINTERNET,
        pswzServerName: *const u16,
        nServerPort: u16,
        dwReserved: DWORD,
    ) -> HINTERNET;
    fn WinHttpOpenRequest(
        hConnect: HINTERNET,
        pwszVerb: *const u16,
        pwszObjectName: *const u16,
        pwszVersion: *const u16,
        pwszReferrer: *const u16,
        ppwszAcceptTypes: *const *const u16,
        dwFlags: DWORD,
    ) -> HINTERNET;
    fn WinHttpAddRequestHeaders(
        hRequest: HINTERNET,
        lpszHeaders: *const u16,
        dwHeadersLength: DWORD,
        dwModifiers: DWORD,
    ) -> BOOL;
    fn WinHttpSendRequest(
        hRequest: HINTERNET,
        lpszHeaders: *const u16,
        dwHeadersLength: DWORD,
        lpOptional: *const c_void,
        dwOptionalLength: DWORD,
        dwTotalLength: DWORD,
        dwContext: usize,
    ) -> BOOL;
    fn WinHttpReceiveResponse(hRequest: HINTERNET, lpReserved: *mut c_void) -> BOOL;
    fn WinHttpQueryHeaders(
        hRequest: HINTERNET,
        dwInfoLevel: DWORD,
        pwszName: *const u16,
        lpBuffer: *mut c_void,
        lpdwBufferLength: *mut DWORD,
        lpdwIndex: *mut DWORD,
    ) -> BOOL;
    fn WinHttpQueryDataAvailable(hRequest: HINTERNET, lpdwNumberOfBytesAvailable: *mut DWORD) -> BOOL;
    fn WinHttpReadData(
        hRequest: HINTERNET,
        lpBuffer: *mut c_void,
        dwNumberOfBytesToRead: DWORD,
        lpdwNumberOfBytesRead: *mut DWORD,
    ) -> BOOL;
    fn WinHttpCloseHandle(hInternet: HINTERNET) -> BOOL;
}

/// Zero-dependency RAII guard for WinHTTP handles (`HINTERNET`) preventing leaks on early returns.
#[cfg(target_os = "windows")]
struct WinHttpHandle(HINTERNET);
#[cfg(target_os = "windows")]
impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u32,
    pub body: String,
    pub rate_limit_policy: Option<String>,
    pub rate_limit_rules: Option<String>,
    pub rate_limit_limits: Option<String>,
    pub rate_limit_state: Option<String>,
    pub retry_after_secs: Option<u64>,
}

#[cfg(target_os = "windows")]
fn query_custom_header(hreq: HINTERNET, name: &str) -> Option<String> {
    let wname = win32::to_wide(name);
    let mut buf = [0u16; 256];
    let mut byte_len = (buf.len() * 2) as DWORD;
    let mut idx: DWORD = 0;
    unsafe {
        let ok = WinHttpQueryHeaders(
            hreq,
            WINHTTP_QUERY_CUSTOM,
            wname.as_ptr(),
            buf.as_mut_ptr() as *mut c_void,
            &mut byte_len,
            &mut idx,
        );
        if ok != 0 && byte_len >= 2 {
            let chars = (byte_len as usize) / 2;
            let s = String::from_utf16_lossy(&buf[..chars.min(buf.len())]);
            let trimmed = s.trim_end_matches('\0').trim().to_string();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
pub fn https_request(
    method: &str,
    host: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&str>,
) -> Result<HttpResponse, String> {
    if host.is_empty() || host.chars().any(|c| c.is_control() || c.is_whitespace()) || path.chars().any(|c| c.is_control()) {
        return Err("Invalid host or path characters".into());
    }
    unsafe {
        let ua = win32::to_wide(concat!("VaalSight/", env!("CARGO_PKG_VERSION"), " (PoE2 Native Rust Overlay; GPLv3)"));
        let mut hsession = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        );
        if hsession.is_null() {
            hsession = WinHttpOpen(
                ua.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                null(),
                null(),
                0,
            );
        }
        if hsession.is_null() {
            return Err("WinHttpOpen failed".into());
        }
        let _session_guard = WinHttpHandle(hsession);
        WinHttpSetTimeouts(hsession, 3000, 3500, 4000, 6500);

        let whost = win32::to_wide(host);
        let hconnect = WinHttpConnect(hsession, whost.as_ptr(), 443, 0);
        if hconnect.is_null() {
            return Err("WinHttpConnect failed".into());
        }
        let _connect_guard = WinHttpHandle(hconnect);

        let wverb = win32::to_wide(method);
        let wpath = win32::to_wide(path);
        let hreq = WinHttpOpenRequest(
            hconnect,
            wverb.as_ptr(),
            wpath.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        );
        if hreq.is_null() {
            return Err("WinHttpOpenRequest failed".into());
        }
        let _req_guard = WinHttpHandle(hreq);

        let mut hdr_block = String::from("Accept: application/json\r\n");
        if body.is_some() {
            hdr_block.push_str("Content-Type: application/json\r\n");
        }
        for (k, v) in extra_headers {
            if k.chars().any(|c| c == '\r' || c == '\n' || c == '\0' || c == ':')
                || v.chars().any(|c| c == '\r' || c == '\n' || c == '\0')
            {
                continue;
            }
            hdr_block.push_str(k);
            hdr_block.push_str(": ");
            hdr_block.push_str(v);
            hdr_block.push_str("\r\n");
        }
        let whdr = win32::to_wide(&hdr_block);
        WinHttpAddRequestHeaders(
            hreq,
            whdr.as_ptr(),
            (whdr.len() - 1) as DWORD,
            WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
        );

        let body_bytes = body.map(|b| b.as_bytes()).unwrap_or(&[]);
        let send_ok = WinHttpSendRequest(
            hreq,
            null(),
            0,
            if body_bytes.is_empty() {
                null()
            } else {
                body_bytes.as_ptr() as *const c_void
            },
            body_bytes.len() as DWORD,
            body_bytes.len() as DWORD,
            0,
        );
        if send_ok == 0 || WinHttpReceiveResponse(hreq, null_mut()) == 0 {
            return Err("HTTPS request failed or timed out".into());
        }

        let mut status: DWORD = 0;
        let mut status_len = std::mem::size_of::<DWORD>() as DWORD;
        let mut idx: DWORD = 0;
        WinHttpQueryHeaders(
            hreq,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut DWORD as *mut c_void,
            &mut status_len,
            &mut idx,
        );

        let rate_limit_policy = query_custom_header(hreq, "X-Rate-Limit-Policy");
        let rate_limit_rules = query_custom_header(hreq, "X-Rate-Limit-Rules");
        let rate_limit_limits = query_custom_header(hreq, "X-Rate-Limit-Ip")
            .or_else(|| query_custom_header(hreq, "X-Rate-Limit-Account"));
        let rate_limit_state = query_custom_header(hreq, "X-Rate-Limit-Ip-State")
            .or_else(|| query_custom_header(hreq, "X-Rate-Limit-Account-State"));
        let retry_after_secs = query_custom_header(hreq, "Retry-After")
            .and_then(|s| s.parse::<u64>().ok());

        let mut raw_bytes = Vec::with_capacity(8192);
        loop {
            let mut avail: DWORD = 0;
            if WinHttpQueryDataAvailable(hreq, &mut avail) == 0 || avail == 0 {
                break;
            }
            if raw_bytes.len() >= MAX_HTTP_RESPONSE_BYTES {
                break;
            }
            let remaining = MAX_HTTP_RESPONSE_BYTES - raw_bytes.len();
            let to_read = (avail.min(16384) as usize).min(remaining);
            let mut chunk = vec![0u8; to_read];
            let mut read: DWORD = 0;
            if WinHttpReadData(
                hreq,
                chunk.as_mut_ptr() as *mut c_void,
                to_read as DWORD,
                &mut read,
            ) == 0
                || read == 0
            {
                break;
            }
            raw_bytes.extend_from_slice(&chunk[..read as usize]);
        }

        // _req_guard, _connect_guard, _session_guard drop automatically in LIFO order.

        Ok(HttpResponse {
            status,
            body: String::from_utf8_lossy(&raw_bytes).to_string(),
            rate_limit_policy,
            rate_limit_rules,
            rate_limit_limits,
            rate_limit_state,
            retry_after_secs,
        })
    }
}

#[cfg(target_os = "linux")]
pub fn https_request(
    method: &str,
    host: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&str>,
) -> Result<HttpResponse, String> {
    crate::backend_linux::linux_https_request(method, host, path, extra_headers, body)
}

#[cfg(target_os = "macos")]
pub fn https_request(
    method: &str,
    host: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&str>,
) -> Result<HttpResponse, String> {
    crate::backend_macos::macos_https_request(method, host, path, extra_headers, body)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub fn https_request(
    _method: &str,
    _host: &str,
    _path: &str,
    _extra_headers: &[(&str, &str)],
    _body: Option<&str>,
) -> Result<HttpResponse, String> {
    Err("Native HTTPS client unsupported on this target OS".into())
}

/// Detects whether an HTTP response body is an HTML interstitial (e.g. Cloudflare challenge)
/// rather than a JSON API payload.
pub fn looks_like_html_interstitial(body: &str) -> bool {
    let t = body.trim_start();
    t.starts_with('<')
        || t.contains("Just a moment...")
        || t.contains("cf-browser-verification")
        || t.contains("Checking your browser")
}

/// Maximum permitted HTTP response body size (1 MiB safety cap).
pub const MAX_HTTP_RESPONSE_BYTES: usize = 1_048_576;

/// Formats the HTTP header block for a JSON request cleanly, stripping any CRLF/NUL/colon injection attempts.
pub fn format_request_headers(extra_headers: &[(&str, &str)], has_body: bool) -> String {
    let mut hdr_block = String::from("Accept: application/json\r\n");
    if has_body {
        hdr_block.push_str("Content-Type: application/json\r\n");
    }
    for (k, v) in extra_headers {
        if k.is_empty()
            || k.chars().any(|c| c == '\r' || c == '\n' || c == '\0' || c == ':')
            || v.chars().any(|c| c == '\r' || c == '\n' || c == '\0')
        {
            continue;
        }
        hdr_block.push_str(k);
        hdr_block.push_str(": ");
        hdr_block.push_str(v);
        hdr_block.push_str("\r\n");
    }
    hdr_block
}

/// Parses `curl -i -w "\n__VS_STATUS__:%{http_code}"` output on macOS/Linux, extracting
/// HTTP status, body, and GGG Trade2 `X-Rate-Limit-*` / `Retry-After` headers.
#[cfg(any(not(target_os = "windows"), test))]
pub fn parse_curl_response_with_headers(raw: &str, ok_status: bool) -> HttpResponse {
    let (payload, status) = if let Some(idx) = raw.rfind("\n__VS_STATUS__:") {
        let code = raw[idx + "\n__VS_STATUS__:".len()..].trim().parse::<u32>().unwrap_or(0);
        (&raw[..idx], code)
    } else {
        (raw, if ok_status { 200 } else { 0 })
    };

    // Strip any intermediate HTTP/1.1 100 Continue or proxy CONNECT header blocks
    let mut header_block = "";
    let mut rest = payload;
    while rest.starts_with("HTTP/") {
        if let Some(sep) = rest.find("\r\n\r\n") {
            header_block = &rest[..sep];
            rest = &rest[sep + 4..];
        } else if let Some(sep) = rest.find("\n\n") {
            header_block = &rest[..sep];
            rest = &rest[sep + 2..];
        } else {
            break;
        }
    }

    let mut rate_limit_policy = None;
    let mut rate_limit_rules = None;
    let mut rate_limit_limits = None;
    let mut rate_limit_state = None;
    let mut retry_after_secs = None;

    for line in header_block.lines() {
        let Some((k, v)) = line.split_once(':') else { continue };
        let klow = k.trim().to_ascii_lowercase();
        let val = v.trim();
        if val.is_empty() {
            continue;
        }
        match klow.as_str() {
            "x-rate-limit-policy" => rate_limit_policy = Some(val.to_string()),
            "x-rate-limit-rules" => rate_limit_rules = Some(val.to_string()),
            "x-rate-limit-ip" | "x-rate-limit-account" => {
                if rate_limit_limits.is_none() || klow == "x-rate-limit-ip" {
                    rate_limit_limits = Some(val.to_string());
                }
            }
            "x-rate-limit-ip-state" | "x-rate-limit-account-state" => {
                if rate_limit_state.is_none() || klow == "x-rate-limit-ip-state" {
                    rate_limit_state = Some(val.to_string());
                }
            }
            "retry-after" => retry_after_secs = val.parse::<u64>().ok(),
            _ => {}
        }
    }

    HttpResponse {
        status,
        body: rest.to_string(),
        rate_limit_policy,
        rate_limit_rules,
        rate_limit_limits,
        rate_limit_state,
        retry_after_secs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_looks_like_html_interstitial_detects_cloudflare() {
        assert!(looks_like_html_interstitial("<!DOCTYPE html><html><title>Just a moment...</title></html>"));
        assert!(looks_like_html_interstitial("   <html><body>cf-browser-verification</body></html>"));
        assert!(!looks_like_html_interstitial(r#"{"id":"abc","result":["1","2"],"total":2}"#));
        assert!(!looks_like_html_interstitial("[]"));
    }

    #[test]
    fn test_format_request_headers_get_and_post() {
        let get_h = format_request_headers(&[("Cookie", "POESESSID=abc")], false);
        assert!(get_h.contains("Accept: application/json\r\n"));
        assert!(!get_h.contains("Content-Type:"));
        assert!(get_h.contains("Cookie: POESESSID=abc\r\n"));

        let post_h = format_request_headers(&[], true);
        assert!(post_h.contains("Content-Type: application/json\r\n"));

        let injected = format_request_headers(&[("X-Evil\r\nInjected", "1"), ("X-Val", "ok\r\nB: 2"), ("X-Safe", "yes")], false);
        assert!(!injected.contains("Injected"));
        assert!(!injected.contains("B: 2"));
        assert!(injected.contains("X-Safe: yes\r\n"));
    }

    #[test]
    fn test_parse_curl_response_with_rate_limit_headers() {
        let raw = "HTTP/1.1 100 Continue\r\n\r\nHTTP/2 429\r\nx-rate-limit-policy: trade-search-request-limit\r\nX-Rate-Limit-Rules: Ip\r\nX-Rate-Limit-Ip: 5:10:60\r\nX-Rate-Limit-Ip-State: 5:10:60\r\nRetry-After: 45\r\n\r\n{\"error\":\"rate limited\"}\n__VS_STATUS__:429";
        let resp = parse_curl_response_with_headers(raw, true);
        assert_eq!(resp.status, 429);
        assert_eq!(resp.body, "{\"error\":\"rate limited\"}");
        assert_eq!(resp.rate_limit_policy.as_deref(), Some("trade-search-request-limit"));
        assert_eq!(resp.rate_limit_rules.as_deref(), Some("Ip"));
        assert_eq!(resp.rate_limit_limits.as_deref(), Some("5:10:60"));
        assert_eq!(resp.rate_limit_state.as_deref(), Some("5:10:60"));
        assert_eq!(resp.retry_after_secs, Some(45));
    }
}
