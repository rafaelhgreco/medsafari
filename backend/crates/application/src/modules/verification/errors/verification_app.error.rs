use domain::modules::verification::VerificationError;

use crate::modules::auth::AccessError;
use crate::modules::badges::BadgesAppError;
use crate::shared::PortError;

#[derive(Debug, thiserror::Error)]
pub enum VerificationAppError {
    #[error(transparent)]
    Access(#[from] AccessError),
    #[error(transparent)]
    Invalid(#[from] VerificationError),
    #[error("the item does not exist or belongs to another account")]
    UnknownItem,
    #[error("there is already a pending request for this item")]
    AlreadyPending,
    #[error("the issue date of the declaration is required")]
    IssuedAtRequired,
    #[error("invalid email address")]
    InvalidEmail,
    #[error("the profile has no listed university")]
    NoUniversity,
    #[error("the email domain is not in the list")]
    DomainNotListed,
    #[error("the email domain belongs to another university")]
    WrongUniversity,
    #[error("the expected graduation year is required")]
    GraduationYearRequired,
    #[error("the code has an invalid format")]
    InvalidCode,
    #[error("wrong code, {remaining} attempts remaining")]
    WrongCode { remaining: u8 },
    #[error("the code expired or was already used")]
    CodeExpired,
    #[error("too many wrong codes")]
    CodeLocked,
    #[error(transparent)]
    Badges(#[from] BadgesAppError),
    #[error(transparent)]
    Infra(#[from] PortError),
}
