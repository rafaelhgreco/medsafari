use std::sync::Arc;

use crate::modules::auth::Principal;
use crate::modules::profile::{ProfileAppError, Specialty, SpecialtyRepository};

pub struct ListSpecialties {
    specialties: Arc<dyn SpecialtyRepository>,
}

impl ListSpecialties {
    pub fn new(specialties: Arc<dyn SpecialtyRepository>) -> Self {
        Self { specialties }
    }

    pub async fn execute(&self, principal: &Principal) -> Result<Vec<Specialty>, ProfileAppError> {
        principal.require_active()?;
        Ok(self.specialties.list().await?)
    }
}

#[cfg(test)]
#[path = "__tests__/list_specialties.usecase.test.rs"]
mod tests;
