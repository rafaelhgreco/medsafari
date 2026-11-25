//! Autentica pela sessão do cookie e entrega o `Principal` aos handlers.
//! A decisão de permitir ou não um recurso (ex.: termos pendentes) fica nos casos de uso.

use std::sync::Arc;

use application::modules::auth::{SessionError, SessionService};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};

use crate::error::unauthenticated;
use crate::{ApiError, cookie};

pub(crate) async fn require_session(
    State(sessions): State<Arc<SessionService>>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = cookie::read(request.headers()).ok_or_else(unauthenticated)?;
    let principal = sessions
        .authenticate(&token)
        .await
        .map_err(|error| match error {
            SessionError::Unauthenticated => unauthenticated(),
            SessionError::Infra(_) => ApiError::Internal,
        })?;
    request.extensions_mut().insert(principal);
    Ok(next.run(request).await)
}

#[cfg(test)]
#[path = "__tests__/require_session.middleware.test.rs"]
mod tests;
