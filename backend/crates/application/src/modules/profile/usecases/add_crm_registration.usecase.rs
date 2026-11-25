use std::sync::Arc;

use domain::modules::profile::{BrazilianUf, CrmNumber, CrmRegistration};

use crate::modules::auth::{IdGenerator, Principal};
use crate::modules::profile::{CrmRegistrationRepository, ProfileAppError};

pub struct AddCrmRegistration {
    crms: Arc<dyn CrmRegistrationRepository>,
    ids: Arc<dyn IdGenerator>,
}

impl AddCrmRegistration {
    pub fn new(crms: Arc<dyn CrmRegistrationRepository>, ids: Arc<dyn IdGenerator>) -> Self {
        Self { crms, ids }
    }

    pub async fn execute(
        &self,
        principal: &Principal,
        number: &str,
        uf: &str,
    ) -> Result<CrmRegistration, ProfileAppError> {
        principal.require_active()?;
        let registration = CrmRegistration::new(
            self.ids.uuid(),
            CrmNumber::parse(number)?,
            BrazilianUf::parse(uf)?,
        );
        self.crms.insert(principal.user_id, &registration).await?;
        Ok(registration)
    }
}

#[cfg(test)]
#[path = "__tests__/add_crm_registration.usecase.test.rs"]
mod tests;
