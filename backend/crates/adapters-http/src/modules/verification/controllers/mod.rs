#[path = "institutional_email.controller.rs"]
mod institutional_email_controller;

#[path = "verification.controller.rs"]
mod verification_controller;

pub use institutional_email_controller::*;
pub use verification_controller::*;
