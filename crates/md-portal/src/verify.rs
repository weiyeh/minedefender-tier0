//! The migration check and the removal prompt (owner principle of 2026-11-18: the customer's
//! data is theirs; nothing is removed unless they ask, and asking must be easy).
//!
//! * At export the hosted box returns a `verification` object (a 12-character code and the
//!   counts it covers; `contracts/I11/README.md`). The portal keeps only a **hash** of the code
//!   ([`record_export`], table `migration_checks`, portal migration 6) and removes the object
//!   from what it shows or returns ([`strip`]), so the code can only come from the box.
//! * After the import the customer's LocalDefender shows its own code, computed from what
//!   actually arrived. `POST /account/transfer/verify` compares it: a match proves the whole
//!   export is on the box, and is recorded (`migration.verified`).
//! * Once verified, the customer is **prompted** ([`prompt_for`], [`prompt_dialog`]) to remove
//!   the hosted copy: on the transfer page straight away and at each login, until they answer.
//!   "Remove" is the existing audited purge (`POST /account/migrate/confirm`); "Not now"
//!   (`POST /account/transfer/later`) is recorded and ends the prompting. Step 4 of the
//!   transfer page keeps the choice available afterwards. Nothing here removes anything.
//! * The prompt says honestly whether the hosted copy has recorded connections since the
//!   export ([`Freshness`]): those are not on the box and would go with the hosted copy.
//!
//! The code is not a credential: it unlocks only a prompt for the logged-in owner, so there is
//! no attempt limit; failed attempts are audited.

use crate::error::AppError;
use crate::handlers::CurrentUser;
use crate::store::{Container, Store, StoreError, User};
use crate::AppState;
use axum::extract::State;
use axum::http::Method;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::post;
use axum::{Form, Router};
use maud::{html, Markup};
use md_core::pq::sha3_256_hex;
use md_core::time::now_rfc3339;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::Value;

/// Migration checks (portal migration 6): one row per export. Holds the hash of the box's
/// check code, never the code, the key or the bundle.
pub const MIGRATION_6: &str = "
CREATE TABLE IF NOT EXISTS migration_checks (
    bundle_id    TEXT PRIMARY KEY,
    user_id      TEXT NOT NULL REFERENCES users(id),
    container_id TEXT NOT NULL REFERENCES containers(id),
    code_hash    TEXT NOT NULL,
    connections  INTEGER NOT NULL,
    exported_at  TEXT NOT NULL,
    verified_at  TEXT,
    declined_at  TEXT
);
CREATE INDEX IF NOT EXISTS migration_checks_container ON migration_checks (container_id);
";

const HASH_TAG: &str = "md-portal-migration-check-v1";
const ALPHABET: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A code as typed, reduced to its 12 characters: case, spaces and dashes are ignored and the
/// look-alikes `O`, `I` and `L` are read as `0`, `1` and `1`. `None` when it cannot be a code.
pub fn normalise(typed: &str) -> Option<String> {
    let mut out = String::with_capacity(12);
    for ch in typed.chars() {
        let c = match ch.to_ascii_uppercase() {
            ' ' | '-' | '\t' => continue,
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        };
        if !ALPHABET.contains(c) || out.len() == 12 {
            return None;
        }
        out.push(c);
    }
    (out.len() == 12).then_some(out)
}

fn hash(normalised: &str) -> String {
    sha3_256_hex(format!("{HASH_TAG}\n{normalised}").as_bytes())
}

/// One export's check as the portal knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// The export.
    pub bundle_id: String,
    /// Connection rows in that export.
    pub connections: u64,
    /// When it was exported.
    pub exported_at: String,
    /// When the box's code matched, if it has.
    pub verified_at: Option<String>,
    /// When the customer answered the prompt with "not now", if they have.
    pub declined_at: Option<String>,
}

fn row_to_check(r: &rusqlite::Row<'_>) -> rusqlite::Result<Check> {
    Ok(Check {
        bundle_id: r.get(0)?,
        connections: u64::try_from(r.get::<_, i64>(1)?).unwrap_or(0),
        exported_at: r.get(2)?,
        verified_at: r.get(3)?,
        declined_at: r.get(4)?,
    })
}

const COLUMNS: &str = "bundle_id, connections, exported_at, verified_at, declined_at";

/// The most recently verified check of this container, if any.
pub fn verified_check(store: &Store, container_id: &str) -> Result<Option<Check>, StoreError> {
    let conn = store.conn()?;
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM migration_checks WHERE container_id = ?1 AND verified_at IS NOT NULL ORDER BY verified_at DESC, exported_at DESC LIMIT 1"),
            params![container_id],
            row_to_check,
        )
        .optional()?)
}

/// The user's most recently verified check on any of their containers (the transfer page
/// after the hosted copy is gone still says that step 3 was done).
pub fn last_verified_for_user(store: &Store, user_id: &str) -> Result<Option<Check>, StoreError> {
    let conn = store.conn()?;
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM migration_checks WHERE user_id = ?1 AND verified_at IS NOT NULL ORDER BY verified_at DESC, exported_at DESC LIMIT 1"),
            params![user_id],
            row_to_check,
        )
        .optional()?)
}

/// Remove the `verification` object from an export answer; returns it. The portal never shows
/// or returns the code: it must come from the customer's LocalDefender.
pub fn strip(export: &mut Value) -> Option<Value> {
    export.as_object_mut().and_then(|o| o.remove("verification"))
}

/// Keep the hash of the export's check. An export without a usable `verification` (an older
/// box) is not an error: the customer simply has no code to check, and step 4 still works.
pub fn record_export(store: &Store, user: &User, container: &Container, bundle_id: &str, verification: Option<&Value>) -> Result<bool, StoreError> {
    let Some(v) = verification else { return Ok(false) };
    let Some(code) = v.get("code").and_then(Value::as_str).and_then(normalise) else { return Ok(false) };
    let connections = v.get("connections").and_then(Value::as_u64).unwrap_or(0);
    let conn = store.conn()?;
    conn.execute(
        "INSERT OR IGNORE INTO migration_checks (bundle_id, user_id, container_id, code_hash, connections, exported_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![bundle_id, user.id, container.id, hash(&code), i64::try_from(connections).unwrap_or(i64::MAX), now_rfc3339()],
    )?;
    Ok(true)
}

/// Whether any export of this container has a check on record.
pub fn has_check(store: &Store, container_id: &str) -> Result<bool, StoreError> {
    let conn = store.conn()?;
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM migration_checks WHERE container_id = ?1", params![container_id], |r| r.get(0))?;
    Ok(n > 0)
}

/// Mark the export whose code this is as verified; returns it. `None`: no export of this
/// container has that code.
fn mark_verified(store: &Store, container_id: &str, normalised: &str) -> Result<Option<Check>, StoreError> {
    let conn = store.conn()?;
    let h = hash(normalised);
    // A new successful check re-opens the question, so an earlier "not now" is cleared.
    conn.execute(
        "UPDATE migration_checks SET verified_at = ?1, declined_at = NULL WHERE container_id = ?2 AND code_hash = ?3",
        params![now_rfc3339(), container_id, h],
    )?;
    Ok(conn
        .query_row(&format!("SELECT {COLUMNS} FROM migration_checks WHERE container_id = ?1 AND code_hash = ?2"), params![container_id, h], row_to_check)
        .optional()?)
}

/// Whether the hosted copy has recorded connections since an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Freshness {
    /// Nothing newer: the box has everything the hosted copy has.
    UpToDate,
    /// This many connections were recorded after the export; they are not on the box.
    Newer(u64),
    /// The hosted box did not answer; unknown.
    Unknown,
}

/// Compare the hosted box's connection count now with the export's.
pub async fn freshness(state: &AppState, container: &Container, check: &Check) -> Freshness {
    let summary = match state.hosting().mgmt(&container.hosting_customer_id, Method::GET, "v1/orecart/summary", None).await {
        Ok(r) if r.ok() => r.body,
        _ => return Freshness::Unknown,
    };
    let Some(classes) = summary.as_object() else { return Freshness::Unknown };
    let now: u64 = classes.values().filter_map(|c| c.get("connections").and_then(Value::as_u64)).sum();
    match now.saturating_sub(check.connections) {
        0 => Freshness::UpToDate,
        n => Freshness::Newer(n),
    }
}

/// What the removal prompt shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    /// The verified export.
    pub check: Check,
    /// Whether the hosted copy has anything the box has not.
    pub freshness: Freshness,
}

fn has_box_plan(state: &AppState, user: &User) -> Result<bool, AppError> {
    Ok(state.store().subscriptions_for_user(&user.id)?.iter().any(|s| s.status == "active" && s.plan_code != 0))
}

/// Whether this user is owed the prompt: a live hosted container, an active LocalDefender
/// plan, a verified export, and no answer yet. Cheap (no call to hosting).
pub fn prompt_due(state: &AppState, user: &User) -> Result<Option<(Container, Check)>, AppError> {
    let Some(container) = state.store().live_container_for_user(&user.id)? else { return Ok(None) };
    if !has_box_plan(state, user)? {
        return Ok(None);
    }
    Ok(verified_check(state.store(), &container.id)?.filter(|c| c.declined_at.is_none()).map(|c| (container, c)))
}

/// The prompt for this user, with its freshness line, or `None` when none is due.
pub async fn prompt_for(state: &AppState, user: &User) -> Result<Option<Prompt>, AppError> {
    let Some((container, check)) = prompt_due(state, user)? else { return Ok(None) };
    let freshness = freshness(state, &container, &check).await;
    Ok(Some(Prompt { check, freshness }))
}

/// The sentence about connections recorded since the export. Fixed wording.
pub fn freshness_line(f: Freshness) -> Markup {
    html! {
        @match f {
            Freshness::UpToDate => p { "Nothing new has been recorded on the hosted service since that export. Your LocalDefender is up to date." },
            Freshness::Newer(n) => div.notice {
                strong { "Since that export the hosted service has recorded " (n) " more connection" @if n != 1 { "s" } "." }
                " They are not on your LocalDefender, and removing the hosted copy removes them. You can "
                a href="/account/data" { "download them first from My data" } "."
            },
            Freshness::Unknown => p.muted { "We could not check just now whether the hosted service has recorded anything since that export." },
        }
    }
}

/// The removal prompt: a dialog over the page. Fixed wording (consent text is not a marketing
/// slot). Both answers are plain forms; no script.
pub fn prompt_dialog(prompt: &Prompt, csrf: &str) -> Markup {
    html! {
        div.overlay role="dialog" aria-modal="true" aria-labelledby="removal-title" {
            div.modal {
                h2 #removal-title { "Your LocalDefender has your data" }
                p {
                    "The check code from your LocalDefender matches your export of " (prompt.check.exported_at) ": "
                    (prompt.check.connections) " connection" @if prompt.check.connections != 1 { "s" } ", your switches and your audit trail arrived whole."
                }
                (freshness_line(prompt.freshness))
                p { strong { "Protect your privacy: remove the copy held on the hosted service." } " Once it is gone, your data exists only in your home." }
                p { strong { "This is your choice." } " MineDefender never removes your data unless you ask. Removing is permanent and is recorded in your audit trail." }
                form method="post" action="/account/migrate/confirm" {
                    input type="hidden" name="csrf" value=(csrf);
                    label {
                        input type="checkbox" name="consent" value="yes" required;
                        " I want the hosted copy of my data removed."
                    }
                    p { button.btn.danger type="submit" { "Remove the hosted copy" } }
                }
                form method="post" action="/account/transfer/later" {
                    input type="hidden" name="csrf" value=(csrf);
                    button.btn.secondary type="submit" { "Not now, keep the hosted copy" }
                }
                p.muted { "If you keep it, nothing changes. You can remove it whenever you like from step 4 of “Move my data”." }
            }
        }
    }
}

#[derive(Debug, Deserialize)]
struct VerifyForm {
    csrf: Option<String>,
    code: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CsrfForm {
    csrf: Option<String>,
}

fn see(to: &str) -> Response {
    Redirect::to(to).into_response()
}

/// `POST /account/transfer/verify` (CSRF; `code`): compare the code the LocalDefender shows
/// with the exports of the user's live container. Match → `migration.verified` and the
/// prompt; no match → `migration.verify_failed` and a plain sentence. Removes nothing.
async fn verify_post(State(state): State<AppState>, user: CurrentUser, Form(f): Form<VerifyForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let u = &user.user;
    let container = state.store().live_container_for_user(&u.id)?.ok_or_else(|| AppError::Conflict("there is no hosted container to check against".to_owned()))?;
    if !has_box_plan(&state, u)? {
        return Err(AppError::Conflict("the check needs an active LocalDefender subscription (plan 1 or 2)".to_owned()));
    }
    let matched = match f.code.as_deref().and_then(normalise) {
        Some(code) => mark_verified(state.store(), &container.id, &code)?,
        None => None,
    };
    match matched {
        Some(check) => {
            state.store().audit(Some(&u.id), "migration.verified", Some(&format!("bundle {} is on the LocalDefender (check code matched)", check.bundle_id)))?;
            Ok(see("/account/transfer?check=matched"))
        }
        None => {
            state.store().audit(Some(&u.id), "migration.verify_failed", None)?;
            Ok(see("/account/transfer?check=nomatch"))
        }
    }
}

/// `POST /account/transfer/later` (CSRF): the customer keeps the hosted copy for now. Recorded
/// (`migration.removal_declined`); the prompt stops; step 4 stays. Removes nothing.
async fn later_post(State(state): State<AppState>, user: CurrentUser, Form(f): Form<CsrfForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    let u = &user.user;
    if let Some((container, _)) = prompt_due(&state, u)? {
        {
            let conn = state.store().conn()?;
            conn.execute(
                "UPDATE migration_checks SET declined_at = ?1 WHERE container_id = ?2 AND verified_at IS NOT NULL AND declined_at IS NULL",
                params![now_rfc3339(), container.id],
            )?;
        }
        state.store().audit(Some(&u.id), "migration.removal_declined", Some("the hosted copy is kept; the customer can remove it later"))?;
    }
    Ok(see("/account/transfer?check=kept"))
}

/// The routes of this module.
pub fn routes() -> Router<AppState> {
    Router::new().route("/account/transfer/verify", post(verify_post)).route("/account/transfer/later", post(later_post))
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn typed_codes_are_forgiving_about_case_spacing_and_look_alikes() {
        assert_eq!(normalise("ab12-cd34-ef56").as_deref(), Some("AB12CD34EF56"));
        assert_eq!(normalise(" ab12 cd34 ef56 ").as_deref(), Some("AB12CD34EF56"));
        assert_eq!(normalise("OIL0-0000-0000").as_deref(), Some("011000000000"));
        for bad in ["", "AB12-CD34-EF5", "AB12-CD34-EF567", "AB12-CD34-EF5U", "AB12-CD34-EF5!", "<script>"] {
            assert_eq!(normalise(bad), None, "{bad:?}");
        }
        assert_ne!(hash("AB12CD34EF56"), hash("AB12CD34EF57"));
    }
}
