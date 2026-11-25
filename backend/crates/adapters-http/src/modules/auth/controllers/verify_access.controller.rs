use std::sync::Arc;

use application::modules::auth::{Credential, VerifyError, VerifyOutcome};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::error::*;
use crate::json::ApiJson;
use crate::modules::auth::dtos::*;
use crate::user_agent_label::user_agent;
use crate::{ApiError, AuthApi, ClientIp, Problem, cookie};

fn rfc3339(moment: OffsetDateTime) -> Result<String, ApiError> {
    moment.format(&Rfc3339).map_err(|_| ApiError::Internal)
}

fn verify_error(error: VerifyError) -> ApiError {
    match error {
        VerifyError::Gone => ApiError::problem(
            StatusCode::GONE,
            "Access Expired Or Used",
            "This access link or code has expired or was already used.",
        ),
        VerifyError::WrongCode { remaining } => invalid_code().with_attempts_remaining(remaining),
        VerifyError::InvalidCode => invalid_code(),
        VerifyError::InvalidEmail => invalid_email(),
        VerifyError::TooManyAttempts => ApiError::problem(
            StatusCode::TOO_MANY_REQUESTS,
            "Too Many Attempts",
            "Too many code attempts. Try again later.",
        ),
        VerifyError::AccountSuspended => ApiError::problem(
            StatusCode::FORBIDDEN,
            "Account Suspended",
            "This account is suspended. Contact support.",
        ),
        VerifyError::Infra(_) => ApiError::Internal,
    }
}

/// Confirma o acesso pelo link ou pelo código. Cria a sessão ou pede o aceite dos termos.
#[utoipa::path(
    post,
    path = "/api/auth/verify",
    request_body = VerifyBody,
    responses(
        (status = 200, description = "Authenticated (Set-Cookie) or terms required", body = VerifyResponse),
        (status = 410, description = "Access already used or expired", body = Problem, content_type = "application/problem+json"),
        (status = 422, description = "Invalid code or request; may carry attempts_remaining", body = Problem, content_type = "application/problem+json"),
        (status = 429, description = "Too many code attempts from this address", body = Problem, content_type = "application/problem+json")
    )
)]
pub(crate) async fn verify(
    State(api): State<Arc<AuthApi>>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    ApiJson(body): ApiJson<VerifyBody>,
) -> Result<Response, ApiError> {
    let credential = match body {
        VerifyBody {
            token: Some(token), ..
        } => Credential::Token(token),
        VerifyBody {
            email: Some(email),
            code: Some(code),
            ..
        } => Credential::Code { email, code },
        _ => {
            return Err(ApiError::problem(
                StatusCode::UNPROCESSABLE_ENTITY,
                "Invalid Request",
                "Send either a token or an email with a code.",
            ));
        }
    };
    let outcome = api
        .verify
        .execute(credential, &ip, &user_agent(&headers))
        .await
        .map_err(verify_error)?;
    match outcome {
        VerifyOutcome::Authenticated(session) => Ok((
            StatusCode::OK,
            [(
                header::SET_COOKIE,
                cookie::set(&session.token, session.expires_at),
            )],
            Json(VerifyResponse::Authenticated),
        )
            .into_response()),
        VerifyOutcome::TermsRequired {
            signup_token,
            expires_at,
            terms,
        } => Ok(Json(VerifyResponse::TermsRequired {
            signup_token,
            expires_at: rfc3339(expires_at)?,
            terms: TermsDto {
                termos: terms.termos.as_str().to_string(),
                privacidade: terms.privacidade.as_str().to_string(),
            },
        })
        .into_response()),
    }
}

#[cfg(test)]
#[path = "__tests__/verify_access.controller.test.rs"]
mod tests;
