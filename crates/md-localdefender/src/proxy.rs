//! The Tier 0 explicit HTTP proxy (R4, R21, REQ-PRV-02; assumption A-8: the
//! collection path is an explicit CONNECT proxy, G3 open).
//!
//! * `CONNECT host:port` → policy check → TCP to the destination → bytes
//!   spliced both ways. The tunnelled bytes are never read, parsed or stored
//!   beyond their count; there is no SNI parsing in Phase 1 (R4: never TLS
//!   interception).
//! * Absolute-form plain HTTP (`GET http://host/...`) → the request is
//!   forwarded to the origin and the response bytes relayed. Only host and
//!   port are recorded — never the path, query, headers or body (R21).
//! * R8: with `MD_EGRESS_DEFAULT=deny` a class whose `egress` gate is off
//!   gets `403` and an `egress.refused` audit event, and NO OreCart row.
//! * R41 / R48: a row is written only when the class's `capture` gate is
//!   on; otherwise the connection is tunnelled and nothing is recorded.
//! * R116 / A-14 (R85 spirit): with `MD_PROXY_AUTH` set, every request must
//!   carry `Proxy-Authorization: Basic base64(username:password)`; otherwise
//!   `407 Proxy Authentication Required` with
//!   `Proxy-Authenticate: Basic realm="MineDefender"` and **nothing** is
//!   recorded — no class, no notice, no audit event, no OreCart row — so a
//!   stranger on the internet cannot pollute the switchboard. The compare
//!   is constant-time; the header is never logged.
//! * R81 / R116: a box awaiting its migration bundle answers 503.
//!
//! Nothing in this module logs a target, a header, a credential or a
//! payload byte; the only values that reach a log line are the class, the
//! protocol and byte counts.

use crate::config::ProxyCredentials;
use crate::state::{AppError, AppState};
use base64::engine::general_purpose::STANDARD_PAD_INDIFFERENT as B64_ANY_PAD;
use base64::Engine as _;
use md_core::audit::EventType;
use md_core::orecart::{ConnectionMetadata, Protocol, SCHEMA_VERSION};
use md_core::time::now_rfc3339;
use serde_json::json;
use std::time::Duration;

/// The `Proxy-Authenticate` challenge sent with every 407 (A-14).
pub const PROXY_AUTHENTICATE: &str = "Basic realm=\"MineDefender\"";
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Largest request head (request line + headers) accepted.
pub const MAX_HEAD_BYTES: usize = 64 * 1024;
/// Time allowed for the client to send the head.
pub const HEAD_TIMEOUT: Duration = Duration::from_secs(30);
/// Time allowed for the TCP connect to the destination.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Typed proxy errors; each maps to the status sent back to the client.
#[derive(Debug, thiserror::Error)]
pub enum ProxyError {
    /// Head too large, not HTTP, or a bad target → 400.
    #[error("bad request: {0}")]
    BadRequest(&'static str),
    /// Only CONNECT and absolute-form HTTP are served → 400.
    #[error("not a proxy request (use CONNECT or an absolute-form URL)")]
    NotProxyRequest,
    /// R8: egress off for the class → 403.
    #[error("egress is off for class {class} (R8)")]
    EgressRefused {
        /// The class.
        class: String,
    },
    /// A-14: `MD_PROXY_AUTH` is set and the request carried no matching
    /// `Proxy-Authorization` → 407, nothing recorded.
    #[error("proxy authentication required (A-14)")]
    ProxyAuthRequired,
    /// R81: the box has no identity yet (awaiting its migration bundle) → 503.
    #[error("box awaiting its migration import (R81)")]
    AwaitingImport,
    /// Destination unreachable → 502.
    #[error("cannot reach the destination")]
    Upstream,
    /// Client went away or timed out → nothing to send.
    #[error("client: {0}")]
    Client(String),
    /// Storage failure after the connection → logged only.
    #[error(transparent)]
    Internal(#[from] AppError),
}

/// The parsed request head: only what routing needs. Dropped at the end of
/// the connection; never stored or logged.
#[derive(Debug)]
pub struct RequestHead {
    /// `CONNECT`, `GET`, …
    pub method: String,
    /// `host:port` for CONNECT or the absolute URL.
    pub target: String,
    /// `HTTP/1.1`.
    pub version: String,
    /// Raw header lines (without the terminating CRLF).
    pub header_lines: Vec<String>,
}

/// Parse the request line and header lines of a head (without the final
/// empty line).
pub fn parse_head(head: &[u8]) -> Result<RequestHead, ProxyError> {
    let text = std::str::from_utf8(head).map_err(|_| ProxyError::BadRequest("head is not UTF-8"))?;
    let mut lines = text.split("\r\n");
    let request_line = lines.next().ok_or(ProxyError::BadRequest("empty request"))?;
    let mut parts = request_line.split(' ').filter(|p| !p.is_empty());
    let method = parts.next().ok_or(ProxyError::BadRequest("no method"))?.to_string();
    let target = parts.next().ok_or(ProxyError::BadRequest("no target"))?.to_string();
    let version = parts.next().unwrap_or("HTTP/1.0").to_string();
    if !version.starts_with("HTTP/1.") {
        return Err(ProxyError::BadRequest("unsupported HTTP version"));
    }
    let header_lines = lines.filter(|l| !l.is_empty()).map(str::to_string).collect();
    Ok(RequestHead { method, target, version, header_lines })
}

/// Length-independent-timing comparison (no early exit on the first
/// mismatching byte).
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// A-14: true when the head carries `Proxy-Authorization: Basic <base64>`
/// whose decoded `username:password` equals `expected` (constant-time; the
/// header value is decoded and compared, never stored or logged). Any
/// missing, non-Basic or undecodable header is simply "not matching".
pub fn proxy_auth_matches(head: &RequestHead, expected: &ProxyCredentials) -> bool {
    let presented = head.header_lines.iter().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if !name.trim().eq_ignore_ascii_case("proxy-authorization") {
            return None;
        }
        let value = value.trim();
        let (scheme, credentials) = value.split_once(|c: char| c.is_ascii_whitespace())?;
        if !scheme.eq_ignore_ascii_case("basic") {
            return None;
        }
        B64_ANY_PAD.decode(credentials.trim()).ok()
    });
    match presented {
        Some(bytes) => constant_time_eq(&bytes, expected.userpass().as_bytes()),
        None => false,
    }
}

/// Split `host[:port]` (IPv6 in brackets) into a lowercase host and a port.
pub fn parse_authority(s: &str, default_port: u16) -> Result<(String, u16), ProxyError> {
    let s = s.trim();
    if s.is_empty() {
        return Err(ProxyError::BadRequest("empty host"));
    }
    let (host, port) = if let Some(rest) = s.strip_prefix('[') {
        let end = rest.find(']').ok_or(ProxyError::BadRequest("unterminated IPv6 literal"))?;
        let host = &rest[..end];
        let after = &rest[end + 1..];
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse::<u16>().map_err(|_| ProxyError::BadRequest("bad port"))?,
            None if after.is_empty() => default_port,
            None => return Err(ProxyError::BadRequest("bad authority")),
        };
        (host.to_string(), port)
    } else {
        match s.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h.to_string(), p.parse::<u16>().map_err(|_| ProxyError::BadRequest("bad port"))?),
            Some(_) => return Err(ProxyError::BadRequest("IPv6 literals need brackets")),
            None => (s.to_string(), default_port),
        }
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.len() > 253 || host.chars().any(|c| c.is_whitespace() || c == '/' || c == '@') {
        return Err(ProxyError::BadRequest("bad host"));
    }
    Ok((host, port))
}

/// Split an absolute-form `http://host[:port]/path?query` target into
/// `(host, port, path-and-query)`. The path is used only to forward the
/// request; it is never recorded.
pub fn parse_absolute_http(target: &str) -> Result<(String, u16, String), ProxyError> {
    let rest = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("HTTP://"))
        .ok_or(ProxyError::NotProxyRequest)?;
    let split = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(split);
    let authority = authority.rsplit_once('@').map(|(_, a)| a).unwrap_or(authority);
    let (host, port) = parse_authority(authority, 80)?;
    let path = if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('?') {
        format!("/{path}")
    } else {
        path.to_string()
    };
    Ok((host, port, path))
}

/// Read the request head from the client: returns the head bytes (ending
/// just before the blank line) and any bytes received after it.
async fn read_head(stream: &mut TcpStream) -> Result<(Vec<u8>, Vec<u8>), ProxyError> {
    let mut buf: Vec<u8> = Vec::with_capacity(1024);
    let mut chunk = [0u8; 4096];
    loop {
        if let Some(pos) = find_crlfcrlf(&buf) {
            let rest = buf.split_off(pos + 4);
            buf.truncate(pos);
            return Ok((buf, rest));
        }
        if buf.len() >= MAX_HEAD_BYTES {
            return Err(ProxyError::BadRequest("request head too large"));
        }
        let n = tokio::time::timeout(HEAD_TIMEOUT, stream.read(&mut chunk))
            .await
            .map_err(|_| ProxyError::Client("timeout reading the request head".into()))?
            .map_err(|e| ProxyError::Client(e.to_string()))?;
        if n == 0 {
            return Err(ProxyError::Client("closed before sending a request".into()));
        }
        buf.extend_from_slice(&chunk[..n]);
    }
}

fn find_crlfcrlf(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

/// Pump bytes from `r` to `w` until EOF or error; returns the byte count.
/// The buffer is moved, never inspected (R4).
async fn pump<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(mut r: R, mut w: W) -> u64 {
    let mut buf = vec![0u8; 16 * 1024];
    let mut total = 0u64;
    loop {
        match r.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if w.write_all(&buf[..n]).await.is_err() {
                    break;
                }
                total += n as u64;
            }
        }
    }
    let _ = w.shutdown().await;
    total
}

/// Splice `client` and `upstream` both ways after sending `initial_up` to
/// the upstream; returns `(bytes_up, bytes_down)`.
async fn relay(client: TcpStream, mut upstream: TcpStream, initial_up: &[u8]) -> (u64, u64) {
    let mut up = 0u64;
    if !initial_up.is_empty() {
        if upstream.write_all(initial_up).await.is_err() {
            return (0, 0);
        }
        up += initial_up.len() as u64;
    }
    let (cr, cw) = client.into_split();
    let (ur, uw) = upstream.into_split();
    let (a, b) = tokio::join!(pump(cr, uw), pump(ur, cw));
    (up + a, b)
}

async fn write_response(stream: &mut TcpStream, status: u16, reason: &str, body: &str) {
    write_response_with(stream, status, reason, "", body).await;
}

/// Like [`write_response`] with extra header lines (each ending in CRLF).
async fn write_response_with(stream: &mut TcpStream, status: u16, reason: &str, extra_headers: &str, body: &str) {
    let text = format!(
        "HTTP/1.1 {status} {reason}\r\n{extra_headers}Content-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nProxy-Agent: md-localdefender\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(text.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// Serve the proxy on `listener` forever.
pub async fn run_proxy(state: AppState, listener: TcpListener) -> anyhow::Result<()> {
    tracing::info!(addr = %listener.local_addr()?, "proxy listening");
    loop {
        let (stream, _peer) = listener.accept().await?;
        let st = state.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(st, stream).await {
                match e {
                    ProxyError::Client(_) | ProxyError::EgressRefused { .. } | ProxyError::ProxyAuthRequired | ProxyError::AwaitingImport => {
                        tracing::debug!(error = %e, "proxy connection ended")
                    }
                    other => tracing::warn!(error = %other, "proxy connection failed"),
                }
            }
        });
    }
}

/// Handle one client connection.
pub async fn handle_connection(state: AppState, mut client: TcpStream) -> Result<(), ProxyError> {
    let ts_start = now_rfc3339();
    let (head_bytes, rest) = match read_head(&mut client).await {
        Ok(v) => v,
        Err(ProxyError::BadRequest(msg)) => {
            write_response(&mut client, 400, "Bad Request", msg).await;
            return Err(ProxyError::BadRequest(msg));
        }
        Err(e) => return Err(e),
    };
    let head = match parse_head(&head_bytes) {
        Ok(h) => h,
        Err(e) => {
            write_response(&mut client, 400, "Bad Request", "malformed request").await;
            return Err(e);
        }
    };
    drop(head_bytes);

    // A-14 (R116): credentials first, before anything is classified or
    // recorded — an unauthenticated stranger leaves no trace on the box.
    if let Some(expected) = &state.cfg().proxy_auth {
        if !proxy_auth_matches(&head, expected) {
            write_response_with(
                &mut client,
                407,
                "Proxy Authentication Required",
                &format!("Proxy-Authenticate: {PROXY_AUTHENTICATE}\r\n"),
                "MineDefender: this proxy needs your credentials (Proxy-Authorization: Basic).\n",
            )
            .await;
            return Err(ProxyError::ProxyAuthRequired);
        }
    }
    // R81 (R116): a fresh LocalDefender serves nothing until the migration
    // bundle is imported; there is no identity to record anything under.
    if state.awaiting_import() {
        write_response(&mut client, 503, "Service Unavailable", "MineDefender: this box awaits its migration import (R81); import the bundle on the management API first.\n").await;
        return Err(ProxyError::AwaitingImport);
    }

    let (host, port, protocol, forward_head) = if head.method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = match parse_authority(&head.target, 443) {
            Ok(v) => v,
            Err(e) => {
                write_response(&mut client, 400, "Bad Request", "bad CONNECT target").await;
                return Err(e);
            }
        };
        (host, port, Protocol::Connect, None)
    } else {
        let (host, port, path) = match parse_absolute_http(&head.target) {
            Ok(v) => v,
            Err(e) => {
                write_response(&mut client, 400, "Bad Request", "this is a proxy: send CONNECT host:port or an absolute http:// URL").await;
                return Err(e);
            }
        };
        let mut out = format!("{} {} {}\r\n", head.method, path, head.version);
        for line in &head.header_lines {
            let name = line.split(':').next().unwrap_or("").trim().to_ascii_lowercase();
            if matches!(name.as_str(), "proxy-connection" | "proxy-authorization" | "connection" | "keep-alive") {
                continue;
            }
            out.push_str(line);
            out.push_str("\r\n");
        }
        out.push_str("Connection: close\r\n\r\n");
        (host, port, Protocol::Http, Some(out.into_bytes()))
    };
    drop(head);

    // Policy (R8, R41): classify, create the class on first sight, read the gates.
    let policy = state.observe_host(&host)?;
    if !policy.switches.egress {
        state.append_audit(
            EventType::EgressRefused,
            json!({ "class": policy.class, "category": policy.category, "protocol": protocol.as_str() }),
        )?;
        state.record_refusal(&policy.class);
        let body = format!(
            "MineDefender: egress is off for connection class \"{}\" (R8 default-deny). Enable it on the switchboard or act on its notice.\n",
            policy.class
        );
        write_response(&mut client, 403, "Forbidden", &body).await;
        return Err(ProxyError::EgressRefused { class: policy.class });
    }

    // The socket dialled is `host:port` unless the acceptance hook
    // (`AppState::add_dial_override`) maps it elsewhere; the row below keeps
    // what the client named (R21).
    let dial = state.dial_target(&host, port);
    let upstream = match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(dial.as_str())).await {
        Ok(Ok(s)) => s,
        _ => {
            write_response(&mut client, 502, "Bad Gateway", "MineDefender: the destination could not be reached.\n").await;
            tracing::debug!(class = %policy.class, protocol = protocol.as_str(), "upstream connect failed");
            return Err(ProxyError::Upstream);
        }
    };

    let (bytes_up, bytes_down) = match forward_head {
        None => {
            if client.write_all(b"HTTP/1.1 200 Connection Established\r\nProxy-Agent: md-localdefender\r\n\r\n").await.is_err() {
                return Err(ProxyError::Client("closed before the tunnel opened".into()));
            }
            relay(client, upstream, &rest).await
        }
        Some(mut fwd) => {
            fwd.extend_from_slice(&rest);
            relay(client, upstream, &fwd).await
        }
    };
    let ts_end = now_rfc3339();

    if policy.switches.capture {
        let row = ConnectionMetadata {
            ts_start,
            ts_end,
            dst_host: host,
            dst_port: port,
            bytes_up,
            bytes_down,
            protocol,
            class: policy.class.clone(),
            schema_version: SCHEMA_VERSION,
        };
        state.record_connection(&row)?;
        tracing::debug!(class = %policy.class, protocol = protocol.as_str(), bytes_up, bytes_down, "connection recorded");
    } else {
        tracing::debug!(class = %policy.class, protocol = protocol.as_str(), "connection tunnelled; capture off, nothing recorded (R41)");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_line_and_headers_parse() {
        let h = parse_head(b"CONNECT echo.test:9000 HTTP/1.1\r\nHost: echo.test:9000\r\nProxy-Connection: keep-alive").expect("parse");
        assert_eq!(h.method, "CONNECT");
        assert_eq!(h.target, "echo.test:9000");
        assert_eq!(h.version, "HTTP/1.1");
        assert_eq!(h.header_lines.len(), 2);
        assert!(parse_head(b"").is_err());
        assert!(parse_head(b"GET / SPDY/3").is_err());
    }

    #[test]
    fn authority_parses_hosts_ports_and_ipv6() {
        assert_eq!(parse_authority("Echo.Test:9000", 443).expect("ok"), ("echo.test".into(), 9000));
        assert_eq!(parse_authority("example.com", 443).expect("ok"), ("example.com".into(), 443));
        assert_eq!(parse_authority("[::1]:8080", 80).expect("ok"), ("::1".into(), 8080));
        assert_eq!(parse_authority("[::1]", 80).expect("ok"), ("::1".into(), 80));
        assert!(parse_authority("", 80).is_err());
        assert!(parse_authority("host:notaport", 80).is_err());
        assert!(parse_authority("::1:80", 80).is_err());
        assert!(parse_authority("bad host", 80).is_err());
    }

    #[test]
    fn proxy_authorization_basic_is_matched_in_constant_time_and_tolerantly_parsed() {
        let expected: ProxyCredentials = "md-1a2b3c4d:s3cret-pass".parse().expect("creds");
        let good = base64::engine::general_purpose::STANDARD.encode(b"md-1a2b3c4d:s3cret-pass");
        let head = |lines: &[&str]| RequestHead {
            method: "CONNECT".into(),
            target: "echo.test:9000".into(),
            version: "HTTP/1.1".into(),
            header_lines: lines.iter().map(|s| s.to_string()).collect(),
        };
        assert!(proxy_auth_matches(&head(&[&format!("Proxy-Authorization: Basic {good}")]), &expected));
        assert!(proxy_auth_matches(&head(&["Host: x", &format!("proxy-authorization:   basic  {good} ")]), &expected), "case and whitespace tolerant");
        let unpadded = good.trim_end_matches('=');
        assert!(proxy_auth_matches(&head(&[&format!("Proxy-Authorization: Basic {unpadded}")]), &expected), "padding indifferent");
        assert!(!proxy_auth_matches(&head(&[]), &expected), "no header");
        assert!(!proxy_auth_matches(&head(&[&format!("Authorization: Basic {good}")]), &expected), "wrong header name");
        let wrong = base64::engine::general_purpose::STANDARD.encode(b"md-1a2b3c4d:wrong");
        assert!(!proxy_auth_matches(&head(&[&format!("Proxy-Authorization: Basic {wrong}")]), &expected));
        let other_user = base64::engine::general_purpose::STANDARD.encode(b"someone:s3cret-pass");
        assert!(!proxy_auth_matches(&head(&[&format!("Proxy-Authorization: Basic {other_user}")]), &expected));
        assert!(!proxy_auth_matches(&head(&[&format!("Proxy-Authorization: Bearer {good}")]), &expected), "only Basic");
        assert!(!proxy_auth_matches(&head(&["Proxy-Authorization: Basic !!not-base64!!"]), &expected));
        assert!(!proxy_auth_matches(&head(&["Proxy-Authorization: Basic"]), &expected));
        assert!(constant_time_eq(b"abc", b"abc") && !constant_time_eq(b"abc", b"abd") && !constant_time_eq(b"ab", b"abc"));
    }

    #[test]
    fn absolute_form_yields_host_port_and_path_only() {
        let (h, p, path) = parse_absolute_http("http://echo.test:9000/private/SECRET?token=SECRET").expect("ok");
        assert_eq!((h.as_str(), p), ("echo.test", 9000));
        assert_eq!(path, "/private/SECRET?token=SECRET");
        assert_eq!(parse_absolute_http("http://example.com").expect("ok"), ("example.com".into(), 80, "/".into()));
        assert_eq!(parse_absolute_http("http://example.com?x=1").expect("ok").2, "/?x=1");
        assert!(matches!(parse_absolute_http("/index.html"), Err(ProxyError::NotProxyRequest)));
        assert!(matches!(parse_absolute_http("https://example.com/"), Err(ProxyError::NotProxyRequest)));
    }
}
