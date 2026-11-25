#[path = "institutional_email_challenge.entity.rs"]
mod institutional_email_challenge_entity;

#[path = "verification.entity.rs"]
mod verification_entity;

pub use institutional_email_challenge_entity::{ChallengeOutcome, InstitutionalEmailChallenge};
pub use verification_entity::Verification;
