use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension, Json,
    extract::{Query, State},
};

use crate::error::*;
use crate::modules::profile::dtos::*;
use crate::{AccountApi, ApiError, Problem};

const DEFAULT_LIMIT: u32 = 10;

/// Cursos de Medicina da lista de referência, filtrados pelo nome.
#[utoipa::path(
    get,
    path = "/api/reference/universities",
    params(UniversityQuery),
    security(("session" = [])),
    responses(
        (status = 200, description = "Universities", body = Vec<UniversityDto>),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_universities(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Query(query): Query<UniversityQuery>,
) -> Result<Json<Vec<UniversityDto>>, ApiError> {
    let found = api
        .list_universities
        .execute(
            &principal,
            query.q.as_deref(),
            query.limit.unwrap_or(DEFAULT_LIMIT),
        )
        .await
        .map_err(profile_error)?;
    Ok(Json(found.into_iter().map(Into::into).collect()))
}

/// Especialidades médicas reconhecidas.
#[utoipa::path(
    get,
    path = "/api/reference/specialties",
    security(("session" = [])),
    responses(
        (status = 200, description = "Specialties", body = Vec<SpecialtyDto>),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_specialties(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<Vec<SpecialtyDto>>, ApiError> {
    let found = api
        .list_specialties
        .execute(&principal)
        .await
        .map_err(profile_error)?;
    Ok(Json(found.into_iter().map(Into::into).collect()))
}

#[cfg(test)]
#[path = "__tests__/reference.controller.test.rs"]
mod tests;
