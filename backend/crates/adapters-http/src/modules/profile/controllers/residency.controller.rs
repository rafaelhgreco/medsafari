use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::error::*;
use crate::modules::profile::dtos::*;
use crate::{AccountApi, ApiError, ApiJson, Problem};

/// Informa uma residência, em curso ou concluída.
#[utoipa::path(
    post,
    path = "/api/profile/residencies",
    request_body = AddResidencyBody,
    security(("session" = [])),
    responses(
        (status = 201, description = "Residency added", body = ResidencyDto),
        (status = 422, description = "Invalid data or unknown specialty", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn add_residency(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<AddResidencyBody>,
) -> Result<(StatusCode, Json<ResidencyDto>), ApiError> {
    let added = api
        .add_residency
        .execute(&principal, body.into())
        .await
        .map_err(profile_error)?;
    Ok((StatusCode::CREATED, Json((&added).into())))
}

/// Remove uma residência informada.
#[utoipa::path(
    delete,
    path = "/api/profile/residencies/{id}",
    params(("id" = Uuid, Path, description = "Residency id")),
    security(("session" = [])),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn remove_residency(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    api.remove_residency
        .execute(&principal, id)
        .await
        .map_err(profile_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/residency.controller.test.rs"]
mod tests;
