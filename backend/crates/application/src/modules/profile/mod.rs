mod errors;
mod repositories;
mod usecases;

pub use errors::ProfileAppError;
pub use repositories::{
    CrmRegistrationRepository, PostgraduateRepository, ProfileRepository, ResidencyRepository,
    Specialty, SpecialtyRepository, StoredProfile, University, UniversityRepository,
};
#[cfg(any(test, feature = "mocks"))]
pub use repositories::{
    MockCrmRegistrationRepository, MockPostgraduateRepository, MockProfileRepository,
    MockResidencyRepository, MockSpecialtyRepository, MockUniversityRepository,
};
pub use usecases::{
    AddCrmRegistration, AddPostgraduate, AddPostgraduateInput, AddResidency, AddResidencyInput,
    GetProfile, ListSpecialties, ListUniversities, ProfileSummary, ProfileView,
    RemoveCrmRegistration, RemovePostgraduate, RemoveResidency, UpdateProfile, UpdateProfileInput,
};
