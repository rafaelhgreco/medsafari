//! Rotas de acesso, sessão e termos.

pub(crate) mod access;
mod label;

use std::sync::Arc;

use axum::Router;

use crate::AuthApi;

/// Rotas de `/api/auth/*`. O `bootstrap` as junta ao router de health.
pub fn auth_router(api: Arc<AuthApi>) -> Router {
    Router::new().merge(access::routes()).with_state(api)
}
