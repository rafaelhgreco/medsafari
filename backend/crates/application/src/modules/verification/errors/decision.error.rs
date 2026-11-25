use domain::modules::verification::VerificationError;

use crate::modules::auth::AccessError;
use crate::modules::badges::BadgesAppError;
use crate::shared::PortError;

/// Erros das operações da equipe: fila, revisão, decisão, revogação e fraude.
#[derive(Debug, thiserror::Error)]
pub enum DecisionError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error(transparent)]
    Invalid(VerificationError),
    #[error("verification not found")]
    NotFound,
    #[error("the CFM lookup was not completed, so nothing was decided")]
    SourceUnavailable,
    #[error("the CRM is already verified in another account")]
    Conflict,
    #[error("the CRM is not active")]
    NotActive,
    #[error("the profile name does not match the registry name")]
    NameMismatch,
    #[error("the residency declaration is older than 90 days")]
    DeclarationExpired,
    #[error("the item does not qualify for a badge")]
    NotEligible,
    #[error("the specialty is required")]
    MissingSpecialty,
    #[error("the expected graduation year is required")]
    GraduationYearRequired,
    #[error("the verification was already decided")]
    AlreadyDecided,
    #[error(transparent)]
    Badges(#[from] BadgesAppError),
    #[error(transparent)]
    Infra(#[from] PortError),
}

impl From<VerificationError> for DecisionError {
    fn from(error: VerificationError) -> Self {
        match error {
            VerificationError::InvalidTransition { .. } => Self::AlreadyDecided,
            other => Self::Invalid(other),
        }
    }
}
