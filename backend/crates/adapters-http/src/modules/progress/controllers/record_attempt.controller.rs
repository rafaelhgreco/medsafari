use std::sync::Arc;

use application::modules::auth::Principal;
use application::modules::progress::RecordOutcome;
use axum::{Extension, extract::State, http::StatusCode};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::progress::dtos::*;
use crate::{ApiError, AuthApi, Problem};

/// Registra uma tentativa avulsa do usuário logado.
#[utoipa::path(
    post,
    path = "/api/progress/attempts",
    request_body = AttemptDto,
    security(("session" = [])),
    responses(
        (status = 201, description = "Attempt recorded"),
        (status = 200, description = "Attempt already existed"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Terms pending", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid attempt", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn record_attempt(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<AttemptDto>,
) -> Result<StatusCode, ApiError> {
    let outcome = api
        .record
        .execute(&principal, to_attempt(body, None)?)
        .await
        .map_err(progress_error)?;
    Ok(match outcome {
        RecordOutcome::Created => StatusCode::CREATED,
        RecordOutcome::AlreadyExisted => StatusCode::OK,
    })
}

#[cfg(test)]
#[path = "__tests__/record_attempt.controller.test.rs"]
mod tests;
