use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension, Json,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::error::*;
use crate::modules::staff::dtos::*;
use crate::{ApiError, Problem, StaffApi};

/// Pedido, dados do perfil e CRM lado a lado.
#[utoipa::path(
    get,
    path = "/api/staff/verifications/{id}",
    params(("id" = Uuid, Path, description = "Verification id")),
    security(("session" = [])),
    responses(
        (status = 200, description = "The request under review", body = ReviewResponse),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn get_verification_review(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<Json<ReviewResponse>, ApiError> {
    let view = api
        .review
        .execute(&principal, id)
        .await
        .map_err(decision_error)?;
    Ok(Json(view.into()))
}

/// Comprovante do pedido; some depois do prazo de guarda.
#[utoipa::path(
    get,
    path = "/api/staff/verifications/{id}/file",
    params(("id" = Uuid, Path, description = "Verification id")),
    security(("session" = [])),
    responses(
        (status = 200, description = "The proof file (PDF, JPG or PNG)", content_type = "application/octet-stream"),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "No file (never sent or already purged)", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn get_verification_file(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    let file = api
        .review
        .file(&principal, id)
        .await
        .map_err(decision_error)?;
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static(file.content_type),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            ),
            (
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ),
        ],
        file.bytes,
    )
        .into_response())
}

#[cfg(test)]
#[path = "__tests__/verification_review.controller.test.rs"]
mod tests;
