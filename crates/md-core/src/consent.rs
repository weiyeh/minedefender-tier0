//! Consent types: the per-class switches and the consent-update event
//! (R7 three independent gates; R40 a switch per class; R41 a new class
//! defaults off; R48 privacy by default; R25 the box is the source of truth).

use crate::messages::ConsentUpdate;
use crate::time::now_rfc3339;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The service tier of every Phase 1 box (R47: Tier 0 only).
pub const TIER: u32 = 0;

/// Typed errors of the consent module.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConsentError {
    /// R1: Tier 0 does not sell; `refine_and_sell` cannot be switched on.
    #[error("refine_and_sell cannot be enabled at Tier 0 (R1)")]
    RefineAndSellPinned,
    /// The pseudonym is not 32 bytes of lowercase hex.
    #[error("pseudonym must be 64 lowercase hex characters")]
    InvalidPseudonym,
}

/// The three independent gates of one connection class (R7).
///
/// R41 / R48: `Default` is all three off — nothing flows and nothing is
/// collected until the customer switches a class on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switches {
    /// R8: may traffic to this class leave the box? Default-deny.
    pub egress: bool,
    /// R41: may connection metadata for this class be written to the OreCart?
    pub capture: bool,
    /// R1: may the data be refined and sold? Pinned false at Tier 0.
    pub refine_and_sell: bool,
}

impl Switches {
    /// All three gates closed (R41, R48).
    pub const ALL_OFF: Switches = Switches { egress: false, capture: false, refine_and_sell: false };

    /// R1: refuse a state with `refine_and_sell` on.
    pub fn check_tier0(&self) -> Result<(), ConsentError> {
        if self.refine_and_sell {
            Err(ConsentError::RefineAndSellPinned)
        } else {
            Ok(())
        }
    }
}

/// The body of `PUT /v1/switchboard/{class}`: any subset of the gates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchPatch {
    /// New `egress` value, if given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<bool>,
    /// New `capture` value, if given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture: Option<bool>,
    /// New `refine_and_sell` value, if given; `true` is refused (R1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refine_and_sell: Option<bool>,
}

impl SwitchPatch {
    /// Apply the patch to `current`. R1: a request to set `refine_and_sell`
    /// to true is refused (the caller maps it to 422).
    pub fn apply(&self, current: Switches) -> Result<Switches, ConsentError> {
        let next = Switches {
            egress: self.egress.unwrap_or(current.egress),
            capture: self.capture.unwrap_or(current.capture),
            refine_and_sell: self.refine_and_sell.unwrap_or(current.refine_and_sell),
        };
        next.check_tier0()?;
        Ok(next)
    }

    /// True when the patch changes nothing.
    pub fn is_empty(&self) -> bool {
        self.egress.is_none() && self.capture.is_none() && self.refine_and_sell.is_none()
    }
}

/// The switchboard entry of one class (`GET /v1/switchboard`, R40).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassState {
    /// Catalogue category (`tracker`, `cdn`, `social`, …) or `unknown`.
    pub category: String,
    /// The three gates.
    #[serde(flatten)]
    pub switches: Switches,
    /// RFC 3339 time the class was first seen (and its notice raised, R41).
    pub first_seen: String,
    /// RFC 3339 time the class was last seen.
    pub last_seen: String,
}

impl ClassState {
    /// A class seen for the first time: all gates off (R41), both timestamps now.
    pub fn new_default(category: impl Into<String>) -> Self {
        let now = now_rfc3339();
        Self { category: category.into(), switches: Switches::ALL_OFF, first_seen: now.clone(), last_seen: now }
    }
}

/// Builds the I15 `consent.update` event the box sends after every switch
/// change and on purge (R25: the box wins; `consent_seq` must be monotonic
/// per pseudonym — the caller owns the counter).
#[derive(Clone, Debug)]
pub struct ConsentUpdateBuilder {
    pseudonym: String,
    consent_seq: u64,
    switches: BTreeMap<String, Switches>,
}

impl ConsentUpdateBuilder {
    /// Start an event for `pseudonym` with sequence number `consent_seq`.
    pub fn new(pseudonym: impl Into<String>, consent_seq: u64) -> Self {
        Self { pseudonym: pseudonym.into(), consent_seq, switches: BTreeMap::new() }
    }

    /// Add one class's switches.
    pub fn switch(mut self, class: impl Into<String>, switches: Switches) -> Self {
        self.switches.insert(class.into(), switches);
        self
    }

    /// Add every class of a switchboard.
    pub fn switchboard<'a, I>(mut self, board: I) -> Self
    where
        I: IntoIterator<Item = (&'a String, &'a ClassState)>,
    {
        for (class, state) in board {
            self.switches.insert(class.clone(), state.switches);
        }
        self
    }

    /// Every class in `classes` with all gates off (the purge event, R5).
    pub fn all_off<I, S>(mut self, classes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for class in classes {
            self.switches.insert(class.into(), Switches::ALL_OFF);
        }
        self
    }

    /// Produce the event with `tier` 0 and `changed_at` now. Refuses a
    /// `refine_and_sell: true` (R1) or a malformed pseudonym.
    pub fn build(self) -> Result<ConsentUpdate, ConsentError> {
        if self.pseudonym.len() != 64 || !self.pseudonym.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
            return Err(ConsentError::InvalidPseudonym);
        }
        for s in self.switches.values() {
            s.check_tier0()?;
        }
        Ok(ConsentUpdate {
            pseudonym: self.pseudonym,
            consent_seq: self.consent_seq,
            tier: TIER,
            switches: self.switches,
            changed_at: now_rfc3339(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::validate_consent_update;

    const PSEUDONYM: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn default_switches_are_all_off() {
        assert_eq!(Switches::default(), Switches::ALL_OFF);
        assert!(!Switches::default().egress && !Switches::default().capture && !Switches::default().refine_and_sell);
    }

    #[test]
    fn patch_applies_and_refuses_refine_and_sell() {
        let p = SwitchPatch { egress: Some(true), ..Default::default() };
        let s = p.apply(Switches::ALL_OFF).expect("ok");
        assert_eq!(s, Switches { egress: true, capture: false, refine_and_sell: false });
        let p = SwitchPatch { refine_and_sell: Some(true), ..Default::default() };
        assert_eq!(p.apply(Switches::ALL_OFF), Err(ConsentError::RefineAndSellPinned));
        let p: SwitchPatch = serde_json::from_str(r#"{"capture": true}"#).expect("de");
        assert!(p.apply(s).expect("ok").capture);
        assert!(serde_json::from_str::<SwitchPatch>(r#"{"sell": true}"#).is_err(), "unknown field refused");
    }

    #[test]
    fn class_state_serialises_flat() {
        let st = ClassState::new_default("tracker");
        let v = serde_json::to_value(&st).expect("ser");
        for k in ["category", "egress", "capture", "refine_and_sell", "first_seen", "last_seen"] {
            assert!(v.get(k).is_some(), "{k}");
        }
        assert_eq!(v["egress"], false);
        let back: ClassState = serde_json::from_value(v).expect("de");
        assert_eq!(back, st);
    }

    #[test]
    fn builder_produces_a_schema_valid_event() {
        let ev = ConsentUpdateBuilder::new(PSEUDONYM, 7)
            .switch("doubleclick.net", Switches { egress: true, capture: true, refine_and_sell: false })
            .switch("example.com", Switches::ALL_OFF)
            .build()
            .expect("build");
        assert_eq!(ev.consent_seq, 7);
        assert_eq!(ev.tier, 0);
        let v = serde_json::to_value(&ev).expect("ser");
        validate_consent_update(&v).expect("schema");
    }

    #[test]
    fn builder_refuses_refine_and_sell_and_bad_pseudonym() {
        let err = ConsentUpdateBuilder::new(PSEUDONYM, 1)
            .switch("x.com", Switches { egress: true, capture: true, refine_and_sell: true })
            .build()
            .expect_err("R1");
        assert_eq!(err, ConsentError::RefineAndSellPinned);
        assert_eq!(ConsentUpdateBuilder::new("abc", 1).build().expect_err("pseudonym"), ConsentError::InvalidPseudonym);
        assert_eq!(
            ConsentUpdateBuilder::new(PSEUDONYM.to_uppercase(), 1).build().expect_err("pseudonym"),
            ConsentError::InvalidPseudonym
        );
    }

    #[test]
    fn all_off_marks_every_class_off() {
        let ev = ConsentUpdateBuilder::new(PSEUDONYM, 9).all_off(["a.com", "b.com"]).build().expect("build");
        assert_eq!(ev.switches.len(), 2);
        assert!(ev.switches.values().all(|s| *s == Switches::ALL_OFF));
    }
}
