use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State};

use crate::error::*;
use crate::modules::badges::dtos::*;
use crate::{AccountApi, ApiError, Problem};

/// Selos ativos do usuário e o selo principal.
#[utoipa::path(
    get,
    path = "/api/badges",
    security(("session" = [])),
    responses(
        (status = 200, description = "Active badges", body = BadgesResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_badges(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<BadgesResponse>, ApiError> {
    let view = api
        .list_badges
        .execute(&principal)
        .await
        .map_err(badges_error)?;
    Ok(Json(view.into()))
}

#[cfg(test)]
#[path = "__tests__/badge.controller.test.rs"]
mod tests;
