use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State, http::StatusCode};
use domain::modules::auth::DocumentVersion;
use domain::modules::privacy::DisplayMode;

use crate::error::*;
use crate::modules::privacy::dtos::*;
use crate::{AccountApi, ApiError, ApiJson, ClientIp, Problem};

/// Prévia de como o autor aparece em cada modo.
#[utoipa::path(
    get,
    path = "/api/privacy/preview",
    security(("session" = [])),
    responses(
        (status = 200, description = "Both modes", body = DisplayPreviewResponse),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn preview_display(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<DisplayPreviewResponse>, ApiError> {
    let preview = api
        .preview_display
        .execute(&principal)
        .await
        .map_err(privacy_error)?;
    Ok(Json(preview.into()))
}

/// Troca o modo de exibição; o público exige o aceite da versão vigente do termo.
#[utoipa::path(
    put,
    path = "/api/privacy/display-mode",
    request_body = SetDisplayModeBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Mode changed"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Unknown mode or terms not accepted", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn set_display_mode(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ClientIp(ip): ClientIp,
    ApiJson(body): ApiJson<SetDisplayModeBody>,
) -> Result<StatusCode, ApiError> {
    let mode = DisplayMode::parse(&body.mode)
        .ok_or_else(|| unprocessable("Invalid Mode", "The mode must be `publico` or `oculto`."))?;
    let accepted = body
        .accepted_public_display_terms
        .as_deref()
        .and_then(|version| DocumentVersion::new(version).ok());
    api.set_display_mode
        .execute(&principal, mode, accepted, &ip)
        .await
        .map_err(privacy_error)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/privacy.controller.test.rs"]
mod tests;
