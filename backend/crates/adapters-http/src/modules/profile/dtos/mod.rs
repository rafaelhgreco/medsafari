#[path = "crm_registration.dto.rs"]
mod crm_registration_dto;

#[path = "postgraduate.dto.rs"]
mod postgraduate_dto;

#[path = "profile.dto.rs"]
mod profile_dto;

#[path = "reference.dto.rs"]
mod reference_dto;

#[path = "residency.dto.rs"]
mod residency_dto;

pub use crm_registration_dto::*;
pub use postgraduate_dto::*;
pub use profile_dto::*;
pub use reference_dto::*;
pub use residency_dto::*;
