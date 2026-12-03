//! The step library (features/README.md "Step vocabulary"), one definition
//! per sentence, grouped by what they drive:
//!
//! * [`services`] — `Given a running …`, stop/start, time passing.
//! * [`mailbox`] — registered boxes, tokens, envelope drops, pickups (I19).
//! * [`layer1`] — the Layer-1 `/internal` and `/v2` sides (I14, I15, I10, I8).
//! * [`mgmt`] — the box's management API and response assertions (I20 subset).
//! * [`proxy`] — CONNECT / absolute-form clients and the OreCart (I1).
//! * [`audit`] — the audit chain, anchors and the outbox (I10, C02).
//! * [`portal`] — increment 2 (R116): the visitor's and the customers'
//!   browser against the portal — sign-up, plans, checkout, the payment
//!   simulator, activation, the dashboard, account and migration.
//! * [`hosting`] — increment 2: the hosting controller, the in-process
//!   containers and what the suite reads straight from a customer's box.
//! * [`site`] — increment 3: test payments (`MD_PAYMENTS_MODE=stub`), the
//!   private site relay `/md/{handle}/…`, the hosting capacity guard and the
//!   failed-provisioning clean-up.
//! * [`migration`] — increment 2: export, the fresh LocalDefender, import
//!   and the continued chain (I11; R81, R26, R6).

pub mod audit;
pub mod hosting;
pub mod layer1;
pub mod mailbox;
pub mod mgmt;
pub mod migration;
pub mod portal;
pub mod proxy;
pub mod services;
pub mod site;

use anyhow::{anyhow, ensure, Result};
use serde_json::Value;

/// The world every step takes.
pub type W = md_acceptance::AcceptanceWorld;

/// `on` → true, `off` → false.
pub fn on(s: &str) -> bool {
    s.trim() == "on"
}

/// The value side of `equal to <v>`: a quoted string, else JSON
/// (`true`, `7`, `null`), else the bare text.
pub fn parse_value(s: &str) -> Value {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        return Value::String(s[1..s.len() - 1].to_string());
    }
    serde_json::from_str(s).unwrap_or_else(|_| Value::String(s.to_string()))
}

/// `a.b.c` lookup through nested objects.
pub fn lookup<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    path.split('.').try_fold(v, |cur, key| cur.get(key))
}

/// `"a, b, c"` → `["a", "b", "c"]`.
pub fn list(s: &str) -> Vec<String> {
    s.split(',').map(str::trim).filter(|x| !x.is_empty()).map(str::to_string).collect()
}

/// True when any object anywhere inside `v` has a member named `key`.
pub fn json_has_key(v: &Value, key: &str) -> bool {
    match v {
        Value::Object(o) => o.contains_key(key) || o.values().any(|x| json_has_key(x, key)),
        Value::Array(a) => a.iter().any(|x| json_has_key(x, key)),
        _ => false,
    }
}

/// Assert `v` is an object carrying every key in `keys` (a superset check:
/// "has keys" names the keys a view must expose, not its whole shape).
pub fn assert_has_keys(v: &Value, keys: &[String]) -> Result<()> {
    let obj = v.as_object().ok_or_else(|| anyhow!("expected a JSON object, got {v}"))?;
    for k in keys {
        ensure!(obj.contains_key(k), "key {k:?} missing from {v}");
    }
    Ok(())
}

/// Assert the last response status.
pub fn assert_status(w: &W, expected: u16) -> Result<()> {
    ensure!(w.last.status == expected, "expected status {expected}, got {} with body {}", w.last.status, w.last.text);
    Ok(())
}
