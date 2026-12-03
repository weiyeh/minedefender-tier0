//! `md-inference-sim` — the I4 inference service for Phase 1, as a simulator.
//!
//! TOPOLOGY §4 I4: `openapi` kind, OpenAI-compatible completions, device-internal at Tier 1
//! and a shared host service at Tier 0. Contract: `contracts/I4/openapi.yaml`.
//!
//! R3: the model runs on the box (here: on the Tier 0 host, local network only).
//! R51: one inference service per hardware profile; this is the Tier 0 shared one.
//! A-9: there is no LLM agent in Phase 1; this service answers every completion with a
//! fixed privacy lesson plus the connection-class names it finds in the last user message.
//!
//! Privacy contract (R3, R21, R24): no customer identity in prompts or queue metadata, and
//! nothing of the prompt is ever logged. The only `info` log line carries the request count.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Service name reported by `GET /healthz`.
pub const SERVICE_NAME: &str = "md-inference-sim";
/// The only model this simulator serves (I4 contract `Model.id`).
pub const MODEL_ID: &str = "md-canned-1";
/// The fixed privacy lesson every completion starts with (R21: what metadata reveals).
pub const LESSON: &str = "Connection metadata alone - which hosts you reach, when, how often and how many bytes move - is enough for a tracker to reconstruct your routine; this proxy records only that metadata and never looks inside your traffic.";
/// Largest request body accepted, in bytes (I4 `ChatMessage.content` is at most 64 KiB; 64 messages).
pub const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

/// Every environment variable of the service as a field, with defaults.
///
/// `MD_BIND` (default `0.0.0.0:8102`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Socket address the binary listens on (`MD_BIND`).
    pub bind: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind: "0.0.0.0:8102".to_owned(),
        }
    }
}

impl Config {
    /// Read the configuration from the `MD_*` environment, falling back to the defaults.
    pub fn from_env() -> Self {
        let defaults = Self::default();
        Self {
            bind: std::env::var("MD_BIND").unwrap_or(defaults.bind),
        }
    }
}

/// Shared state: only a request counter. Nothing from any prompt is retained (R24).
#[derive(Debug, Clone, Default)]
pub struct AppState {
    requests: Arc<AtomicU64>,
}

impl AppState {
    /// Number of completion requests served since start.
    pub fn requests_served(&self) -> u64 {
        self.requests.load(Ordering::Relaxed)
    }
}

/// One chat message in the OpenAI request shape (I4 `ChatMessage`; closed schema).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ChatMessage {
    /// `system`, `user` or `assistant`.
    pub role: String,
    /// The message text.
    pub content: String,
}

/// The OpenAI request shape (I4 `ChatCompletionRequest`; closed schema).
///
/// `model`, `temperature`, `max_tokens` and `stream` are accepted for compatibility and ignored:
/// the answer always comes from [`MODEL_ID`] and is never streamed.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ChatCompletionRequest {
    #[serde(default)]
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub temperature: Option<f64>,
    #[serde(default)]
    pub max_tokens: Option<u64>,
    #[serde(default)]
    pub stream: Option<bool>,
}

/// Token accounting in the OpenAI response shape (I4 `Usage`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
}

/// One choice in the OpenAI response shape (I4 `Choice`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Choice {
    pub index: u64,
    pub message: ChatMessage,
    pub finish_reason: String,
}

/// The OpenAI response shape (I4 `ChatCompletionResponse`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChatCompletionResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

/// Why a request was refused. Typed so no serde detail (which can quote the input) leaks out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    /// Body is not valid JSON or does not match the closed `ChatCompletionRequest` schema.
    Malformed,
    /// `messages` is empty.
    NoMessages,
}

impl RequestError {
    fn message(self) -> &'static str {
        match self {
            Self::Malformed => "malformed request body: expected the I4 ChatCompletionRequest shape",
            Self::NoMessages => "messages must contain at least one message",
        }
    }
}

impl IntoResponse for RequestError {
    fn into_response(self) -> Response {
        let body = json!({ "error": { "message": self.message(), "type": "invalid_request_error" } });
        (StatusCode::BAD_REQUEST, Json(body)).into_response()
    }
}

/// Parse a request body into the closed request shape without echoing any of it (R24).
pub fn parse_request(body: &[u8]) -> Result<ChatCompletionRequest, RequestError> {
    let req: ChatCompletionRequest =
        serde_json::from_slice(body).map_err(|_| RequestError::Malformed)?;
    if req.messages.is_empty() {
        return Err(RequestError::NoMessages);
    }
    Ok(req)
}

/// Extract connection-class names from a text: words that end in a TLD-like suffix
/// (`doubleclick.net`, `facebook.com`, `metrics.apple.com`), lower-cased, de-duplicated,
/// in order of first appearance. Surrounding punctuation is stripped; a bare word or a
/// number such as `3.14` is not a class.
pub fn extract_class_names(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for raw in text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '\'' | '<' | '>'))
    {
        let token = raw.trim_matches(|c: char| !c.is_ascii_alphanumeric()).to_ascii_lowercase();
        if looks_like_domain(&token) && !found.contains(&token) {
            found.push(token);
        }
    }
    found
}

/// `label(.label)+` where every label is `[a-z0-9-]+` not starting or ending in `-`, and
/// the last label is alphabetic and at least two characters long.
fn looks_like_domain(token: &str) -> bool {
    let labels: Vec<&str> = token.split('.').collect();
    if labels.len() < 2 {
        return false;
    }
    let Some(tld) = labels.last() else {
        return false;
    };
    if tld.len() < 2 || !tld.chars().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    labels.iter().all(|label| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    })
}

/// Build the canned completion text: the fixed lesson plus the class names found in the
/// last user message (A-9). The text is derived only from that message, never retained.
pub fn canned_content(req: &ChatCompletionRequest) -> String {
    let last_user = req.messages.iter().rev().find(|m| m.role == "user");
    let classes = last_user.map(|m| extract_class_names(&m.content)).unwrap_or_default();
    if classes.is_empty() {
        LESSON.to_owned()
    } else {
        format!(
            "{LESSON} Classes mentioned in your question: {}.",
            classes.join(", ")
        )
    }
}

fn count_words(messages: &[ChatMessage]) -> u64 {
    messages
        .iter()
        .map(|m| m.content.split_whitespace().count() as u64)
        .sum()
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Build the full OpenAI-shaped response for a parsed request.
pub fn complete(req: &ChatCompletionRequest) -> ChatCompletionResponse {
    let content = canned_content(req);
    let completion_tokens = content.split_whitespace().count() as u64;
    let prompt_tokens = count_words(&req.messages);
    ChatCompletionResponse {
        id: format!("chatcmpl-{}", uuid::Uuid::new_v4()),
        object: "chat.completion".to_owned(),
        created: unix_now(),
        model: MODEL_ID.to_owned(),
        choices: vec![Choice {
            index: 0,
            message: ChatMessage {
                role: "assistant".to_owned(),
                content,
            },
            finish_reason: "stop".to_owned(),
        }],
        usage: Usage {
            prompt_tokens,
            completion_tokens,
            total_tokens: prompt_tokens + completion_tokens,
        },
    }
}

/// `POST /v1/chat/completions` (I4 `createChatCompletion`, scheme `localOnly`).
///
/// R24: nothing of the body is logged; only the running request count reaches `info`.
async fn chat_completions(State(state): State<AppState>, body: Bytes) -> Response {
    let req = match parse_request(&body) {
        Ok(req) => req,
        Err(err) => return err.into_response(),
    };
    let response = complete(&req);
    let served = state.requests.fetch_add(1, Ordering::Relaxed) + 1;
    tracing::info!(requests_served = served, "chat completion served");
    (StatusCode::OK, Json(response)).into_response()
}

/// `GET /v1/models` (I4 `listModels`, scheme `localOnly`).
async fn list_models() -> Json<Value> {
    Json(json!({
        "object": "list",
        "data": [ { "id": MODEL_ID, "object": "model", "owned_by": "minedefender" } ]
    }))
}

/// `GET /healthz` → `{"status":"ok","service":"md-inference-sim","version":"<crate version>"}`.
async fn healthz() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": SERVICE_NAME,
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// The I4 router: `POST /v1/chat/completions`, `GET /v1/models`, `GET /healthz`.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/chat/completions", post(chat_completions))
        .route("/v1/models", get(list_models))
        .route("/healthz", get(healthz))
        .layer(axum::extract::DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(state)
}

/// Serve the router on an already-bound listener until the task is cancelled.
///
/// `cfg` is accepted for signature uniformity with the other services (BRIEF "Workspace
/// layout"); the simulator has no per-request configuration beyond its bind address, which the
/// caller has already used to create `listener`.
pub async fn serve(cfg: Config, listener: tokio::net::TcpListener) -> anyhow::Result<()> {
    let local = listener.local_addr()?;
    tracing::info!(service = SERVICE_NAME, bind = %cfg.bind, listening = %local, "serving I4 canned completions");
    axum::serve(listener, router(AppState::default())).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request};
    use tower::ServiceExt;

    async fn call(app: Router, req: Request<Body>) -> (StatusCode, Value, String) {
        let resp = app.oneshot(req).await.expect("router answers");
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.expect("body");
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, text)
    }

    fn post_json(body: &str) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/v1/chat/completions")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .expect("request")
    }

    fn get(uri: &str) -> Request<Body> {
        Request::builder().uri(uri).body(Body::empty()).expect("request")
    }

    #[tokio::test]
    async fn healthz_reports_service_and_version() {
        let (status, json, _) = call(router(AppState::default()), get("/healthz")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["status"], "ok");
        assert_eq!(json["service"], SERVICE_NAME);
        assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    }

    #[tokio::test]
    async fn models_lists_the_canned_model() {
        let (status, json, _) = call(router(AppState::default()), get("/v1/models")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["object"], "list");
        assert_eq!(json["data"][0]["id"], MODEL_ID);
        assert_eq!(json["data"][0]["object"], "model");
    }

    #[tokio::test]
    async fn completion_has_the_openai_shape_and_echoes_classes() {
        let state = AppState::default();
        let body = r#"{"model":"anything","messages":[
            {"role":"system","content":"You are a privacy tutor."},
            {"role":"user","content":"What do doubleclick.net and Facebook.com see? Also metrics.apple.com, 12 connections."}
        ],"temperature":0.2,"stream":false}"#;
        let (status, json, _) = call(router(state.clone()), post_json(body)).await;
        assert_eq!(status, StatusCode::OK);
        assert!(json["id"].as_str().is_some_and(|id| id.starts_with("chatcmpl-")));
        assert_eq!(json["object"], "chat.completion");
        assert_eq!(json["model"], MODEL_ID);
        assert!(json["created"].as_u64().is_some_and(|c| c > 0));
        assert_eq!(json["choices"][0]["index"], 0);
        assert_eq!(json["choices"][0]["finish_reason"], "stop");
        assert_eq!(json["choices"][0]["message"]["role"], "assistant");
        let content = json["choices"][0]["message"]["content"].as_str().expect("content");
        assert!(content.starts_with(LESSON));
        assert!(content.contains("doubleclick.net, facebook.com, metrics.apple.com"));
        let usage = &json["usage"];
        assert!(usage["prompt_tokens"].as_u64().is_some_and(|n| n > 0));
        assert!(usage["completion_tokens"].as_u64().is_some_and(|n| n > 0));
        assert_eq!(
            usage["total_tokens"].as_u64(),
            Some(usage["prompt_tokens"].as_u64().unwrap_or(0) + usage["completion_tokens"].as_u64().unwrap_or(0))
        );
        assert_eq!(state.requests_served(), 1);
    }

    #[tokio::test]
    async fn completion_without_classes_is_just_the_lesson() {
        let body = r#"{"messages":[{"role":"user","content":"what can a tracker see?"}]}"#;
        let (status, json, _) = call(router(AppState::default()), post_json(body)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["choices"][0]["message"]["content"], LESSON);
    }

    #[tokio::test]
    async fn empty_messages_is_refused_with_400() {
        let (status, json, _) = call(router(AppState::default()), post_json(r#"{"messages":[]}"#)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["error"]["type"], "invalid_request_error");
    }

    #[tokio::test]
    async fn malformed_body_is_refused_without_echoing_it() {
        let secret = "SECRET-7f3a9c";
        let body = format!(
            r#"{{"messages":[{{"role":"user","content":"{secret}"}}],"not_in_contract":"{secret}"}}"#
        );
        let (status, json, text) = call(router(AppState::default()), post_json(&body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["error"]["type"], "invalid_request_error");
        assert!(!text.contains(secret), "error body must not echo the request");
        assert!(!text.contains("not_in_contract"));

        let (status, _, text) = call(router(AppState::default()), post_json("{not json")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!text.contains("not json"));
    }

    #[tokio::test]
    async fn unknown_route_is_404() {
        let (status, _, _) = call(router(AppState::default()), get("/v1/embeddings")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn class_extraction_handles_case_punctuation_and_noise() {
        let classes = extract_class_names(
            "Seen: DoubleClick.net, (facebook.com) and 'metrics.apple.com'. Not: e.g. 3.14 localhost x.y a-.com doubleclick.net",
        );
        assert_eq!(classes, vec!["doubleclick.net", "facebook.com", "metrics.apple.com"]);
    }

    #[test]
    fn config_default_matches_the_brief() {
        assert_eq!(Config::default().bind, "0.0.0.0:8102");
    }

    #[test]
    fn parse_request_is_typed() {
        assert_eq!(parse_request(b"[]"), Err(RequestError::Malformed));
        assert_eq!(parse_request(br#"{"messages":[]}"#), Err(RequestError::NoMessages));
        let ok = parse_request(br#"{"messages":[{"role":"user","content":"hi"}],"max_tokens":5}"#);
        assert!(ok.is_ok());
    }
}
