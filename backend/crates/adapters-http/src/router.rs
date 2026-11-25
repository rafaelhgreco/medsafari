//! Rotas HTTP: health e OpenAPI de um lado; acesso, sessão e progresso do outro.

use std::sync::Arc;

use application::modules::health::GetHealth;
use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{get, post},
};

use crate::AuthApi;
use crate::modules::auth::{
    accept_terms, access_request, logout, logout_all, require_session, session_info, signup, verify,
};
use crate::modules::health::health;
use crate::modules::progress::{record_attempt, sync_progress};
use crate::openapi::openapi;

pub fn router(use_case: Arc<GetHealth>) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api-docs/openapi.json", get(openapi))
        .with_state(use_case)
}

/// Rotas de `/api/auth/*` e `/api/progress/*`. O `bootstrap` as junta ao router de health.
pub fn auth_router(api: Arc<AuthApi>) -> Router {
    let protected = Router::new()
        .route("/api/auth/session", get(session_info))
        .route("/api/auth/terms", post(accept_terms))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/logout-all", post(logout_all))
        .route("/api/progress/sync", post(sync_progress))
        .route("/api/progress/attempts", post(record_attempt))
        .layer(from_fn_with_state(api.sessions.clone(), require_session));
    Router::new()
        .route("/api/auth/access-requests", post(access_request))
        .route("/api/auth/verify", post(verify))
        .route("/api/auth/signup", post(signup))
        .merge(protected)
        .with_state(api)
}

#[cfg(test)]
#[path = "__tests__/router.test.rs"]
mod tests;
