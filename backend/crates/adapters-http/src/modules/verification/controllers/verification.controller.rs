use std::sync::Arc;

use application::modules::auth::Principal;
use application::modules::verification::SubmitInput;
use axum::{
    Extension, Json,
    extract::{Multipart, State, multipart::MultipartError},
    http::StatusCode,
};
use domain::modules::verification::VerificationItemType;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

use crate::error::*;
use crate::modules::verification::dtos::*;
use crate::{AccountApi, ApiError, Problem};

fn multipart_error(error: MultipartError) -> ApiError {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        payload_too_large()
    } else {
        unprocessable("Invalid Request", "The multipart body is invalid.")
    }
}

fn missing(field: &str) -> ApiError {
    unprocessable(
        "Invalid Request",
        format!("The field `{field}` is required."),
    )
}

/// Situação de cada item verificável: matrícula, especialista, CRMs, residências e pós-graduações.
#[utoipa::path(
    get,
    path = "/api/verifications",
    security(("session" = [])),
    responses(
        (status = 200, description = "Status of each item", body = Vec<VerificationItemDto>),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 403, description = "Account not active", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn list_verifications(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
) -> Result<Json<Vec<VerificationItemDto>>, ApiError> {
    let items = api
        .list_verifications
        .execute(&principal)
        .await
        .map_err(verification_error)?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

/// Envia o comprovante de um item para a fila de verificação.
#[utoipa::path(
    post,
    path = "/api/verifications",
    request_body(content = SubmitVerificationForm, content_type = "multipart/form-data"),
    security(("session" = [])),
    responses(
        (status = 201, description = "Request created as pending", body = SubmittedVerificationResponse),
        (status = 404, description = "The item belongs to another account", body = Problem, content_type = "application/problem+json"),
        (status = 409, description = "There is already a pending request", body = Problem, content_type = "application/problem+json"),
        (status = 413, description = "File larger than 5 MB", body = Problem, content_type = "application/problem+json"),
        (status = 415, description = "File is not a PDF, JPG or PNG", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid fields", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn submit_verification(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<SubmittedVerificationResponse>), ApiError> {
    let mut item_type = None;
    let mut item_id = None;
    let mut issued_at = None;
    let mut file = None;
    while let Some(field) = multipart.next_field().await.map_err(multipart_error)? {
        match field.name().unwrap_or_default() {
            "item_type" => item_type = Some(field.text().await.map_err(multipart_error)?),
            "item_id" => item_id = Some(field.text().await.map_err(multipart_error)?),
            "issued_at" => issued_at = Some(field.text().await.map_err(multipart_error)?),
            "file" => {
                let content_type = field.content_type().unwrap_or_default().to_string();
                let bytes = field.bytes().await.map_err(multipart_error)?;
                file = Some((content_type, bytes.to_vec()));
            }
            _ => {}
        }
    }
    let (content_type, bytes) = file.ok_or_else(|| missing("file"))?;
    let item_type = VerificationItemType::parse(&item_type.ok_or_else(|| missing("item_type"))?)
        .map_err(|_| unprocessable("Invalid Item Type", "The item type is not valid."))?;
    let item_id = Uuid::parse_str(item_id.ok_or_else(|| missing("item_id"))?.trim())
        .map_err(|_| unprocessable("Invalid Request", "The field `item_id` is not a valid id."))?;
    let issued_at = issued_at
        .map(|text| OffsetDateTime::parse(text.trim(), &Rfc3339))
        .transpose()
        .map_err(|_| {
            unprocessable(
                "Invalid Request",
                "The field `issued_at` must be an RFC 3339 date.",
            )
        })?;

    let id = api
        .submit_verification
        .execute(
            &principal,
            SubmitInput {
                item_type,
                item_id,
                bytes,
                content_type,
                issued_at,
            },
        )
        .await
        .map_err(verification_error)?;
    Ok((
        StatusCode::CREATED,
        Json(SubmittedVerificationResponse { id }),
    ))
}

#[cfg(test)]
#[path = "__tests__/verification.controller.test.rs"]
mod tests;
