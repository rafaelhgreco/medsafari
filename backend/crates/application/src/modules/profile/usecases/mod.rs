#[path = "add_crm_registration.usecase.rs"]
mod add_crm_registration_usecase;

#[path = "add_postgraduate.usecase.rs"]
mod add_postgraduate_usecase;

#[path = "add_residency.usecase.rs"]
mod add_residency_usecase;

#[path = "get_profile.usecase.rs"]
mod get_profile_usecase;

#[path = "list_specialties.usecase.rs"]
mod list_specialties_usecase;

#[path = "list_universities.usecase.rs"]
mod list_universities_usecase;

#[path = "remove_crm_registration.usecase.rs"]
mod remove_crm_registration_usecase;

#[path = "remove_postgraduate.usecase.rs"]
mod remove_postgraduate_usecase;

#[path = "remove_residency.usecase.rs"]
mod remove_residency_usecase;

#[path = "update_profile.usecase.rs"]
mod update_profile_usecase;

pub use add_crm_registration_usecase::AddCrmRegistration;
pub use add_postgraduate_usecase::{AddPostgraduate, AddPostgraduateInput};
pub use add_residency_usecase::{AddResidency, AddResidencyInput};
pub use get_profile_usecase::{GetProfile, ProfileView};
pub use list_specialties_usecase::ListSpecialties;
pub use list_universities_usecase::ListUniversities;
pub use remove_crm_registration_usecase::RemoveCrmRegistration;
pub use remove_postgraduate_usecase::RemovePostgraduate;
pub use remove_residency_usecase::RemoveResidency;
pub use update_profile_usecase::{ProfileSummary, UpdateProfile, UpdateProfileInput};
