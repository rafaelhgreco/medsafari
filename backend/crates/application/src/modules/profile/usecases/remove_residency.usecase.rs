use std::sync::Arc;

use uuid::Uuid;

use crate::modules::auth::Principal;
use crate::modules::profile::{ProfileAppError, ResidencyRepository};

pub struct RemoveResidency {
    entries: Arc<dyn ResidencyRepository>,
}

impl RemoveResidency {
    pub fn new(entries: Arc<dyn ResidencyRepository>) -> Self {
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
#[path = "__tests__/remove_residency.usecase.test.rs"]
mod tests;
