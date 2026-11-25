use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State};

use crate::error::*;
use crate::modules::profile::dtos::*;
use crate::{AccountApi, ApiError, ApiJson, Problem};

/// Perfil do usuário logado, com CRMs, residências e pós-graduações.
#[utoipa::path(
    get,
    path = "/api/profile",
    security(("session" = [])),
    responses(
        (status = 200, description = "The profile", body = ProfileResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn get_profile(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<ProfileResponse>, ApiError> {
    let view = api
        .get_profile
        .execute(&principal)
        .await
        .map_err(profile_error)?;
    Ok(Json(view.into()))
}

/// Substitui os dados do perfil.
#[utoipa::path(
    put,
    path = "/api/profile",
    request_body = UpdateProfileBody,
    security(("session" = [])),
    responses(
        (status = 200, description = "The saved profile", body = ProfileSummaryResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Full name locked after the CRM was verified", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid data", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn update_profile(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<UpdateProfileBody>,
) -> Result<Json<ProfileSummaryResponse>, ApiError> {
    let summary = api
        .update_profile
        .execute(&principal, body.into())
        .await
        .map_err(profile_error)?;
    Ok(Json(summary.into()))
}

#[cfg(test)]
#[path = "__tests__/profile.controller.test.rs"]
mod tests;
