#[path = "decision.error.rs"]
mod decision_error;

#[path = "verification_app.error.rs"]
mod verification_app_error;

pub use decision_error::DecisionError;
pub use verification_app_error::VerificationAppError;
