//! Typed API errors with their exact HTTP status codes (BRIEF "I19 mailbox
//! service"). Every refusal is a JSON body `{ "error": <code>, "message" }`;
//! the message never quotes a token, a key or an envelope so that nothing
//! secret is echoed back (R27, R67).

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

/// One refused request: the status to answer with, a stable machine code and
/// a short human message.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{status} {code}: {message}")]
pub struct ApiError {
    /// The HTTP status.
    pub status: StatusCode,
    /// A stable snake_case code for clients and tests.
    pub code: &'static str,
    /// A short explanation; never contains secrets.
    pub message: String,
}

impl ApiError {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into() }
    }

    /// 400: the body does not satisfy the contract.
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    /// 401: missing, unknown, expired or rotated-out token (R67), or a
    /// signature that does not verify (R27).
    pub fn unauthorized(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, code, message)
    }

    /// 403: a valid box token presented for another mailbox (R67).
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "wrong_mailbox", message)
    }

    /// 404: the mailbox named in the path does not exist.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }

    /// 409: the setup code cannot be used (unknown or already consumed; R68
    /// stand-in A-4, Q105).
    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, code, message)
    }

    /// 413: the serialised envelope exceeds the size bound.
    pub fn too_large(message: impl Into<String>) -> Self {
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, "envelope_too_large", message)
    }

    /// 500: a store or key failure; the detail is logged, never returned.
    pub fn internal(context: &'static str) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal", context)
    }
}

/// Convert a store failure into a 500, logging the detail server-side only.
impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        tracing::error!(error = %e, "sqlite failure");
        ApiError::internal("store failure")
    }
}

#[derive(Serialize)]
struct Body<'a> {
    error: &'a str,
    message: &'a str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(Body { error: self.code, message: &self.message })).into_response()
    }
}
