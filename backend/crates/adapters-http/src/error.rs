use application::modules::account::AccountAppError;
use application::modules::auth::{AccessError, SessionError};
use application::modules::badges::BadgesAppError;
use application::modules::health::GetHealthError;
use application::modules::notifications::NotificationAppError;
use application::modules::privacy::PrivacyAppError;
use application::modules::profile::ProfileAppError;
use application::modules::progress::ProgressError;
use application::modules::verification::{DecisionError, VerificationAppError};
use axum::{
    Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use domain::modules::verification::VerificationError;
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

pub(crate) fn payload_too_large() -> ApiError {
    ApiError::problem(
        StatusCode::PAYLOAD_TOO_LARGE,
        "Payload Too Large",
        "The file is larger than 5 MB.",
    )
}

pub(crate) fn unsupported_media_type() -> ApiError {
    ApiError::problem(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "Unsupported Media Type",
        "Send a PDF, JPG or PNG file.",
    )
}

pub(crate) fn verification_error(error: VerificationAppError) -> ApiError {
    match error {
        VerificationAppError::Access(error) => access_error(error),
        VerificationAppError::Invalid(VerificationError::FileTooLarge) => payload_too_large(),
        VerificationAppError::Invalid(VerificationError::UnsupportedFileType) => {
            unsupported_media_type()
        }
        VerificationAppError::Invalid(error) => {
            unprocessable("Invalid Verification", error.to_string())
        }
        VerificationAppError::UnknownItem => not_found(
            "Item Not Found",
            "The item does not exist or belongs to another account.",
        ),
        VerificationAppError::AlreadyPending => conflict(
            "Already Pending",
            "There is already a pending request for this item.",
        ),
        VerificationAppError::IssuedAtRequired => unprocessable(
            "Issue Date Required",
            "Send the issue date of the declaration.",
        ),
        VerificationAppError::InvalidEmail => invalid_email(),
        VerificationAppError::NoUniversity => unprocessable(
            "University Required",
            "Choose a university from the list in the profile first.",
        ),
        VerificationAppError::DomainNotListed => conflict(
            "Domain Not Listed",
            "This email domain is not listed yet. Send an enrollment proof instead; the domain was queued for review.",
        ),
        VerificationAppError::WrongUniversity => unprocessable(
            "Wrong University",
            "The email domain belongs to another university.",
        ),
        VerificationAppError::GraduationYearRequired => unprocessable(
            "Graduation Year Required",
            "Fill in the expected graduation year in the profile first.",
        ),
        VerificationAppError::InvalidCode => invalid_code(),
        VerificationAppError::WrongCode { remaining } => {
            invalid_code().with_attempts_remaining(remaining)
        }
        VerificationAppError::CodeExpired => ApiError::problem(
            StatusCode::GONE,
            "Code Expired",
            "The code expired or was already used. Ask for a new one.",
        ),
        VerificationAppError::CodeLocked => too_many_requests(
            "Too Many Attempts",
            "Too many wrong codes. Ask for a new one.",
        ),
        VerificationAppError::Badges(error) => badges_error(error),
        VerificationAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn decision_error(error: DecisionError) -> ApiError {
    match error {
        DecisionError::Access(error) => access_error(error),
        DecisionError::Invalid(error) => unprocessable("Invalid Decision", error.to_string()),
        DecisionError::NotFound => not_found("Not Found", "The verification does not exist."),
        DecisionError::SourceUnavailable => conflict(
            "Source Unavailable",
            "The CFM lookup was not completed, so nothing was decided. Try again later.",
        ),
        DecisionError::Conflict => conflict(
            "CRM Conflict",
            "This CRM is already verified in another account.",
        ),
        DecisionError::NotActive => {
            unprocessable("CRM Not Active", "Only an active CRM grants the badge.")
        }
        DecisionError::NameMismatch => unprocessable(
            "Name Mismatch",
            "The profile name does not match the registry name.",
        ),
        DecisionError::DeclarationExpired => unprocessable(
            "Declaration Expired",
            "The declaration is older than 90 days; reject it as expired.",
        ),
        DecisionError::NotEligible => {
            unprocessable("Not Eligible", "The item does not qualify for a badge.")
        }
        DecisionError::MissingSpecialty => unprocessable(
            "Specialty Required",
            "Inform the specialty of the certificate.",
        ),
        DecisionError::GraduationYearRequired => unprocessable(
            "Graduation Year Required",
            "The profile needs the expected graduation year.",
        ),
        DecisionError::AlreadyDecided => conflict(
            "Already Decided",
            "The verification is not in a state that allows this decision.",
        ),
        DecisionError::Badges(error) => badges_error(error),
        DecisionError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn account_error(error: AccountAppError) -> ApiError {
    match error {
        AccountAppError::Access(error) => access_error(error),
        AccountAppError::Invalid(error) => conflict("Invalid Account State", error.to_string()),
        AccountAppError::EmailMismatch => unprocessable(
            "Email Mismatch",
            "Type the email of this account to confirm.",
        ),
        AccountAppError::TooSoon => too_many_requests(
            "Too Soon",
            "A data export was already requested in the last 24 hours.",
        ),
        AccountAppError::NotFound => {
            not_found("Not Found", "The export does not exist or expired.")
        }
        AccountAppError::Notify(error) => notification_error(error),
        AccountAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn privacy_error(error: PrivacyAppError) -> ApiError {
    match error {
        PrivacyAppError::Access(error) => access_error(error),
        PrivacyAppError::ConsentRequired => unprocessable(
            "Consent Required",
            "Accept the current public display terms to use the public mode.",
        ),
        PrivacyAppError::NotFound => not_found("Not Found", "The author page does not exist."),
        PrivacyAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn notification_error(error: NotificationAppError) -> ApiError {
    match error {
        NotificationAppError::Access(error) => access_error(error),
        NotificationAppError::NotFound => {
            not_found("Not Found", "The notification does not exist.")
        }
        NotificationAppError::Infra(_) => ApiError::Internal,
    }
}

pub(crate) fn too_many_requests(title: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::problem(StatusCode::TOO_MANY_REQUESTS, title, detail)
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
