mod errors;
mod ports;
mod repositories;
mod services;
mod usecases;

pub use errors::{DecisionError, VerificationAppError};
pub use ports::FileStorage;
#[cfg(any(test, feature = "mocks"))]
pub use ports::MockFileStorage;
pub use repositories::{
    DomainRequest, EmailDomainRepository, InstitutionalEmailChallengeRepository, NewEvidence,
    StoredVerification, SuspensionRepository, VerificationRepository,
};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::{
    MockEmailDomainRepository, MockInstitutionalEmailChallengeRepository, MockSuspensionRepository,
    MockVerificationRepository,
};
pub use services::DecisionNotifier;
pub use usecases::{
    ApproveInput, ConfirmFraud, ConfirmInstitutionalCode, DecideVerification,
    GetVerificationForReview, ItemStatus, ListDomainRequests, ListMyVerifications,
    ListVerificationQueue, PurgeExpiredEvidence, QueueItem, RequestInstitutionalCode, ReviewFile,
    ReviewView, RevokeVerification, SubmitInput, SubmitVerification,
};
