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

/// Informa um mestrado ou doutorado, em curso ou concluído.
#[utoipa::path(
    post,
    path = "/api/profile/postgraduates",
    request_body = AddPostgraduateBody,
    security(("session" = [])),
    responses(
        (status = 201, description = "Postgraduate added", body = PostgraduateDto),
        (status = 422, description = "Invalid data", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn add_postgraduate(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<AddPostgraduateBody>,
) -> Result<(StatusCode, Json<PostgraduateDto>), ApiError> {
    let added = api
        .add_postgraduate
        .execute(&principal, body.into())
        .await
        .map_err(profile_error)?;
    Ok((StatusCode::CREATED, Json((&added).into())))
}

/// Remove uma pós-graduação informada.
#[utoipa::path(
    delete,
    path = "/api/profile/postgraduates/{id}",
    params(("id" = Uuid, Path, description = "Postgraduate id")),
    security(("session" = [])),
    responses(
        (status = 204, description = "Removed"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn remove_postgraduate(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    api.remove_postgraduate
        .execute(&principal, id)
        .await
        .map_err(profile_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/postgraduate.controller.test.rs"]
mod tests;
