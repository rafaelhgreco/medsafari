use std::sync::Arc;

use application::modules::auth::RequestAccessError;
use axum::{Json, extract::State, http::StatusCode};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::auth::dtos::*;
use crate::{ApiError, AuthApi, ClientIp, Problem};

const ACCESS_MESSAGE: &str =
    "Se este e-mail puder ser usado, enviamos um link e um código. Confira também o spam.";

/// Pede um link e um código de acesso por e-mail. A resposta é sempre a mesma.
#[utoipa::path(
    post,
    path = "/api/auth/access-requests",
    request_body = AccessRequestBody,
    responses(
        (status = 202, description = "Request accepted; same answer for any valid email", body = AcceptedResponse),
        (status = 422, description = "Invalid Email Format", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn access_request(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    ApiJson(body): ApiJson<AccessRequestBody>,
) -> Result<(StatusCode, Json<AcceptedResponse>), ApiError> {
    api.request_access
        .execute(&body.email, &ip)
        .await
        .map_err(|error| match error {
            RequestAccessError::InvalidEmail => invalid_email(),
            RequestAccessError::Infra(_) => ApiError::Internal,
        })?;
    Ok((
        StatusCode::ACCEPTED,
        Json(AcceptedResponse {
            message: ACCESS_MESSAGE.to_string(),
        }),
    ))
}

#[cfg(test)]
#[path = "__tests__/access_request.controller.test.rs"]
mod tests;
