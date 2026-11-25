#[path = "crm_registration.repository.rs"]
mod crm_registration_repository;

#[path = "postgraduate.repository.rs"]
mod postgraduate_repository;

#[path = "profile.repository.rs"]
mod profile_repository;

#[path = "residency.repository.rs"]
mod residency_repository;

#[path = "specialty.repository.rs"]
mod specialty_repository;

#[path = "university.repository.rs"]
mod university_repository;

pub use crm_registration_repository::CrmRegistrationRepository;
pub use postgraduate_repository::PostgraduateRepository;
pub use profile_repository::{ProfileRepository, StoredProfile};
pub use residency_repository::ResidencyRepository;
pub use specialty_repository::{Specialty, SpecialtyRepository};
pub use university_repository::{University, UniversityRepository};

#[cfg(any(test, feature = "mocks"))]
pub use crm_registration_repository::MockCrmRegistrationRepository;
#[cfg(any(test, feature = "mocks"))]
pub use postgraduate_repository::MockPostgraduateRepository;
#[cfg(any(test, feature = "mocks"))]
pub use profile_repository::MockProfileRepository;
#[cfg(any(test, feature = "mocks"))]
pub use residency_repository::MockResidencyRepository;
#[cfg(any(test, feature = "mocks"))]
pub use specialty_repository::MockSpecialtyRepository;
#[cfg(any(test, feature = "mocks"))]
pub use university_repository::MockUniversityRepository;
