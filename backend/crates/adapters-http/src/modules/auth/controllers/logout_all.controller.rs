use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::error::*;
use crate::{ApiError, AuthApi, Problem, cookie};

/// Encerra todas as sessões da conta.
#[utoipa::path(
    post,
    path = "/api/auth/logout-all",
    security(("session" = [])),
    responses(
        (status = 204, description = "All sessions ended; cookie cleared"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn logout_all(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Response, ApiError> {
    api.sessions
        .logout_all(&principal)
        .await
        .map_err(session_error)?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie::clear())],
    )
        .into_response())
}

#[cfg(test)]
#[path = "__tests__/logout_all.controller.test.rs"]
mod tests;
