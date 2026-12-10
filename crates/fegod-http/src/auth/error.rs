use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::Json;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("not authenticated")]
    Unauthenticated,
    #[error("permission denied")]
    PermissionDenied,
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("provider not configured: {0}")]
    ProviderNotConfigured(&'static str),
    #[error("oauth state mismatch")]
    StateMismatch,
    #[error("oauth flow failed: {0}")]
    OauthFlow(String),
    #[error("user not allowed")]
    NotAllowed(String),
    #[error("internal error")]
    Internal(#[from] anyhow::Error),
    #[error("database error")]
    Database(#[from] sea_orm::DbErr),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
    message: String,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let status = match &self {
            AuthError::Unauthenticated => StatusCode::UNAUTHORIZED,
            AuthError::PermissionDenied | AuthError::NotAllowed(_) => StatusCode::FORBIDDEN,
            AuthError::BadRequest(_)
            | AuthError::StateMismatch
            | AuthError::OauthFlow(_)
            | AuthError::ProviderNotConfigured(_) => StatusCode::BAD_REQUEST,
            AuthError::Internal(_) | AuthError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        if matches!(self, AuthError::Internal(_) | AuthError::Database(_)) {
            tracing::error!(error = %self, "auth error");
        } else {
            tracing::debug!(error = %self, "auth error");
        }

        let code = match &self {
            AuthError::Unauthenticated => "unauthenticated",
            AuthError::PermissionDenied => "permission_denied",
            AuthError::NotAllowed(_) => "not_allowed",
            AuthError::BadRequest(_) => "bad_request",
            AuthError::StateMismatch => "state_mismatch",
            AuthError::OauthFlow(_) => "oauth_flow_failed",
            AuthError::ProviderNotConfigured(_) => "provider_not_configured",
            AuthError::Internal(_) | AuthError::Database(_) => "internal_error",
        };

        let body = ErrorBody {
            error: code.into(),
            message: self.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

/// Used by callback handlers — on failure, redirect back to /login with an error code.
pub fn redirect_login_with_error(code: &str) -> Response {
    Redirect::to(&format!("/login?error={code}")).into_response()
}
