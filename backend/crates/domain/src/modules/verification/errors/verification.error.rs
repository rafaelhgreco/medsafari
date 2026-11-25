use crate::modules::verification::VerificationStatus;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum VerificationError {
    #[error("verification cannot go from {from:?} to {to:?}")]
    InvalidTransition {
        from: VerificationStatus,
        to: VerificationStatus,
    },
    #[error("a reason is required")]
    MissingReason,
    #[error("file is empty")]
    EmptyFile,
    #[error("file is larger than 5 MB")]
    FileTooLarge,
    #[error("file must be a PDF, JPG or PNG")]
    UnsupportedFileType,
    #[error("unknown value `{0}`")]
    UnknownValue(String),
}
