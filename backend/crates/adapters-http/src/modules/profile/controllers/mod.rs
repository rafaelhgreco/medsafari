#[path = "crm_registration.controller.rs"]
mod crm_registration_controller;

#[path = "postgraduate.controller.rs"]
mod postgraduate_controller;

#[path = "profile.controller.rs"]
mod profile_controller;

#[path = "reference.controller.rs"]
mod reference_controller;

#[path = "residency.controller.rs"]
mod residency_controller;

pub use crm_registration_controller::*;
pub use postgraduate_controller::*;
pub use profile_controller::*;
pub use reference_controller::*;
pub use residency_controller::*;
