#[path = "email_domain.repository.rs"]
mod email_domain_repository;

#[path = "institutional_email_challenge.repository.rs"]
mod institutional_email_challenge_repository;

#[path = "suspension.repository.rs"]
mod suspension_repository;

#[path = "verification.repository.rs"]
mod verification_repository;

pub use email_domain_repository::{DomainRequest, EmailDomainRepository};
pub use institutional_email_challenge_repository::InstitutionalEmailChallengeRepository;
pub use suspension_repository::SuspensionRepository;
pub use verification_repository::{NewEvidence, StoredVerification, VerificationRepository};

#[cfg(any(test, feature = "mocks"))]
pub use email_domain_repository::MockEmailDomainRepository;
#[cfg(any(test, feature = "mocks"))]
pub use institutional_email_challenge_repository::MockInstitutionalEmailChallengeRepository;
#[cfg(any(test, feature = "mocks"))]
pub use suspension_repository::MockSuspensionRepository;
#[cfg(any(test, feature = "mocks"))]
pub use verification_repository::MockVerificationRepository;
