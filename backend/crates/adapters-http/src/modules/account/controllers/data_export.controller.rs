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
use crate::modules::account::dtos::*;
use crate::{AccountApi, ApiError, Problem};

/// Pede a exportação dos dados pessoais; o link chega por e-mail e vale 7 dias.
#[utoipa::path(
    post,
    path = "/api/account/exports",
    security(("session" = [])),
    responses(
        (status = 202, description = "Export generated", body = ExportRequestedResponse),
        (status = 429, description = "Another export was requested in the last 24 hours", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn request_data_export(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<(StatusCode, Json<ExportRequestedResponse>), ApiError> {
    let id = api
        .request_export
        .execute(&principal)
        .await
        .map_err(account_error)?;
    Ok((StatusCode::ACCEPTED, Json(ExportRequestedResponse { id })))
}

/// Baixa o arquivo JSON; só o dono, logado, e dentro da validade.
#[utoipa::path(
    get,
    path = "/api/account/exports/{id}/download",
    params(("id" = Uuid, Path, description = "Export id")),
    security(("session" = [])),
    responses(
        (status = 200, description = "The JSON document", content_type = "application/json"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 404, description = "Unknown, expired or from another account", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn download_data_export(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    let bytes = api
        .download_export
        .execute(&principal, id)
        .await
        .map_err(account_error)?;
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"meus-dados.json\""),
            ),
        ],
        bytes,
    )
        .into_response())
}

#[cfg(test)]
#[path = "__tests__/data_export.controller.test.rs"]
mod tests;
