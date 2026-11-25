use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension,
    extract::{Path, State},
    http::StatusCode,
};
use domain::modules::auth::UserId;
use uuid::Uuid;

use crate::error::*;
use crate::modules::staff::dtos::*;
use crate::{ApiError, ApiJson, Problem, StaffApi};

/// Fraude confirmada: revoga todos os selos e suspende a conta.
#[utoipa::path(
    post,
    path = "/api/staff/users/{user_id}/fraud",
    params(("user_id" = Uuid, Path, description = "Owner of the verification")),
    request_body = FraudBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Badges revoked and account suspended"),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Note missing", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn confirm_fraud(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(user_id): Path<Uuid>,
    ApiJson(body): ApiJson<FraudBody>,
) -> Result<StatusCode, ApiError> {
    api.fraud
        .execute(&principal, UserId(user_id), &body.note)
        .await
        .map_err(decision_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/fraud.controller.test.rs"]
mod tests;
