//! RFC 3339 UTC timestamps, the one time format every contract uses.
//!
//! Every `sent_at`, `changed_at`, `signed_at`, `ts`, `ts_start`, `ts_end`,
//! `window_start` and `window_end` in the Phase 1 contracts is produced by
//! [`now_rfc3339`] and matches the `pattern` the schemas enforce
//! (`YYYY-MM-DDTHH:MM:SS[.fff]Z`).

use chrono::{DateTime, SecondsFormat, Utc};

/// Errors from parsing timestamps that arrived over an interface.
#[derive(Debug, thiserror::Error)]
pub enum TimeError {
    /// The string is not an RFC 3339 timestamp.
    #[error("not an RFC 3339 timestamp: {0}")]
    Parse(String),
}

/// The current UTC time as RFC 3339 with millisecond precision and a `Z`
/// suffix, e.g. `2026-11-12T03:04:05.123Z`.
pub fn now_rfc3339() -> String {
    to_rfc3339(&Utc::now())
}

/// The current UTC time.
pub fn now() -> DateTime<Utc> {
    Utc::now()
}

/// Format a UTC time the way [`now_rfc3339`] does.
pub fn to_rfc3339(t: &DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Parse an RFC 3339 timestamp (any offset) into UTC.
pub fn parse_rfc3339(s: &str) -> Result<DateTime<Utc>, TimeError> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| TimeError::Parse(format!("{s:?}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn now_is_utc_rfc3339_with_z_suffix() {
        let s = now_rfc3339();
        assert!(s.ends_with('Z'), "{s}");
        assert_eq!(s.len(), "2026-11-12T03:04:05.123Z".len(), "{s}");
        parse_rfc3339(&s).expect("round trip");
    }

    #[test]
    fn parse_rejects_garbage() {
        assert!(parse_rfc3339("yesterday").is_err());
        assert!(parse_rfc3339("2026-11-12 03:04:05").is_err());
    }

    #[test]
    fn parse_accepts_offset_and_normalises_to_utc() {
        let t = parse_rfc3339("2026-11-12T04:04:05+01:00").expect("parse");
        assert_eq!(to_rfc3339(&t), "2026-11-12T03:04:05.000Z");
    }
}
