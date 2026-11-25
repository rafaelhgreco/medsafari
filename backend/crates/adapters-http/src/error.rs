use application::modules::auth::{AccessError, SessionError};
use application::modules::badges::BadgesAppError;
use application::modules::health::GetHealthError;
use application::modules::profile::ProfileAppError;
use application::modules::progress::ProgressError;
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// Corpo de erro no formato RFC 7807.
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    pub detail: String,
    /// Tentativas de código que ainda restam (só em erro de código).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempts_remaining: Option<u8>,
}

/// Erro de API: vira `application/problem+json`. A causa interna nunca vai ao cliente.
#[derive(Debug)]
pub enum ApiError {
    Problem {
        status: StatusCode,
        title: &'static str,
        detail: String,
        attempts_remaining: Option<u8>,
    },
    Internal,
}

impl ApiError {
    pub fn problem(status: StatusCode, title: &'static str, detail: impl Into<String>) -> Self {
        Self::Problem {
            status,
            title,
            detail: detail.into(),
            attempts_remaining: None,
        }
    }

    pub fn with_attempts_remaining(mut self, remaining: u8) -> Self {
        if let Self::Problem {
            attempts_remaining, ..
        } = &mut self
        {
            *attempts_remaining = Some(remaining);
        }
        self
    }
}

impl From<GetHealthError> for ApiError {
    fn from(_: GetHealthError) -> Self {
        Self::Internal
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, title, detail, attempts_remaining) = match self {
            Self::Problem {
                status,
                title,
                detail,
                attempts_remaining,
            } => (status, title, detail, attempts_remaining),
            // O detalhe é fixo de propósito: a causa interna não pode vazar para o cliente.
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error",
                "The server could not complete the request.".to_string(),
                None,
            ),
        };
        let problem = Problem {
            kind: "about:blank".to_string(),
            title: title.to_string(),
            status: status.as_u16(),
            detail,
            attempts_remaining,
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}

pub(crate) fn forbidden(title: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::problem(StatusCode::FORBIDDEN, title, detail)
}

pub(crate) fn not_found(title: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::problem(StatusCode::NOT_FOUND, title, detail)
}

pub(crate) fn conflict(title: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::problem(StatusCode::CONFLICT, title, detail)
}

pub(crate) fn unprocessable(title: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::problem(StatusCode::UNPROCESSABLE_ENTITY, title, detail)
}

/// Conta desativada ou fora da equipe: a ação é negada, não escondida.
pub(crate) fn access_error(error: AccessError) -> ApiError {
    match error {
        AccessError::AccountNotActive => forbidden(
            "Account Not Active",
            "Reactivate the account to use this feature.",
        ),
        AccessError::NotStaff => forbidden("Staff Only", "Only the staff can do this."),
    }
}

pub(crate) fn profile_error(error: ProfileAppError) -> ApiError {
    match error {
        ProfileAppError::Access(error) => access_error(error),
        ProfileAppError::Invalid(error) => unprocessable("Invalid Profile Data", error.to_string()),
        ProfileAppError::NameLocked => conflict(
            "Name Locked",
            "The full name is locked after the CRM was verified.",
        ),
        ProfileAppError::UnknownReference => unprocessable(
            "Unknown Reference",
            "The university or specialty does not exist.",
        ),
        ProfileAppError::ConflictingUniversity => unprocessable(
            "Conflicting University",
            "Send either a listed university or a free-text one, not both.",
        ),
        ProfileAppError::Duplicate => conflict("Duplicate Entry", "This entry already exists."),
        ProfileAppError::NotFound => not_found("Not Found", "The entry does not exist."),
        ProfileAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn badges_error(error: BadgesAppError) -> ApiError {
    match error {
        BadgesAppError::Access(error) => access_error(error),
        BadgesAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn invalid_email() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Invalid Email Format",
        "The email address is not valid.",
    )
}

pub(crate) fn invalid_code() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Invalid Code",
        "The code is not valid.",
    )
}

pub(crate) fn session_error(error: SessionError) -> ApiError {
    match error {
        SessionError::Unauthenticated => unauthenticated(),
        SessionError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn progress_error(error: ProgressError) -> ApiError {
    match error {
        ProgressError::TermsPending => ApiError::problem(
            StatusCode::FORBIDDEN,
            "Terms Pending",
            "Accept the current terms to keep using the account.",
        ),
        ProgressError::TooManyAttempts => ApiError::problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Batch Too Large",
            "Send at most 1000 attempts per request.",
        ),
        ProgressError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn version_mismatch() -> ApiError {
    ApiError::problem(
        StatusCode::UNPROCESSABLE_ENTITY,
        "Terms Version Mismatch",
        "The accepted versions are not the current ones.",
    )
}

pub(crate) fn unauthenticated() -> ApiError {
    ApiError::problem(
        StatusCode::UNAUTHORIZED,
        "Unauthenticated",
        "A valid session is required.",
    )
}

#[cfg(test)]
#[path = "__tests__/error.test.rs"]
mod tests;
