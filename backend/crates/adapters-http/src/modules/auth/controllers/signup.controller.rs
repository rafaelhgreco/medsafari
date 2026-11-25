use std::sync::Arc;

use application::modules::auth::{AcceptedTerms, SignupError};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::auth::dtos::*;
use crate::user_agent_label::user_agent;
use crate::{ApiError, AuthApi, ClientIp, Problem, cookie};

fn signup_error(error: SignupError) -> ApiError {
    match error {
        SignupError::Gone => ApiError::problem(
            StatusCode::GONE,
            "Signup Expired",
            "The signup confirmation expired or was already used.",
        ),
        SignupError::VersionMismatch => version_mismatch(),
        SignupError::InvalidDisplayName => ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Invalid Display Name",
            "The display name must have at most 80 characters.",
        ),
        SignupError::Infra(_) => ApiError::Internal,
    }
}

/// Conclui o cadastro: aceita os termos vigentes, cria a conta e a sessão.
#[utoipa::path(
    post,
    path = "/api/auth/signup",
    request_body = SignupBody,
    responses(
        (status = 201, description = "Account created; session cookie set", body = VerifyResponse),
        (status = 410, description = "Signup confirmation expired or already used", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Version mismatch or invalid display name", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn signup(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<SignupBody>,
) -> Result<Response, ApiError> {
    let session = api
        .signup
        .execute(
            &body.signup_token,
            AcceptedTerms {
                termos: body.accepted.termos,
                privacidade: body.accepted.privacidade,
            },
            body.display_name.as_deref(),
            &ip,
            &user_agent(&headers),
        )
        .await
        .map_err(signup_error)?;
    Ok((
        StatusCode::CREATED,
        [(
            header::SET_COOKIE,
            cookie::set(&session.token, session.expires_at),
        )],
        Json(VerifyResponse::Authenticated),
    )
        .into_response())
}

#[cfg(test)]
#[path = "__tests__/signup.controller.test.rs"]
mod tests;
