mod errors;
mod ports;
mod repositories;
mod usecases;

pub use errors::VerificationAppError;
pub use ports::FileStorage;
#[cfg(any(test, feature = "mocks"))]
pub use ports::MockFileStorage;
pub use repositories::{
    EmailDomainRepository, InstitutionalEmailChallengeRepository, NewEvidence,
    VerificationRepository,
};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::{
    MockEmailDomainRepository, MockInstitutionalEmailChallengeRepository,
    MockVerificationRepository,
};
pub use usecases::{
    ConfirmInstitutionalCode, ItemStatus, ListMyVerifications, PurgeExpiredEvidence,
    RequestInstitutionalCode, SubmitInput, SubmitVerification,
};
