#[path = "display_consent.repository.rs"]
mod display_consent_repository;

#[path = "public_author.repository.rs"]
mod public_author_repository;

pub use display_consent_repository::DisplayConsentRepository;
pub use public_author_repository::{AuthorRecord, PublicAuthorRepository};

#[cfg(any(test, feature = "mocks"))]
pub use display_consent_repository::MockDisplayConsentRepository;
#[cfg(any(test, feature = "mocks"))]
pub use public_author_repository::MockPublicAuthorRepository;
