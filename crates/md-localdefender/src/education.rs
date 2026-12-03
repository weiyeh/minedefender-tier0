//! Privacy Education (R5, R21): the tracker view built from OreCart rows
//! ("what a tracker can see"), the static lessons shipped in the image
//! (lesson 1 is the warrant distinction, `counsel_review: pending`, R5 ARB
//! note) and the I4 ask endpoint whose prompt is built ONLY from the
//! customer's question and class names/counts — never the pseudonym, the
//! mailbox_id, a destination host or a token (R3, R24).

use crate::state::{lock, AppError, AppState};
use md_core::classify::{Catalogue, CatalogueEntry, ClassifyError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// `assets/catalogue.json`, embedded (R70 stand-in, A-5).
pub const CATALOGUE_JSON: &str = include_str!("../assets/catalogue.json");
/// `assets/lessons.json`, embedded (R5, R21).
pub const LESSONS_JSON: &str = include_str!("../assets/lessons.json");

/// The model the I4 simulator serves.
pub const MODEL_ID: &str = "md-canned-1";

/// The fixed system instruction (no identity, no hosts).
pub const SYSTEM_PROMPT: &str = "You are the Privacy Education assistant of a MineDefender Tier 0 box. \
Explain, plainly and without legal advice, what connection metadata (destination class, timing, byte counts) \
reveals to a tracker and how per-class switches limit it. You are given only the customer's question and the \
names of connection classes seen with their connection counts; you never receive and must never ask for \
identities, hostnames, paths or tokens.";

/// Longest question accepted.
pub const MAX_QUESTION_CHARS: usize = 4096;

/// Typed errors of the ask endpoint.
#[derive(Debug, thiserror::Error)]
pub enum AskError {
    /// Empty or too long.
    #[error("question must be 1..={MAX_QUESTION_CHARS} characters")]
    BadQuestion,
    /// I4 unreachable or answered badly.
    #[error("inference service unavailable: {0}")]
    Inference(String),
    /// Local failure.
    #[error(transparent)]
    Internal(#[from] AppError),
}

/// Parse the catalogue asset: either the shipped object form
/// `{ "entries": [ { suffix, class, category } ] }` or a bare array.
pub fn parse_catalogue(text: &str) -> Result<Catalogue, ClassifyError> {
    let v: Value = serde_json::from_str(text)?;
    let entries: Vec<CatalogueEntry> = match v {
        Value::Array(_) => serde_json::from_value(v)?,
        Value::Object(ref o) => serde_json::from_value(o.get("entries").cloned().unwrap_or(Value::Array(Vec::new())))?,
        _ => Vec::new(),
    };
    Catalogue::from_entries(entries)
}

/// Load the catalogue from `path`, or the embedded asset when `None`.
pub fn load_catalogue(path: Option<&Path>) -> Result<Catalogue, ClassifyError> {
    match path {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|source| ClassifyError::Io { path: p.display().to_string(), source })?;
            parse_catalogue(&text)
        }
        None => parse_catalogue(CATALOGUE_JSON),
    }
}

/// Load the lessons from `path`, or the embedded asset when `None`.
pub fn load_lessons(path: Option<&Path>) -> Result<Value, AppError> {
    let text = match path {
        Some(p) => std::fs::read_to_string(p).map_err(|e| AppError::io(p, e))?,
        None => LESSONS_JSON.to_string(),
    };
    let v: Value = serde_json::from_str(&text)?;
    if v.get("lessons").and_then(Value::as_array).is_none() {
        return Err(AppError::Other("lessons file has no `lessons` array".into()));
    }
    Ok(v)
}

/// Byte totals of a class in the tracker view.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByteTotals {
    /// Client → destination.
    pub up: u64,
    /// Destination → client.
    pub down: u64,
}

/// One class of the tracker view (R21: what a tracker reconstructs from
/// metadata alone; the destinations are the customer's own data, R2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackerClassView {
    /// Catalogue category.
    pub category: String,
    /// Distinct destination hosts seen.
    pub destinations: Vec<String>,
    /// Number of connections.
    pub connection_count: u64,
    /// Byte totals.
    pub bytes: ByteTotals,
    /// Earliest `ts_start`.
    pub first_seen: String,
    /// Latest `ts_end`.
    pub last_seen: String,
    /// Connections per UTC hour of day (24 buckets).
    pub hours_of_day: Vec<u64>,
}

/// Build the tracker view from the OreCart rows (at most `limit` newest).
pub fn tracker_view(state: &AppState, limit: usize) -> Result<BTreeMap<String, TrackerClassView>, AppError> {
    let rows = lock(&state.inner().orecart).rows(None, limit)?;
    let mut out: BTreeMap<String, (TrackerClassView, BTreeSet<String>)> = BTreeMap::new();
    for r in rows {
        let hour = r.ts_start.get(11..13).and_then(|h| h.parse::<usize>().ok()).filter(|h| *h < 24);
        let entry = out.entry(r.class.clone()).or_insert_with(|| {
            (
                TrackerClassView {
                    category: state.inner().catalogue.classify(&r.dst_host).category,
                    destinations: Vec::new(),
                    connection_count: 0,
                    bytes: ByteTotals::default(),
                    first_seen: r.ts_start.clone(),
                    last_seen: r.ts_end.clone(),
                    hours_of_day: vec![0; 24],
                },
                BTreeSet::new(),
            )
        });
        entry.1.insert(r.dst_host.clone());
        entry.0.connection_count += 1;
        entry.0.bytes.up = entry.0.bytes.up.saturating_add(r.bytes_up);
        entry.0.bytes.down = entry.0.bytes.down.saturating_add(r.bytes_down);
        if r.ts_start < entry.0.first_seen {
            entry.0.first_seen = r.ts_start.clone();
        }
        if r.ts_end > entry.0.last_seen {
            entry.0.last_seen = r.ts_end.clone();
        }
        if let Some(h) = hour {
            entry.0.hours_of_day[h] += 1;
        }
    }
    Ok(out
        .into_iter()
        .map(|(class, (mut view, hosts))| {
            view.destinations = hosts.into_iter().collect();
            (class, view)
        })
        .collect())
}

/// Build the I4 request body from the question and `(class, count)` pairs
/// only. The I4 server rejects unknown fields, so the body carries exactly
/// `model` and `messages`.
pub fn build_prompt(question: &str, classes: &[(String, u64)]) -> Value {
    let seen = if classes.is_empty() {
        "none".to_string()
    } else {
        classes.iter().map(|(c, n)| format!("{c} ({n})")).collect::<Vec<_>>().join(", ")
    };
    json!({
        "model": MODEL_ID,
        "messages": [
            { "role": "system", "content": SYSTEM_PROMPT },
            { "role": "user", "content": format!("{question}\n\nClasses seen: {seen}") }
        ]
    })
}

/// The `(class, count)` pairs for the prompt: switchboard classes with
/// their OreCart connection counts (0 when nothing was captured).
pub fn classes_seen(state: &AppState) -> Result<Vec<(String, u64)>, AppError> {
    let counts: BTreeMap<String, u64> =
        lock(&state.inner().orecart).summary_by_class()?.into_iter().map(|s| (s.class, s.connections)).collect();
    let mut out: Vec<(String, u64)> = state.switchboard().keys().map(|c| (c.clone(), counts.get(c).copied().unwrap_or(0))).collect();
    for (c, n) in counts {
        if !out.iter().any(|(k, _)| *k == c) {
            out.push((c, n));
        }
    }
    Ok(out)
}

/// The answer of `POST /v1/education/ask`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AskResponse {
    /// The completion text.
    pub answer: String,
    /// The model that answered.
    pub model: String,
    /// The class names given to the model (so the customer sees exactly
    /// what left the box — nothing else did).
    pub classes_seen: Vec<String>,
}

/// Ask the I4 service (`$MD_INFERENCE_URL/v1/chat/completions`).
pub async fn ask(state: &AppState, question: &str) -> Result<AskResponse, AskError> {
    let q = question.trim();
    if q.is_empty() || q.chars().count() > MAX_QUESTION_CHARS {
        return Err(AskError::BadQuestion);
    }
    let classes = classes_seen(state)?;
    let body = build_prompt(q, &classes);
    let url = format!("{}/v1/chat/completions", state.cfg().inference_url.trim_end_matches('/'));
    let resp = state.inner().http.post(&url).json(&body).send().await.map_err(|e| AskError::Inference(e.to_string()))?;
    let status = resp.status();
    let v: Value = resp.json().await.map_err(|e| AskError::Inference(e.to_string()))?;
    if !status.is_success() {
        return Err(AskError::Inference(format!("status {status}")));
    }
    let answer = v
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .ok_or_else(|| AskError::Inference("no choices[0].message.content in the completion".into()))?
        .to_string();
    let model = v.get("model").and_then(Value::as_str).unwrap_or(MODEL_ID).to_string();
    Ok(AskResponse { answer, model, classes_seen: classes.into_iter().map(|(c, _)| c).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BRIEF "Management API": the prompt contains neither the pseudonym, the
    /// mailbox_id, the token nor any destination host (R3, R24).
    #[test]
    fn prompt_contains_no_identifiers() {
        let pseudonym = "9f".repeat(32);
        let mailbox_id = "mbx_7c9e6679-7425-40de-944b-e07fc1f90ae7";
        let token = "tok_super_secret_bearer";
        let hosts = ["ad.doubleclick.net", "www.example.com", "scontent.xx.fbcdn.net"];
        let classes = vec![("google-ads".to_string(), 3u64), ("example.com".to_string(), 1), ("meta".to_string(), 2)];
        let body = build_prompt("What can a tracker see about me?", &classes);
        let text = body.to_string();
        assert!(!text.contains(&pseudonym));
        assert!(!text.contains(mailbox_id));
        assert!(!text.contains("mbx_"));
        assert!(!text.contains(token));
        for h in hosts {
            assert!(!text.contains(h), "host {h} leaked into the prompt");
        }
        assert!(text.contains("Classes seen: google-ads (3), example.com (1), meta (2)"));
        let keys: Vec<&String> = body.as_object().expect("obj").keys().collect();
        assert_eq!(keys, ["messages", "model"], "exactly the fields the I4 server accepts");
        assert_eq!(body["messages"].as_array().map(Vec::len), Some(2));
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][1]["role"], "user");
    }

    #[test]
    fn embedded_catalogue_and_lessons_load() {
        let cat = load_catalogue(None).expect("catalogue");
        assert!(cat.len() >= 30, "about 30 well-known domains");
        assert_eq!(cat.classify("ad.doubleclick.net").class, "google-ads");
        assert_eq!(cat.classify("www.example.com").category, "unknown");
        let lessons = load_lessons(None).expect("lessons");
        let list = lessons["lessons"].as_array().expect("array");
        assert_eq!(list.len(), 5);
        assert_eq!(list[0]["id"], 1);
        assert_eq!(list[0]["counsel_review"], "pending", "lesson 1 (warrant distinction) awaits counsel (R5)");
        assert!(list[0]["body"].as_str().is_some_and(|b| b.contains("warrant")));
        assert!(parse_catalogue("[{\"suffix\":\"a.com\",\"class\":\"a\",\"category\":\"x\"}]").is_ok(), "bare array form");
        assert!(parse_catalogue("{").is_err());
    }
}
