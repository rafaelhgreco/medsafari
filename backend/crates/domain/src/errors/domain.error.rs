#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum DomainError {
    #[error("application version must not be empty")]
    EmptyVersion,
    #[error("invalid email address")]
    InvalidEmail,
    #[error("access code must have exactly 6 digits")]
    InvalidAccessCode,
    #[error("document version must not be blank")]
    InvalidDocumentVersion,
    #[error("display name must have at most 80 characters")]
    InvalidDisplayName,
}
