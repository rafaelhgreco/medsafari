use uuid::Uuid;

use crate::modules::profile::{AcademicYear, InstitutionText, ProfileError, ProgramStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Residency {
    pub id: Uuid,
    pub specialty_id: Uuid,
    pub institution: InstitutionText,
    pub start_year: AcademicYear,
    /// Conclusão prevista, se a residência estiver em curso.
    pub end_year: Option<AcademicYear>,
    pub status: ProgramStatus,
}

impl Residency {
    pub fn new(
        id: Uuid,
        specialty_id: Uuid,
        institution: InstitutionText,
        start_year: AcademicYear,
        end_year: Option<AcademicYear>,
        status: ProgramStatus,
    ) -> Result<Self, ProfileError> {
        if end_year.is_some_and(|end| end < start_year) {
            return Err(ProfileError::InvalidPeriod);
        }
        Ok(Self {
            id,
            specialty_id,
            institution,
            start_year,
            end_year,
            status,
        })
    }
}

#[cfg(test)]
#[path = "__tests__/residency.entity.test.rs"]
mod tests;
