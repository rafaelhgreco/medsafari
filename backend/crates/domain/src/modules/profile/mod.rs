mod entities;
mod errors;
mod value_objects;

pub use entities::{
    CrmRegistration, Postgraduate, PostgraduateKind, Profile, Residency, UniversityRef,
};
pub use errors::ProfileError;
pub use value_objects::{
    AcademicYear, Bio, BrazilianUf, CrmNumber, FullName, InstitutionText, LattesUrl, ProgramStatus,
    Situation,
};
