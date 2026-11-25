#[path = "verification_status.value_object.rs"]
mod verification_status_value_object;

#[path = "verification_item_type.value_object.rs"]
mod verification_item_type_value_object;

#[path = "verification_method.value_object.rs"]
mod verification_method_value_object;

#[path = "rejection_reason.value_object.rs"]
mod rejection_reason_value_object;

#[path = "evidence_file.value_object.rs"]
mod evidence_file_value_object;

#[path = "observed_crm_status.value_object.rs"]
mod observed_crm_status_value_object;

#[path = "person_name_match.value_object.rs"]
mod person_name_match_value_object;

pub use evidence_file_value_object::EvidenceFile;
pub use observed_crm_status_value_object::ObservedCrmStatus;
pub use person_name_match_value_object::PersonNameMatch;
pub use rejection_reason_value_object::RejectionReason;
pub use verification_item_type_value_object::VerificationItemType;
pub use verification_method_value_object::VerificationMethod;
pub use verification_status_value_object::VerificationStatus;
