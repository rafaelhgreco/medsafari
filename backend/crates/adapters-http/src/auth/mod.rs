//! Rotas de acesso, sessão e termos.

pub(crate) mod access;
mod label;
mod middleware;
pub(crate) mod session;

use std::sync::Arc;

use axum::{Router, http::StatusCode, middleware::from_fn_with_state};

use crate::{ApiError, AuthApi};

pub(crate) fn version_mismatch() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Terms Version Mismatch",
        "The accepted versions are not the current ones.",
    )
}

/// Rotas de `/api/auth/*`. O `bootstrap` as junta ao router de health.
pub fn auth_router(api: Arc<AuthApi>) -> Router {
    let protected = session::routes()
        .merge(crate::progress::routes())
        .layer(from_fn_with_state(api.clone(), middleware::require_session));
    Router::new()
        .merge(access::routes())
        .merge(protected)
        .with_state(api)
}
