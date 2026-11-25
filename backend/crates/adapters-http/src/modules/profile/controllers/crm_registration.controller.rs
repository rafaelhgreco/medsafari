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

/// Informa mais um CRM; o usuário pode ter vários, de UFs diferentes.
#[utoipa::path(
    post,
    path = "/api/profile/crm-registrations",
    request_body = AddCrmRegistrationBody,
    security(("session" = [])),
    responses(
        (status = 201, description = "CRM registration added", body = CrmRegistrationDto),
        (status = 409, description = "The CRM was already informed", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid number or state", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn add_crm_registration(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<AddCrmRegistrationBody>,
) -> Result<(StatusCode, Json<CrmRegistrationDto>), ApiError> {
    let added = api
        .add_crm
        .execute(&principal, &body.number, &body.uf)
        .await
        .map_err(profile_error)?;
    Ok((StatusCode::CREATED, Json((&added).into())))
}

/// Remove um CRM informado.
#[utoipa::path(
    delete,
    path = "/api/profile/crm-registrations/{id}",
    params(("id" = Uuid, Path, description = "CRM registration id")),
    security(("session" = [])),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn remove_crm_registration(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    api.remove_crm
        .execute(&principal, id)
        .await
        .map_err(profile_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/crm_registration.controller.test.rs"]
mod tests;
