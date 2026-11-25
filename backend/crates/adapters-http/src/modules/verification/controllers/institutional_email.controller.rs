use std::sync::Arc;

use application::modules::auth::Principal;
use axum::{Extension, Json, extract::State, http::StatusCode};

use crate::error::*;
use crate::modules::verification::dtos::*;
use crate::{AccountApi, ApiError, ApiJson, Problem};

/// Envia um código de 6 dígitos para o e-mail institucional da universidade do perfil.
#[utoipa::path(
    post,
    path = "/api/verifications/institutional-email",
    request_body = RequestInstitutionalCodeBody,
    security(("session" = [])),
    responses(
        (status = 202, description = "Code sent"),
        (status = 409, description = "Domain not listed: send an enrollment proof instead", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid email, wrong university or no listed university in the profile", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn request_institutional_code(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<RequestInstitutionalCodeBody>,
) -> Result<StatusCode, ApiError> {
    api.request_institutional_code
        .execute(&principal, &body.email)
        .await
        .map_err(verification_error)?;
    Ok(StatusCode::ACCEPTED)
}

/// Confirma o código e aprova a matrícula, concedendo o selo de Estudante.
#[utoipa::path(
    post,
    path = "/api/verifications/institutional-email/confirm",
    request_body = ConfirmInstitutionalCodeBody,
    security(("session" = [])),
    responses(
        (status = 200, description = "Enrollment verified", body = InstitutionalConfirmedResponse),
        (status = 410, description = "Code expired or already used", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Wrong code (with attempts remaining) or missing graduation year", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Too many wrong codes", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn confirm_institutional_code(
    State(api): State<Arc<AccountApi>>,
    Extension(principal): Extension<Principal>,
    ApiJson(body): ApiJson<ConfirmInstitutionalCodeBody>,
) -> Result<Json<InstitutionalConfirmedResponse>, ApiError> {
    api.confirm_institutional_code
        .execute(&principal, &body.email, &body.code)
        .await
        .map_err(verification_error)?;
    Ok(Json(InstitutionalConfirmedResponse { status: "approved" }))
}

#[cfg(test)]
#[path = "__tests__/institutional_email.controller.test.rs"]
mod tests;
