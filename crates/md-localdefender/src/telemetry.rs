//! Telemetry (I8, R24, R43): every `MD_TELEMETRY_INTERVAL_SECS` the box
//! sends a `telemetry.feed` with `connections_total{class}` and
//! `egress_refused_total{class}` (per-class-count) and `bytes_total`
//! (aggregate-k). Never a destination host; never a
//! `per-device-local-only` metric (the feed is checked before it leaves).

use crate::state::{lock, AppError, AppState, TelemetryCounters};
use crate::transport;
use md_core::audit::EventType;
use md_core::messages::{Metric, TelemetryFeed};
use md_core::time::now_rfc3339;
use md_core::MessageType;
use serde_json::json;
use std::time::Duration;

/// Build the feed of one window from the counters (R43: class labels only).
pub fn build_feed(counters: &TelemetryCounters, window_start: &str, window_end: &str) -> TelemetryFeed {
    let mut metrics = Vec::new();
    for (class, n) in &counters.connections {
        metrics.push(Metric::per_class("connections_total", class.clone(), *n as f64));
    }
    metrics.push(Metric::aggregate("bytes_total", counters.bytes as f64));
    for (class, n) in &counters.refused {
        metrics.push(Metric::per_class("egress_refused_total", class.clone(), *n as f64));
    }
    TelemetryFeed { window_start: window_start.to_string(), window_end: window_end.to_string(), metrics }
}

/// What happened to a telemetry window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TelemetryOutcome {
    /// Dropped into the mailbox (`telemetry.sent`).
    Sent {
        /// Number of metrics.
        metrics: usize,
    },
    /// No session yet or the mailbox was unreachable; counters kept.
    Deferred,
}

/// Send the current window. On failure the counters are kept and the window
/// extends to the next attempt.
pub async fn send_telemetry_once(state: &AppState) -> Result<TelemetryOutcome, AppError> {
    if state.session().is_none() {
        return Ok(TelemetryOutcome::Deferred);
    }
    let (feed, snapshot) = {
        let t = lock(&state.inner().telemetry);
        let end = now_rfc3339();
        let start = t.window_start.clone().unwrap_or_else(|| end.clone());
        (build_feed(&t, &start, &end), t.clone())
    };
    if feed.has_local_only() {
        // R43 defence in depth: never let a local-only metric out.
        return Err(AppError::Other("telemetry feed carries a per-device-local-only metric; refused".into()));
    }
    let payload = serde_json::to_value(&feed)?;
    let key = uuid::Uuid::new_v4().to_string();
    match transport::drop_message(state, MessageType::TelemetryFeed, &payload, &key).await {
        Ok(receipt) => {
            {
                // Reset only what this window carried; events that arrived
                // meanwhile start the next window.
                let mut t = lock(&state.inner().telemetry);
                for (class, n) in &snapshot.connections {
                    if let Some(v) = t.connections.get_mut(class) {
                        *v = v.saturating_sub(*n);
                    }
                }
                for (class, n) in &snapshot.refused {
                    if let Some(v) = t.refused.get_mut(class) {
                        *v = v.saturating_sub(*n);
                    }
                }
                t.connections.retain(|_, v| *v > 0);
                t.refused.retain(|_, v| *v > 0);
                t.bytes = t.bytes.saturating_sub(snapshot.bytes);
                t.window_start = if t.connections.is_empty() && t.refused.is_empty() { None } else { Some(now_rfc3339()) };
            }
            state.append_audit(
                EventType::TelemetrySent,
                json!({ "window_start": feed.window_start, "window_end": feed.window_end, "metrics": feed.metrics.len(), "receipt_id": receipt.receipt_id }),
            )?;
            Ok(TelemetryOutcome::Sent { metrics: feed.metrics.len() })
        }
        Err(e) => {
            tracing::debug!(error = %e, "telemetry not delivered; window extended");
            Ok(TelemetryOutcome::Deferred)
        }
    }
}

/// Background loop: send every `MD_TELEMETRY_INTERVAL_SECS`.
pub async fn telemetry_loop(state: AppState) {
    let every = Duration::from_secs(state.cfg().telemetry_interval_secs);
    loop {
        tokio::time::sleep(every).await;
        match send_telemetry_once(&state).await {
            Ok(TelemetryOutcome::Sent { metrics }) => tracing::info!(metrics, "telemetry sent"),
            Ok(TelemetryOutcome::Deferred) => {}
            Err(e) => tracing::warn!(error = %e, "telemetry failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use md_core::messages::PrivacyClass;

    /// BRIEF "Telemetry": no metric carries `per-device-local-only` out of
    /// the box and no label names a host (R43).
    #[test]
    fn feed_has_no_local_only_metric_and_no_host() {
        let mut c = TelemetryCounters::default();
        c.connections.insert("google-ads".into(), 3);
        c.connections.insert("example.com".into(), 1);
        c.refused.insert("meta".into(), 2);
        c.bytes = 4096;
        let feed = build_feed(&c, "2026-11-12T03:04:05.000Z", "2026-11-12T03:05:05.000Z");
        assert!(!feed.has_local_only());
        assert!(feed.metrics.iter().all(|m| m.privacy_class != PrivacyClass::PerDeviceLocalOnly));
        let v = serde_json::to_value(&feed).expect("ser");
        md_core::schemas::validate_telemetry_feed(&v).expect("schema");
        let text = v.to_string();
        assert!(!text.contains("host"), "no host anywhere in the feed: {text}");
        assert!(!text.contains("dst_"), "{text}");
        let names: Vec<&str> = feed.metrics.iter().map(|m| m.name.as_str()).collect();
        assert!(names.contains(&"connections_total"));
        assert!(names.contains(&"bytes_total"));
        assert!(names.contains(&"egress_refused_total"));
        for m in &feed.metrics {
            if let Some(labels) = &m.labels {
                let lv = serde_json::to_value(labels).expect("ser");
                assert_eq!(lv.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()), Some(vec!["class".to_string()]));
            }
        }
    }
}
