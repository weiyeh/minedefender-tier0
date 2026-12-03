//! The local plain-HTTP origin the proxy scenarios tunnel to (R4, R21: the
//! secret it echoes must never land in any store or log) and raw clients
//! for `CONNECT host:port` through the box's proxy.

use anyhow::{Context, Result};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// Smallest origin response body (so byte counters are clearly non-zero).
pub const MIN_BODY_BYTES: usize = 1024;

/// A tiny plain-HTTP origin on `127.0.0.1:0`: reads one request head,
/// answers `200` with a body that echoes everything it received (so a
/// secret sent through the tunnel travels end to end), drains the rest of
/// the connection and closes.
pub struct Origin {
    /// Where it listens.
    pub addr: SocketAddr,
    task: JoinHandle<()>,
}

impl Origin {
    /// Bind and serve until dropped.
    pub async fn start() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await.context("bind origin")?;
        let addr = listener.local_addr()?;
        let task = tokio::spawn(async move {
            loop {
                let Ok((stream, _)) = listener.accept().await else { break };
                tokio::spawn(serve_one(stream));
            }
        });
        Ok(Self { addr, task })
    }

    /// Stop serving.
    pub fn abort(&self) {
        self.task.abort();
    }
}

impl Drop for Origin {
    fn drop(&mut self) {
        self.abort();
    }
}

async fn serve_one(mut s: TcpStream) {
    let mut got = Vec::new();
    let mut buf = vec![0u8; 8192];
    loop {
        match tokio::time::timeout(Duration::from_millis(500), s.read(&mut buf)).await {
            Ok(Ok(n)) if n > 0 => {
                got.extend_from_slice(&buf[..n]);
                if crate::bytes_contain(&got, b"\r\n\r\n") {
                    break;
                }
            }
            _ => break,
        }
    }
    let mut body = format!("origin saw {} bytes; echo: {}", got.len(), String::from_utf8_lossy(&got));
    while body.len() < MIN_BODY_BYTES {
        body.push('.');
    }
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = s.write_all(resp.as_bytes()).await;
    // Drain until the peer closes so the close is a FIN, never a RST with
    // unread bytes (which could truncate what the proxy relays back).
    let mut sink = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(2), s.read_to_end(&mut sink)).await;
    let _ = s.shutdown().await;
}

/// `CONNECT target` through the proxy; on `200` send `payload`, half-close
/// and read until EOF. Returns the status the proxy answered the CONNECT
/// with and whatever came back afterwards.
pub async fn connect_through(proxy: SocketAddr, target: &str, payload: &[u8]) -> Result<(u16, Vec<u8>)> {
    connect_through_with_headers(proxy, target, &[], payload).await
}

/// `Proxy-Authorization: Basic base64(username:password)` for `userpass`
/// (RFC 7617; A-14).
pub fn proxy_authorization(userpass: &str) -> (String, String) {
    use base64::Engine as _;
    ("Proxy-Authorization".to_string(), format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(userpass.as_bytes())))
}

/// [`connect_through`] with extra request headers on the CONNECT (the
/// per-customer proxy credentials of A-14).
pub async fn connect_through_with_headers(proxy: SocketAddr, target: &str, headers: &[(String, String)], payload: &[u8]) -> Result<(u16, Vec<u8>)> {
    let (status, _head, rest) = connect_through_full(proxy, target, headers, payload).await?;
    Ok((status, rest))
}

/// [`connect_through_with_headers`] that also returns the proxy's response
/// head (status line and headers), for the `Proxy-Authenticate` challenge
/// of a 407 (A-14).
pub async fn connect_through_full(proxy: SocketAddr, target: &str, headers: &[(String, String)], payload: &[u8]) -> Result<(u16, Vec<u8>, Vec<u8>)> {
    let mut s = TcpStream::connect(proxy).await.context("connect to the proxy")?;
    let mut head = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    s.write_all(head.as_bytes()).await?;
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    loop {
        let n = tokio::time::timeout(Duration::from_secs(10), s.read(&mut b)).await.context("CONNECT response timed out")??;
        if n == 0 {
            break;
        }
        head.push(b[0]);
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let status = parse_status(&head);
    if status != 200 {
        let mut rest = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut rest)).await;
        return Ok((status, head, rest));
    }
    s.write_all(payload).await?;
    let _ = s.shutdown().await;
    let mut out = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut out)).await;
    drop(s);
    Ok((status, head, out))
}

/// The status code of an HTTP response (0 when unparsable).
pub fn parse_status(resp: &[u8]) -> u16 {
    String::from_utf8_lossy(resp).split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0)
}

/// A plain-HTTP request carrying `secret` in its path, query and a header,
/// padded with dots to `len` bytes: what a client would send inside a tunnel.
pub fn tunnel_payload(secret: &str, len: usize) -> Vec<u8> {
    let mut p = format!("GET /private/{secret}?token={secret} HTTP/1.0\r\nHost: origin\r\nX-Secret: {secret}\r\n\r\n").into_bytes();
    while p.len() < len {
        p.push(b'.');
    }
    p
}

/// A minimal request inside a tunnel (no secret), enough for the origin to answer.
pub fn plain_payload(host: &str) -> Vec<u8> {
    format!("GET / HTTP/1.0\r\nHost: {host}\r\n\r\n").into_bytes()
}
