#[path = "lattes_url.value_object.rs"]
mod lattes_url_value_object;

#[path = "academic_year.value_object.rs"]
mod academic_year_value_object;

#[path = "brazilian_uf.value_object.rs"]
mod brazilian_uf_value_object;

#[path = "program_status.value_object.rs"]
mod program_status_value_object;

#[path = "bio.value_object.rs"]
mod bio_value_object;

#[path = "situation.value_object.rs"]
mod situation_value_object;

#[path = "institution_text.value_object.rs"]
mod institution_text_value_object;

#[path = "crm_number.value_object.rs"]
mod crm_number_value_object;

#[path = "full_name.value_object.rs"]
mod full_name_value_object;

pub use academic_year_value_object::AcademicYear;
pub use bio_value_object::Bio;
pub use brazilian_uf_value_object::BrazilianUf;
pub use crm_number_value_object::CrmNumber;
pub use full_name_value_object::FullName;
pub use institution_text_value_object::InstitutionText;
pub use lattes_url_value_object::LattesUrl;
pub use program_status_value_object::ProgramStatus;
pub use situation_value_object::Situation;
