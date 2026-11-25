use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::error::*;
use crate::modules::notifications::dtos::*;
use crate::{AccountApi, ApiError, Problem};

const DEFAULT_LIMIT: u32 = 20;

/// Avisos do site, do mais novo para o mais antigo.
#[utoipa::path(
    get,
    path = "/api/notifications",
    params(NotificationQuery),
    security(("session" = [])),
    responses(
        (status = 200, description = "Notifications", body = Vec<NotificationDto>),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_notifications(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Query(query): Query<NotificationQuery>,
) -> Result<Json<Vec<NotificationDto>>, ApiError> {
    let found = api
        .list_notifications
        .execute(&principal, query.limit.unwrap_or(DEFAULT_LIMIT))
        .await
        .map_err(notification_error)?;
    Ok(Json(found.into_iter().map(Into::into).collect()))
}

/// Marca um aviso como lido.
#[utoipa::path(
    post,
    path = "/api/notifications/{id}/read",
    params(("id" = Uuid, Path, description = "Notification id")),
    security(("session" = [])),
    responses(
        (status = 204, description = "Marked as read"),
        (status = 404, description = "Not found", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn mark_notification_read(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    api.mark_notification_read
        .execute(&principal, id)
        .await
        .map_err(notification_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/notification.controller.test.rs"]
mod tests;
