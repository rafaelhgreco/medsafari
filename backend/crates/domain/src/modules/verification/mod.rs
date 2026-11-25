mod entities;
mod errors;
mod value_objects;

pub use entities::{ChallengeOutcome, InstitutionalEmailChallenge, Verification};
pub use errors::VerificationError;
pub use value_objects::{
    EvidenceFile, ObservedCrmStatus, PersonNameMatch, RejectionReason, VerificationItemType,
    VerificationMethod, VerificationStatus,
};
