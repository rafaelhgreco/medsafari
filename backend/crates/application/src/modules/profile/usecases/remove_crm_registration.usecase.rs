use std::sync::Arc;

use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{CrmRegistrationRepository, ProfileAppError};

pub struct RemoveCrmRegistration {
    entries: Arc<dyn CrmRegistrationRepository>,
}

impl RemoveCrmRegistration {
    pub fn new(entries: Arc<dyn CrmRegistrationRepository>) -> Self {
        Self { entries }
    }

    pub async fn execute(&self, principal: &Principal, id: Uuid) -> Result<(), ProfileAppError> {
        principal.require_active()?;
        if self.entries.delete(principal.user_id, id).await? {
            Ok(())
        } else {
            Err(ProfileAppError::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "__tests__/remove_crm_registration.usecase.test.rs"]
mod tests;
