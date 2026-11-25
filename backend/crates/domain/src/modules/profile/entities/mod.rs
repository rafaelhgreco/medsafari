#[path = "crm_registration.entity.rs"]
mod crm_registration_entity;

#[path = "postgraduate.entity.rs"]
mod postgraduate_entity;

#[path = "profile.entity.rs"]
mod profile_entity;

#[path = "residency.entity.rs"]
mod residency_entity;

pub use crm_registration_entity::CrmRegistration;
pub use postgraduate_entity::{Postgraduate, PostgraduateKind};
pub use profile_entity::{Profile, UniversityRef};
pub use residency_entity::Residency;
