use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State, http::StatusCode};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::progress::dtos::*;
use crate::{ApiError, AuthApi, Problem};

/// Grava as tentativas novas (idempotente por `attempt_id`) e devolve o progresso completo.
#[utoipa::path(
    post,
    path = "/api/progress/sync",
    request_body = SyncBody,
    security(("session" = [])),
    responses(
        (status = 200, description = "Full progress of the account", body = SyncResponse),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Terms pending", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid body, unsupported schema or batch too large", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn sync_progress(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<SyncBody>,
) -> Result<Json<SyncResponse>, ApiError> {
    if body.schema_version != SCHEMA_VERSION {
        return Err(ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Unsupported Schema Version",
            "Only schema_version 1 is supported.",
        ));
    }
    let attempts = body
        .attempts
        .into_iter()
        .map(|dto| to_attempt(dto, Some(body.device_id)))
        .collect::<Result<Vec<_>, _>>()?;
    let all = api
        .sync
        .execute(&principal, attempts)
        .await
        .map_err(progress_error)?;
    Ok(Json(SyncResponse {
        schema_version: SCHEMA_VERSION,
        attempts: all.into_iter().map(to_dto).collect::<Result<_, _>>()?,
    }))
}

#[cfg(test)]
#[path = "__tests__/sync_progress.controller.test.rs"]
mod tests;
