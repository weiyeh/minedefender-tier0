//! The switchboard: per connection class the three gates
//! `{ egress, capture, refine_and_sell }` (R7), notices for new classes
//! (R40, R41), undo (R40) and the Tier 0 pin on `refine_and_sell` (R1, R48).
//!
//! Every change appends `switch.changed` to the audit chain first and then
//! produces an I15 `consent.update` ([`crate::consent_out`]); the chain is
//! append-only, so an undo appends `undo` and never deletes (R46, R10).

use crate::config::EgressDefault;
use crate::state::{lock, AppError, AppState, Notice, NOTICE_ACTIONS};
use md_core::audit::EventType;
use md_core::consent::{ClassState, ConsentError, SwitchPatch, Switches};
use md_core::time::now_rfc3339;
use serde::Serialize;
use serde_json::json;

/// Typed errors of switchboard operations; [`crate::mgmt`] maps them to
/// status codes.
#[derive(Debug, thiserror::Error)]
pub enum SwitchError {
    /// R1: `refine_and_sell` cannot be switched on at Tier 0 → 422.
    #[error("refine_and_sell cannot be enabled at Tier 0 (R1)")]
    RefineAndSellPinned,
    /// The class name is not `^[a-z0-9._:-]{1,253}$` → 400.
    #[error("invalid class name {0:?}")]
    InvalidClass(String),
    /// The PUT body names no switch → 400.
    #[error("the body must set at least one of egress, capture, refine_and_sell")]
    EmptyPatch,
    /// Unknown notice id → 404.
    #[error("no pending notice {0:?}")]
    UnknownNotice(String),
    /// Unknown notice action → 400.
    #[error("unknown notice action {0:?}; expected enable_egress or enable_capture")]
    UnknownAction(String),
    /// No audit event with that seq → 404.
    #[error("no audit event with seq {0}")]
    UnknownEvent(u64),
    /// The event is not a `switch.changed` → 409.
    #[error("audit event {0} is not a switch.changed event and cannot be undone")]
    NotUndoable(u64),
    /// Storage or chain failure → 500.
    #[error(transparent)]
    Internal(#[from] AppError),
}

impl From<ConsentError> for SwitchError {
    fn from(e: ConsentError) -> Self {
        match e {
            ConsentError::RefineAndSellPinned => SwitchError::RefineAndSellPinned,
            other => SwitchError::Internal(AppError::Consent(other)),
        }
    }
}

/// What the proxy needs to know about a destination (R8, R41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    /// The class the host maps to.
    pub class: String,
    /// Its category.
    pub category: String,
    /// The gates as they stand.
    pub switches: Switches,
    /// True when this observation created the class (and raised a notice).
    pub first_sight: bool,
}

/// The result of a switch change.
#[derive(Clone, Debug, Serialize)]
pub struct SwitchOutcome {
    /// The class.
    pub class: String,
    /// The state after the change.
    #[serde(flatten)]
    pub state: ClassState,
    /// False when the patch changed nothing (no event, no consent update).
    pub changed: bool,
    /// Seq of the `switch.changed` (or `undo`) event appended, if any.
    pub audit_seq: Option<u64>,
    /// Notice ids resolved by this change.
    pub resolved_notices: Vec<String>,
}

/// Validate and normalise a class name (lowercase; the consent schema's
/// `^[a-z0-9._:-]{1,253}$`).
pub fn normalise_class(class: &str) -> Result<String, SwitchError> {
    let c = class.trim().to_ascii_lowercase();
    let ok = !c.is_empty()
        && c.len() <= 253
        && c.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b':' | b'-'));
    if ok {
        Ok(c)
    } else {
        Err(SwitchError::InvalidClass(class.to_string()))
    }
}

fn switches_json(s: Switches) -> serde_json::Value {
    json!({ "egress": s.egress, "capture": s.capture, "refine_and_sell": s.refine_and_sell })
}

impl AppState {
    /// The proxy saw `host`: classify it; on first sight create the class
    /// with every gate off (R41, R48 — or `egress` on under
    /// `MD_EGRESS_DEFAULT=allow`), append `notice.raised` and queue a notice
    /// (R40, never a modal). Returns the gates that govern this connection.
    pub fn observe_host(&self, host: &str) -> Result<Policy, AppError> {
        let c = self.inner().catalogue.classify(host);
        let mut board = lock(&self.inner().board);
        let now = now_rfc3339();
        if let Some(st) = board.classes.get_mut(&c.class) {
            st.last_seen = now;
            return Ok(Policy { class: c.class, category: c.category, switches: st.switches, first_sight: false });
        }
        let mut st = ClassState::new_default(&c.category);
        if self.cfg().egress_default == EgressDefault::Allow {
            st.switches.egress = true;
        }
        let switches = st.switches;
        let notice = Notice::new(&c.class, &c.category);
        self.append_audit(
            EventType::NoticeRaised,
            json!({
                "notice_id": notice.id,
                "class": c.class,
                "category": c.category,
                "actions": NOTICE_ACTIONS,
                "switches": switches_json(switches),
            }),
        )?;
        board.classes.insert(c.class.clone(), st);
        board.notices.push(notice);
        self.save_board(&board)?;
        Ok(Policy { class: c.class, category: c.category, switches, first_sight: true })
    }

    /// Apply a patch to a class's gates (`PUT /v1/switchboard/{class}`,
    /// R7 / R40). R1: `refine_and_sell: true` is refused. On a real change
    /// appends `switch.changed { class, before, after, egress, capture,
    /// refine_and_sell, source }` and resolves the class's notice when any
    /// gate is now on. The caller sends the consent update afterwards.
    pub fn apply_patch(&self, class: &str, patch: SwitchPatch, source: &str) -> Result<SwitchOutcome, SwitchError> {
        let class = normalise_class(class)?;
        if patch.is_empty() {
            return Err(SwitchError::EmptyPatch);
        }
        let mut board = lock(&self.inner().board);
        let category = self.inner().catalogue.classify(&class).category;
        let current = board.classes.entry(class.clone()).or_insert_with(|| ClassState::new_default(category));
        let before = current.switches;
        let after = patch.apply(before)?;
        if after == before {
            let state = current.clone();
            return Ok(SwitchOutcome { class, state, changed: false, audit_seq: None, resolved_notices: Vec::new() });
        }
        current.switches = after;
        let state = current.clone();
        let ev = self.append_audit(
            EventType::SwitchChanged,
            json!({
                "class": class,
                "before": switches_json(before),
                "after": switches_json(after),
                "egress": after.egress,
                "capture": after.capture,
                "refine_and_sell": after.refine_and_sell,
                "source": source,
            }),
        )?;
        let resolved = resolve_notices(&mut board.notices, &class, after);
        self.save_board(&board)?;
        Ok(SwitchOutcome { class, state, changed: true, audit_seq: Some(ev.seq), resolved_notices: resolved })
    }

    /// Act on a notice (`POST /v1/notices/{id}/{action}`, R40): turns the
    /// named gate on through [`AppState::apply_patch`].
    pub fn act_on_notice(&self, id: &str, action: &str) -> Result<SwitchOutcome, SwitchError> {
        let patch = match action {
            "enable_egress" => SwitchPatch { egress: Some(true), ..Default::default() },
            "enable_capture" => SwitchPatch { capture: Some(true), ..Default::default() },
            other => return Err(SwitchError::UnknownAction(other.to_string())),
        };
        let class = {
            let board = lock(&self.inner().board);
            board.notices.iter().find(|n| n.id == id).map(|n| n.class.clone()).ok_or_else(|| SwitchError::UnknownNotice(id.to_string()))?
        };
        let mut outcome = self.apply_patch(&class, patch, &format!("notice:{id}"))?;
        if !outcome.changed {
            // The gate was already on; the notice is stale — resolve it anyway.
            let mut board = lock(&self.inner().board);
            let before = board.notices.len();
            board.notices.retain(|n| n.id != id);
            if board.notices.len() != before {
                self.save_board(&board)?;
                outcome.resolved_notices.push(id.to_string());
            }
        }
        Ok(outcome)
    }

    /// Undo a `switch.changed` event (`POST /v1/activity/{seq}/undo`, R40):
    /// the class goes back to the event's `before` state and an `undo
    /// { undone_seq, class, before, after }` event is appended — nothing is
    /// ever deleted (R46). The caller sends the consent update afterwards.
    pub fn undo(&self, seq: u64) -> Result<SwitchOutcome, SwitchError> {
        let ev = lock(&self.inner().audit).event(seq).map_err(AppError::from)?.ok_or(SwitchError::UnknownEvent(seq))?;
        if ev.event_type != EventType::SwitchChanged {
            return Err(SwitchError::NotUndoable(seq));
        }
        let class = ev.payload.get("class").and_then(|v| v.as_str()).ok_or(SwitchError::NotUndoable(seq))?.to_string();
        let restore: Switches =
            serde_json::from_value(ev.payload.get("before").cloned().unwrap_or_default()).map_err(|_| SwitchError::NotUndoable(seq))?;
        restore.check_tier0()?;
        let mut board = lock(&self.inner().board);
        let category = self.inner().catalogue.classify(&class).category;
        let current = board.classes.entry(class.clone()).or_insert_with(|| ClassState::new_default(category));
        let before = current.switches;
        current.switches = restore;
        let state = current.clone();
        let undo_ev = self.append_audit(
            EventType::Undo,
            json!({
                "undone_seq": seq,
                "class": class,
                "before": switches_json(before),
                "after": switches_json(restore),
                "egress": restore.egress,
                "capture": restore.capture,
                "refine_and_sell": restore.refine_and_sell,
            }),
        )?;
        let resolved = resolve_notices(&mut board.notices, &class, restore);
        self.save_board(&board)?;
        Ok(SwitchOutcome { class, state, changed: before != restore, audit_seq: Some(undo_ev.seq), resolved_notices: resolved })
    }

    /// Turn every gate of every class off (used by the purge, R5): returns
    /// the classes that changed. No per-class `switch.changed` — the
    /// `hosting.purge` event records the list.
    pub fn switch_everything_off(&self) -> Result<Vec<String>, AppError> {
        let mut board = lock(&self.inner().board);
        let mut changed = Vec::new();
        for (class, st) in board.classes.iter_mut() {
            if st.switches != Switches::ALL_OFF {
                st.switches = Switches::ALL_OFF;
                changed.push(class.clone());
            }
        }
        self.save_board(&board)?;
        Ok(changed)
    }
}

/// A notice is resolved once its class has any gate on (R40: the notice is
/// the way in, not a nag).
fn resolve_notices(notices: &mut Vec<Notice>, class: &str, after: Switches) -> Vec<String> {
    if !(after.egress || after.capture) {
        return Vec::new();
    }
    let resolved: Vec<String> = notices.iter().filter(|n| n.class == class).map(|n| n.id.clone()).collect();
    notices.retain(|n| n.class != class);
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_names_are_normalised_and_validated() {
        assert_eq!(normalise_class(" Echo.Test ").expect("ok"), "echo.test");
        assert_eq!(normalise_class("bbc.co.uk").expect("ok"), "bbc.co.uk");
        assert!(normalise_class("").is_err());
        assert!(normalise_class("has space").is_err());
        assert!(normalise_class("slash/").is_err());
        assert!(normalise_class(&"a".repeat(254)).is_err());
    }

    #[test]
    fn notices_resolve_only_when_a_gate_turns_on() {
        let mut notices = vec![Notice::new("a.com", "unknown"), Notice::new("b.com", "unknown")];
        assert!(resolve_notices(&mut notices, "a.com", Switches::ALL_OFF).is_empty());
        assert_eq!(notices.len(), 2);
        let r = resolve_notices(&mut notices, "a.com", Switches { egress: false, capture: true, refine_and_sell: false });
        assert_eq!(r.len(), 1);
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].class, "b.com");
    }
}
