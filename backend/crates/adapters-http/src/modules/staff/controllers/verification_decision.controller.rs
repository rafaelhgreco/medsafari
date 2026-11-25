use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension,
    extract::{Path, State},
    http::StatusCode,
};
use domain::modules::verification::RejectionReason;
use uuid::Uuid;

use crate::error::*;
use crate::modules::staff::dtos::*;
use crate::{ApiError, ApiJson, Problem, StaffApi};

/// Aprova o pedido depois das conferências da curadoria e concede os selos.
#[utoipa::path(
    post,
    path = "/api/staff/verifications/{id}/approve",
    params(("id" = Uuid, Path, description = "Verification id")),
    request_body = ApproveBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Approved; badges granted"),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "CRM conflict, CFM lookup not completed or already decided", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Inactive CRM, name mismatch, expired declaration or not eligible", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn approve_verification(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<ApproveBody>,
) -> Result<StatusCode, ApiError> {
    api.decide
        .approve(&principal, id, body.into())
        .await
        .map_err(decision_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Recusa o pedido com um motivo da lista.
#[utoipa::path(
    post,
    path = "/api/staff/verifications/{id}/reject",
    params(("id" = Uuid, Path, description = "Verification id")),
    request_body = RejectBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Rejected"),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Already decided", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Reason missing or not in the list", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn reject_verification(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<RejectBody>,
) -> Result<StatusCode, ApiError> {
    principal_is_staff(&principal)?;
    let reason = RejectionReason::parse(&body.reason).map_err(|_| {
        unprocessable(
            "Invalid Reason",
            "Choose a reason from the list: ilegivel, documento_vencido, nome_diferente, documento_nao_aceito or outro.",
        )
    })?;
    api.decide
        .reject(&principal, id, reason)
        .await
        .map_err(decision_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Revoga uma verificação aprovada e os selos que nasceram dela.
#[utoipa::path(
    post,
    path = "/api/staff/verifications/{id}/revoke",
    params(("id" = Uuid, Path, description = "Verification id")),
    request_body = RevokeBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Revoked; the user was notified"),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "Only an approved verification can be revoked", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Reason missing", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn revoke_verification(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
    ApiJson(body): ApiJson<RevokeBody>,
) -> Result<StatusCode, ApiError> {
    api.revoke
        .execute(
            &principal,
            id,
            &body.reason,
            body.observed_status.as_deref(),
        )
        .await
        .map_err(decision_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Um motivo inválido só deve virar 422 para quem pode decidir; os demais recebem 403.
fn principal_is_staff(principal: &Principal) -> Result<(), ApiError> {
    principal.require_staff().map_err(access_error)
}

#[cfg(test)]
#[path = "__tests__/verification_decision.controller.test.rs"]
mod tests;
