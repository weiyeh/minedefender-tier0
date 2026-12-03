//! Proxy steps (R4, R21, REQ-PRV-02): CONNECT tunnels and absolute-form
//! requests through the box, the OreCart rows they yield (I1, C01) and the
//! "never anywhere" checks on the secret carried through the tunnel.

use super::{list, W};
use anyhow::{anyhow, ensure, Result};
use base64::Engine as _;
use md_acceptance::proxy_client::{connect_through_full, plain_payload, proxy_authorization, tunnel_payload};
use md_acceptance::{bytes_contain, Deadline};
use std::net::SocketAddr;
use std::time::Duration;

/// A tunnel's row is written when the connection ends; give the proxy task
/// a moment after the client side closed.
pub const SETTLE: Duration = Duration::from_millis(250);

/// One CONNECT through `proxy` with `headers`, recorded as the last proxy
/// exchange (status, response head, relayed body).
pub async fn connect_to(w: &mut W, proxy: SocketAddr, target: &str, headers: &[(String, String)], payload: Vec<u8>) -> Result<()> {
    let (status, head, body) = connect_through_full(proxy, target, headers, &payload).await?;
    w.last_proxy_status = status;
    w.last_proxy_head = head;
    w.last_proxy_body = body;
    if status == 200 {
        tokio::time::sleep(SETTLE).await;
    }
    Ok(())
}

async fn connect(w: &mut W, target: &str, payload: Vec<u8>) -> Result<()> {
    let proxy = w.ldef()?.proxy_addr;
    connect_to(w, proxy, target, &[], payload).await
}

/// The host of `host:port`.
pub fn host_of(target: &str) -> String {
    target.rsplit_once(':').map(|(h, _)| h).unwrap_or(target).to_string()
}

/// `base64(username:password)`, what travels in `Proxy-Authorization: Basic`.
fn basic_credential(userpass: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(userpass.as_bytes())
}

any_step!(r#"^a client sends "CONNECT ([^"]+)" through the proxy$"# =>
    async fn client_connects(w: &mut W, target: String) -> Result<()> {
        let host = host_of(&target);
        connect(w, &target, plain_payload(&host)).await
    });

any_step!(r#"^a client sends "CONNECT ([^"]+)" through the proxy with proxy credentials "([^"]+)"$"# =>
    /// A-14 / R116: `Proxy-Authorization: Basic base64(username:password)` on the CONNECT.
    async fn client_connects_with_credentials(w: &mut W, target: String, userpass: String) -> Result<()> {
        let proxy = w.ldef()?.proxy_addr;
        let host = host_of(&target);
        connect_to(w, proxy, &target, &[proxy_authorization(&userpass)], plain_payload(&host)).await
    });

any_step!(r#"^a client sends "GET ([^"]+)" through the proxy with proxy credentials "([^"]+)"$"# =>
    /// A-14: absolute-form HTTP with the credentials on the proxy.
    async fn client_gets_with_credentials(w: &mut W, url: String, userpass: String) -> Result<()> {
        let proxy = w.ldef()?.proxy_addr;
        let (user, pass) = userpass.split_once(':').ok_or_else(|| anyhow!("credentials {userpass:?} are not `username:password`"))?;
        let (user, pass) = (user.to_string(), pass.to_string());
        let client = md_acceptance::offload(move || {
            Ok(reqwest::Client::builder()
                .no_proxy()
                .proxy(reqwest::Proxy::http(format!("http://{proxy}"))?.basic_auth(&user, &pass))
                .timeout(Duration::from_secs(15))
                .build()?)
        })
        .await?;
        let resp = client.get(&url).send().await?;
        w.last_proxy_status = resp.status().as_u16();
        w.last_proxy_body = resp.bytes().await.map(|b| b.to_vec()).unwrap_or_default();
        tokio::time::sleep(SETTLE).await;
        Ok(())
    });

any_step!(r#"^the proxy response carries a Basic challenge for realm "([^"]+)"$"# =>
    /// A-14: `Proxy-Authenticate: Basic realm="MineDefender"` on every 407.
    async fn proxy_challenge(w: &mut W, realm: String) -> Result<()> {
        let head = String::from_utf8_lossy(&w.last_proxy_head).to_ascii_lowercase();
        let want = format!("proxy-authenticate: basic realm=\"{}\"", realm.to_ascii_lowercase());
        ensure!(head.contains(&want), "the proxy's response head carries no {want:?}: {head}");
        Ok(())
    });

any_step!(r#"^no notice is pending on the box$"# =>
    /// R41 / A-14: an unauthenticated stranger raises nothing.
    async fn no_notice_pending(w: &mut W) -> Result<()> {
        tokio::time::sleep(SETTLE).await;
        let notices = w.ldef()?.state.notices();
        ensure!(notices.is_empty(), "notices are pending: {:?}", notices.iter().map(|n| n.class.clone()).collect::<Vec<_>>());
        Ok(())
    });

any_step!(r#"^the Basic credential for "([^"]+)" does not appear in "([^"]+)"$"# =>
    /// R4 / hard rule 4: not even the base64 form of the credentials lands in a store.
    async fn basic_credential_not_in_db(w: &mut W, userpass: String, file: String) -> Result<()> {
        let needle = basic_credential(&userpass);
        let dir = w.ldef()?.cfg.data_dir().to_path_buf();
        let mut checked = 0;
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let path = dir.join(format!("{file}{suffix}"));
            if let Ok(bytes) = std::fs::read(&path) {
                checked += 1;
                ensure!(!bytes_contain(&bytes, needle.as_bytes()), "{} contains the Basic credential", path.display());
            }
        }
        ensure!(checked > 0, "{} does not exist", dir.join(&file).display());
        Ok(())
    });

any_step!(r#"^the Basic credential for "([^"]+)" does not appear in the captured localdefender log$"# =>
    async fn basic_credential_not_in_log(_w: &mut W, userpass: String) -> Result<()> {
        let needle = basic_credential(&userpass);
        ensure!(!md_acceptance::log::contains(&needle), "the captured log contains the Basic credential");
        Ok(())
    });

any_step!(r#"^a client sends "CONNECT ([^"]+)" through the proxy and exchanges (\d+) bytes containing the secret "([^"]+)"$"# =>
    /// R4: the tunnelled bytes carry a secret the box must never keep.
    async fn client_connects_with_secret(w: &mut W, target: String, bytes: usize, secret: String) -> Result<()> {
        connect(w, &target, tunnel_payload(&secret, bytes)).await
    });

any_step!(r#"^a client sends "GET ([^"]+)" through the proxy with header "([^"]+)"$"# =>
    /// R21: absolute-form HTTP; path, query and headers are forwarded, never recorded.
    async fn client_gets_through_proxy(w: &mut W, url: String, header: String) -> Result<()> {
        let proxy = w.ldef()?.proxy_addr;
        let (name, value) = header.split_once(':').ok_or_else(|| anyhow!("header {header:?} is not `Name: value`"))?;
        let client = md_acceptance::offload(move || {
            Ok(reqwest::Client::builder()
                .no_proxy()
                .proxy(reqwest::Proxy::http(format!("http://{proxy}"))?)
                .timeout(Duration::from_secs(15))
                .build()?)
        })
        .await?;
        let resp = client.get(&url).header(name.trim(), value.trim()).send().await?;
        w.last_proxy_status = resp.status().as_u16();
        w.last_proxy_body = resp.bytes().await.map(|b| b.to_vec()).unwrap_or_default();
        tokio::time::sleep(SETTLE).await;
        Ok(())
    });

any_step!(r#"^the proxy returns status (\d+) to the CONNECT$"# =>
    async fn proxy_status_connect(w: &mut W, status: u16) -> Result<()> {
        ensure!(w.last_proxy_status == status, "the proxy answered the CONNECT with {}, expected {status}: {}", w.last_proxy_status, String::from_utf8_lossy(&w.last_proxy_body));
        Ok(())
    });

any_step!(r#"^the proxy returns status (\d+)$"# =>
    async fn proxy_status(w: &mut W, status: u16) -> Result<()> {
        ensure!(w.last_proxy_status == status, "the proxy answered {}, expected {status}: {}", w.last_proxy_status, String::from_utf8_lossy(&w.last_proxy_body));
        Ok(())
    });

// ----- OreCart (I1, C01) -------------------------------------------------------

/// Rows of `class` (or all), polling briefly for an expected non-zero count.
async fn orecart_rows(w: &mut W, class: Option<&str>, expected: usize) -> Result<usize> {
    let deadline = Deadline::secs(3);
    loop {
        let rows = w.ldef()?.rows(class)?;
        let n = rows.len();
        w.rows = rows;
        if n == expected || expected == 0 || !deadline.tick().await {
            return Ok(n);
        }
    }
}

any_step!(r#"^the OreCart holds exactly (\d+) connection_metadata rows? for class "([^"]+)"$"# =>
    /// R41: a row only when capture is on; R8: none when egress was refused.
    async fn orecart_rows_for_class(w: &mut W, n: usize, class: String) -> Result<()> {
        if n == 0 {
            tokio::time::sleep(SETTLE).await;
        }
        let got = orecart_rows(w, Some(&class), n).await?;
        ensure!(got == n, "the OreCart holds {got} rows for class {class}, expected {n}");
        Ok(())
    });

any_step!(r#"^the OreCart holds exactly (\d+) connection_metadata rows? in total$"# =>
    async fn orecart_rows_total(w: &mut W, n: usize) -> Result<()> {
        if n == 0 {
            tokio::time::sleep(SETTLE).await;
        }
        let got = orecart_rows(w, None, n).await?;
        ensure!(got == n, "the OreCart holds {got} rows in total, expected {n}");
        Ok(())
    });

fn that_row(w: &W) -> Result<&md_core::orecart::ConnectionMetadata> {
    w.rows.first().ok_or_else(|| anyhow!("no OreCart row was selected before this step"))
}

any_step!(r#"^that row has dst_host "([^"]+)" and dst_port (\d+) and protocol "([^"]+)"$"# =>
    /// R21: host, port and protocol — nothing from inside the connection.
    async fn row_has_host_port_protocol(w: &mut W, host: String, port: u16, protocol: String) -> Result<()> {
        let row = that_row(w)?;
        ensure!(row.dst_host == host, "dst_host is {:?}, expected {host:?}", row.dst_host);
        ensure!(row.dst_port == port, "dst_port is {}, expected {port}", row.dst_port);
        ensure!(row.protocol.as_str() == protocol, "protocol is {:?}, expected {protocol:?}", row.protocol.as_str());
        Ok(())
    });

any_step!(r#"^that row has bytes_up greater than (\d+) and bytes_down greater than (\d+)$"# =>
    async fn row_has_bytes(w: &mut W, up: u64, down: u64) -> Result<()> {
        let row = that_row(w)?;
        ensure!(row.bytes_up > up, "bytes_up is {}, expected > {up}", row.bytes_up);
        ensure!(row.bytes_down > down, "bytes_down is {}, expected > {down}", row.bytes_down);
        Ok(())
    });

any_step!(r#"^that row has ts_start earlier than or equal to ts_end$"# =>
    async fn row_has_timing(w: &mut W) -> Result<()> {
        let row = that_row(w)?;
        ensure!(row.ts_start <= row.ts_end, "ts_start {} is after ts_end {}", row.ts_start, row.ts_end);
        Ok(())
    });

any_step!(r#"^the connection_metadata table has exactly the columns "([^"]+)"$"# =>
    /// I1 data-schema: exactly the metadata fields (the SQLite surrogate row
    /// id `id`, an INTEGER PRIMARY KEY carrying no connection data, is not a
    /// metadata column).
    async fn table_columns(w: &mut W, columns: String) -> Result<()> {
        let path = w.ldef()?.cfg.orecart_path();
        let conn = rusqlite::Connection::open(&path)?;
        let mut stmt = conn.prepare("PRAGMA table_info(connection_metadata)")?;
        let found: Vec<(String, i64)> = stmt.query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, i64>(5)?)))?.collect::<Result<_, _>>()?;
        let mut got: Vec<String> = found.into_iter().filter(|(name, pk)| !(name == "id" && *pk > 0)).map(|(name, _)| name).collect();
        got.sort();
        let mut expected = list(&columns);
        expected.sort();
        ensure!(got == expected, "connection_metadata has columns {got:?}, expected {expected:?}");
        Ok(())
    });

// ----- the secret never lands anywhere (R4) ---------------------------------------

any_step!(r#"^the string "([^"]+)" does not appear in "([^"]+)"$"# =>
    /// R4: the database file, its WAL and its shared-memory index.
    async fn string_not_in_db(w: &mut W, needle: String, file: String) -> Result<()> {
        let dir = w.ldef()?.cfg.data_dir().to_path_buf();
        let mut checked = 0;
        for suffix in ["", "-wal", "-shm", "-journal"] {
            let path = dir.join(format!("{file}{suffix}"));
            if let Ok(bytes) = std::fs::read(&path) {
                checked += 1;
                ensure!(!bytes_contain(&bytes, needle.as_bytes()), "{} contains {needle:?}", path.display());
            }
        }
        ensure!(checked > 0, "{} does not exist", dir.join(&file).display());
        Ok(())
    });

any_step!(r#"^the string "([^"]+)" does not appear in the captured localdefender log$"# =>
    /// R4: nothing in the process logged the secret.
    async fn string_not_in_log(_w: &mut W, needle: String) -> Result<()> {
        ensure!(!md_acceptance::log::contains(&needle), "the captured log contains {needle:?}");
        Ok(())
    });
