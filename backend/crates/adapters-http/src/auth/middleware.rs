//! Autentica pela sessão do cookie e entrega o `Principal` aos handlers.
//! A decisão de permitir ou não um recurso (ex.: termos pendentes) fica nos casos de uso.

use std::sync::Arc;

use application::SessionError;
use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};

use crate::{ApiError, AuthApi, cookie};

pub(super) fn unauthenticated() -> ApiError {
    ApiError::problem(
        StatusCode::UNAUTHORIZED,
        "Unauthenticated",
        "A valid session is required.",
    )
}

pub(super) async fn require_session(
    State(api): State<Arc<AuthApi>>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = cookie::read(request.headers()).ok_or_else(unauthenticated)?;
    let principal = api
        .sessions
        .authenticate(&token)
        .await
        .map_err(|error| match error {
            SessionError::Unauthenticated => unauthenticated(),
            SessionError::Infra(_) => ApiError::Internal,
        })?;
    request.extensions_mut().insert(principal);
    Ok(next.run(request).await)
}
