use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State};

use crate::error::*;
use crate::modules::staff::dtos::*;
use crate::{ApiError, Problem, StaffApi};

/// Pedidos pendentes por ordem de chegada.
#[utoipa::path(
    get,
    path = "/api/staff/verifications",
    security(("session" = [])),
    responses(
        (status = 200, description = "Pending requests, oldest first", body = Vec<QueueItemDto>),
        (status = 403, description = "Staff only", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_verification_queue(
    State(api): State<Arc<StaffApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<Vec<QueueItemDto>>, ApiError> {
    let items = api
        .queue
        .execute(&principal)
        .await
        .map_err(decision_error)?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

#[cfg(test)]
#[path = "__tests__/verification_queue.controller.test.rs"]
mod tests;
