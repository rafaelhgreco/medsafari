use std::sync::Arc;

use application::modules::auth::{AcceptedTerms, Principal, TermsError};
use axum::{Extension, extract::State, http::StatusCode};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::auth::dtos::*;
use crate::{ApiError, AuthApi, ClientIp, Problem};

/// Aceita a versão vigente dos termos. Permitido mesmo com termos pendentes.
#[utoipa::path(
    post,
    path = "/api/auth/terms",
    request_body = AcceptTermsBody,
    security(("session" = [])),
    responses(
        (status = 204, description = "Terms accepted"),
        (status = 401, description = "No valid session", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Version mismatch", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn accept_terms(
    State(api): State<Arc<AuthApi>>,
    Extension(principal): Extension<Principal>,
    ClientIp(ip): ClientIp,
    ApiJson(body): ApiJson<AcceptTermsBody>,
) -> Result<StatusCode, ApiError> {
    api.accept_terms
        .execute(
            &principal,
            AcceptedTerms {
                termos: body.accepted.termos,
                privacidade: body.accepted.privacidade,
            },
            &ip,
        )
        .await
        .map_err(|error| match error {
            TermsError::VersionMismatch => version_mismatch(),
            TermsError::Infra(_) => ApiError::Internal,
        })?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
#[path = "__tests__/accept_terms.controller.test.rs"]
mod tests;
