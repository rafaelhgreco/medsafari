use std::sync::Arc;

use domain::modules::profile::{AcademicYear, InstitutionText, ProgramStatus, Residency};
use uuid::Uuid;

use crate::modules::auth::{IdGenerator, Principal};
use crate::modules::profile::{ProfileAppError, ResidencyRepository, SpecialtyRepository};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddResidencyInput {
    pub specialty_id: Uuid,
    pub institution: String,
    pub start_year: i32,
    pub end_year: Option<i32>,
    pub status: String,
}

pub struct AddResidency {
    residencies: Arc<dyn ResidencyRepository>,
    specialties: Arc<dyn SpecialtyRepository>,
    ids: Arc<dyn IdGenerator>,
}

impl AddResidency {
    pub fn new(
        residencies: Arc<dyn ResidencyRepository>,
        specialties: Arc<dyn SpecialtyRepository>,
        ids: Arc<dyn IdGenerator>,
    ) -> Self {
        Self {
            residencies,
            specialties,
            ids,
        }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        input: AddResidencyInput,
    ) -> Result<Residency, ProfileAppError> {
        principal.require_active()?;
        let residency = Residency::new(
            self.ids.uuid(),
            input.specialty_id,
            InstitutionText::parse(&input.institution)?,
            AcademicYear::parse(input.start_year)?,
            input.end_year.map(AcademicYear::parse).transpose()?,
            ProgramStatus::parse(&input.status)?,
        )?;
        if !self.specialties.exists(input.specialty_id).await? {
            return Err(ProfileAppError::UnknownReference);
        }
        self.residencies
            .insert(principal.user_id, &residency)
            .await?;
        Ok(residency)
    }
}

#[cfg(test)]
#[path = "__tests__/add_residency.usecase.test.rs"]
mod tests;
