//! The portal's typed error, rendered as a page (or JSON under `/api/`). Hard rule 4: no
//! message ever carries a token, a mailbox id, a pseudonym, a password or a processor
//! detail; upstream failures become one of a few fixed sentences.

use crate::adapters::{HostingError, ProcessorError};
use crate::store::StoreError;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use serde_json::json;

/// Everything a handler can fail with.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Not logged in: 303 to `/login?next=…` (or 401 JSON under `/api/`).
    #[error("login required")]
    LoginRequired {
        /// Where to come back to.
        next: String,
        /// Answer JSON instead of redirecting.
        json: bool,
    },
    /// Logged in but not allowed (admin pages, CSRF).
    #[error("{0}")]
    Forbidden(&'static str),
    /// No such page or record.
    #[error("not found")]
    NotFound,
    /// The request cannot be honoured as given (our own wording only).
    #[error("{0}")]
    BadRequest(String),
    /// The action does not apply in the current state.
    #[error("{0}")]
    Conflict(String),
    /// The hosting controller failed.
    #[error("the hosting service did not answer as expected")]
    Hosting(#[source] HostingError),
    /// The payment processor failed.
    #[error("the payment processor did not answer as expected")]
    Processor(#[source] ProcessorError),
    /// The store or another internal part failed.
    #[error("internal error")]
    Internal(String),
}

impl AppError {
    /// HTTP status.
    pub fn status(&self) -> StatusCode {
        match self {
            Self::LoginRequired { json: true, .. } => StatusCode::UNAUTHORIZED,
            Self::LoginRequired { .. } => StatusCode::SEE_OTHER,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Hosting(_) | Self::Processor(_) => StatusCode::BAD_GATEWAY,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            Self::LoginRequired { .. } => "login_required",
            Self::Forbidden(_) => "forbidden",
            Self::NotFound => "not_found",
            Self::BadRequest(_) => "bad_request",
            Self::Conflict(_) => "conflict",
            Self::Hosting(_) => "hosting_unavailable",
            Self::Processor(_) => "processor_unavailable",
            Self::Internal(_) => "internal",
        }
    }
}

impl From<StoreError> for AppError {
    fn from(e: StoreError) -> Self {
        tracing::error!(error = %e, "store failure");
        Self::Internal("store".to_owned())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        tracing::error!(error = %e, "sqlite failure");
        Self::Internal("sqlite".to_owned())
    }
}

impl From<HostingError> for AppError {
    fn from(e: HostingError) -> Self {
        tracing::warn!(error = %e, "hosting failure");
        Self::Hosting(e)
    }
}

impl From<ProcessorError> for AppError {
    fn from(e: ProcessorError) -> Self {
        tracing::warn!(error = %e, "processor failure");
        Self::Processor(e)
    }
}

impl From<crate::auth::AuthError> for AppError {
    fn from(e: crate::auth::AuthError) -> Self {
        tracing::error!(error = %e, "auth failure");
        Self::Internal("auth".to_owned())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match &self {
            AppError::LoginRequired { json: true, .. } => {
                (StatusCode::UNAUTHORIZED, Json(json!({ "error": "login_required", "message": "log in first" }))).into_response()
            }
            AppError::LoginRequired { next, .. } => {
                let target = match crate::auth::safe_next(Some(next)) {
                    Some(n) if n != "/" => format!("/login?next={}", urlencode(&n)),
                    _ => "/login".to_owned(),
                };
                Redirect::to(&target).into_response()
            }
            _ => {
                let status = self.status();
                let body = crate::views::error_page(status, self.code(), &self.to_string());
                (status, body).into_response()
            }
        }
    }
}

/// Minimal percent-encoding for a path put into a query string.
pub fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
